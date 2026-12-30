use std::{
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};
use wasm2blood::{Allocator, Error, MAX_UNUSED, Options, malloc::Family, translate};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const USAGE: &str = "\
Translate a WebAssembly module into a Blood source package.

usage: wasm2blood INPUT.wasm -o DIR [options]

  -o DIR                 output package directory
  --name NAME            Blood namespace (default: the directory name)
  --fast                 use the plain bump arena, see below
  --keep-malloc          keep the module's own malloc
  --malloc-fns LIST      function indices for modules without names, e.g. malloc=75,free=78,calloc=80,realloc=81
  --allow-unsupported    turn functions that cannot be translated into traps
  --restructure          rebuild the nesting of every function, not only of those that nest too deeply; for testing
  --state-machines       write every function the way that is left for the deepest nesting; slower, for testing
  --low-memory-unused BYTES
                         rely on the program to have nothing below this address (at most 65536), as compilers leave
                         the first 1024 bytes free: shorter code for adding small numbers to addresses
  --strict               trap on every access beyond the current size of the memory, as WebAssembly demands; slower
  -j N                   threads (default: all cores)

By default malloc is replaced with an arena that reclaims freed memory by itself, but only if the whole malloc
family is found and nothing else uses the original allocator. Otherwise the module keeps its own.

--fast is for callers who accept its risks: free does nothing, so memory only grows until you call arena_reset,
and resetting while anything still points into the discarded memory corrupts data. That includes pointers the
library keeps in its own global variables.
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Error> {
    let mut args = std::env::args().skip(1);
    let (mut input, mut out, mut name, mut family) = (None, None, None, None);
    let (mut allocator, mut allow_unsupported, mut state_machines, mut restructure, mut strict) = (Allocator::Auto, false, false, false, false);
    let mut low_memory_unused = 0;
    let mut threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| Error::new(format!("{arg} needs a value")));
        let requested = match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "-o" => {
                out = Some(PathBuf::from(value()?));
                continue;
            }
            "--name" => {
                name = Some(value()?);
                continue;
            }
            "--malloc-fns" => {
                family = Some(Family::parse(&value()?).ok_or_else(|| Error::new("--malloc-fns expects malloc=N,free=N,calloc=N,realloc=N"))?);
                continue;
            }
            "-j" => {
                threads = value()?.parse().map_err(|_| Error::new("-j expects a number"))?;
                continue;
            }
            "--allow-unsupported" => {
                allow_unsupported = true;
                continue;
            }
            "--restructure" => {
                restructure = true;
                continue;
            }
            "--state-machines" => {
                state_machines = true;
                continue;
            }
            "--low-memory-unused" => {
                low_memory_unused =
                    value()?.parse().ok().filter(|&n| n <= MAX_UNUSED).ok_or_else(|| Error::new("--low-memory-unused expects a number up to 65536"))?;
                continue;
            }
            "--strict" => {
                strict = true;
                continue;
            }
            "--fast" => Allocator::Fast,
            "--keep-malloc" => Allocator::Original,
            _ if arg.starts_with('-') || input.is_some() => return Err(Error::new(format!("unexpected argument {arg}\n\n{USAGE}"))),
            _ => {
                input = Some(PathBuf::from(arg));
                continue;
            }
        };
        if allocator != Allocator::Auto && allocator != requested {
            return Err(Error::new("--fast and --keep-malloc exclude each other"));
        }
        allocator = requested;
    }
    let (Some(input), Some(out)) = (input, out) else { return Err(Error::new(format!("an input file and -o are required\n\n{USAGE}"))) };
    let name = match name {
        Some(name) => name,
        None => out.file_name().and_then(|n| n.to_str()).unwrap_or("").replace('-', "_"),
    };
    if !name.starts_with(|c: char| c.is_ascii_lowercase()) || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return Err(Error::new(format!("{name:?} is not a usable package name; pass --name with lowercase letters, digits and _")));
    }

    let wasm = fs::read(&input).map_err(|e| Error::new(format!("{}: {e}", input.display())))?;
    let options = Options { name, allocator, family, threads, allow_unsupported, state_machines, restructure, strict, low_memory_unused };
    let staging = Staging::new(&out)?;
    let report = translate(&wasm, &options, &mut |name, text| fs::write(staging.dir.join(name), text))?;
    staging.publish(&out)?;

    println!("{}: {} functions, {:.1} MB of Blood, {} unused functions dropped", out.display(), report.functions, report.bytes as f64 / 1e6, report.dead);
    match report.allocator {
        Allocator::Auto => println!("malloc: replaced with the reclaiming arena"),
        Allocator::Fast => println!("malloc: replaced with the plain bump arena; free does nothing until you call arena_reset"),
        Allocator::Original => println!("malloc: unchanged ({})", report.allocator_note),
    }
    if report.imports > 0 {
        println!("imports: {} to provide in {}", report.imports, out.join("imports.blood").display());
    }
    for function in &report.unsupported {
        eprintln!("warning: traps when called: {function}");
    }
    Ok(())
}

/// Files are written next to the package and moved in at the end, so a failed run leaves the old output alone.
struct Staging {
    dir: PathBuf,
}

impl Staging {
    fn new(out: &Path) -> io::Result<Self> {
        let dir = out.join(".wasm2blood-staging");
        fs::create_dir_all(out)?;
        // Left behind by an interrupted run; nothing else uses this name.
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        fs::create_dir(&dir)?;
        Ok(Staging { dir })
    }

    fn publish(&self, out: &Path) -> io::Result<()> {
        for entry in fs::read_dir(out)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "blood") && is_generated(&path)? {
                fs::remove_file(path)?;
            }
        }
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let target = out.join(entry.file_name());
            // What is still there belongs to the user.
            if !target.exists() {
                fs::rename(entry.path(), target)?;
            }
        }
        Ok(())
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn is_generated(path: &Path) -> io::Result<bool> {
    use io::Read;
    let mut start = vec![];
    fs::File::open(path)?.take(wasm2blood::GENERATED.len() as u64).read_to_end(&mut start)?;
    Ok(start == wasm2blood::GENERATED.as_bytes())
}
