//! Pinned outside tools and sample modules, all kept in `.tools` inside the project.
//! Only `cargo harness setup` uses the network, and every download is checked against its SHA-256.

use crate::{Result, fail, release};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const WASM2GO: &str = "v0.9.1";
/// Compared with for speed only. Linux on ARM has no download: CI builds this version from source instead.
const WAVM: &str = "https://github.com/WAVM/WAVM/releases/download/nightly%2F2026-04-05/wavm-nightly-2026-04-05-macos-arm64.tar.gz";
const WAVM_SHA: &str = "282a2ced65ffcce9a7e15bf7c1f4160fa7e49d439ab6c4efd5fafda2c37d2c86";

/// The other runtimes to compare with, each on a line for every platform: name, version, platform, SHA-256, address.
const RUNTIMES: &str = include_str!("../runtimes.txt");

/// The lines of `RUNTIMES` for this platform.
fn runtimes() -> impl Iterator<Item = [&'static str; 5]> {
    let platform = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    RUNTIMES.lines().filter_map(|l| l.split(' ').collect::<Vec<_>>().try_into().ok()).filter(move |r: &[&str; 5]| r[2] == platform)
}

/// The WebAssembly specification with its tests, at the tag wg-2.0.
pub const SPEC: &str = "fffc6e12fa454e475455a7b58d3b5dc343980c10";

/// Sample modules for the converter: name, npm tarball, its SHA-256, path inside.
const SAMPLES: [(&str, &str, &str, &str); 2] = [
    (
        "esbuild",
        "https://registry.npmjs.org/esbuild-wasm/-/esbuild-wasm-0.28.2.tgz",
        "61594de12ce998652be2aa0ab72dda54bfa49407fb37ee3464468a2aac306baa",
        "package/esbuild.wasm",
    ),
    (
        "sqlite",
        "https://registry.npmjs.org/sql.js/-/sql.js-1.17.0.tgz",
        "0764479cba502816fe07510a9499a941899fe3bd71c51ccf56bb8a7afdc293bc",
        "package/dist/sql-wasm-debug.wasm",
    ),
];

pub struct Tools {
    pub root: PathBuf,
    pub dir: PathBuf,
}

impl Tools {
    pub fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
        Tools { dir: root.join(".tools"), root }
    }

    pub fn wasm2blood(&self) -> PathBuf {
        self.root.join("target/release/wasm2blood")
    }

    /// The converter that is written in Blood.
    pub fn converter(&self) -> PathBuf {
        self.root.join("target/converter/wasm2blood")
    }

    pub fn wasm2go(&self) -> PathBuf {
        self.dir.join("bin/wasm2go")
    }

    /// WAVM's install directory, where there is one.
    pub fn wavm(&self) -> Option<PathBuf> {
        Some(self.dir.join("wavm")).filter(|d| d.join("bin/wavm").exists())
    }

    /// Where another runtime is, if `cargo harness runtimes` has fetched it.
    pub fn runtime(&self, name: &str) -> Option<PathBuf> {
        let [name, version, ..] = runtimes().find(|r| r[0] == name)?;
        Some(self.dir.join(format!("runtimes/{name}-{version}"))).filter(|d| d.exists())
    }

    /// Fetches the other runtimes. Only measuring needs them, and one of them has 300 MB.
    pub fn setup_runtimes(&self) -> Result<()> {
        for [name, version, _, sha, url] in runtimes() {
            if self.runtime(name).is_none() {
                let archive = self.download(url, sha)?;
                let unpacked = self.dir.join("runtimes/unpack");
                fs::create_dir_all(&unpacked)?;
                run(Command::new("tar").arg("xf").arg(&archive).arg("-C").arg(&unpacked))?;
                fs::remove_file(archive)?;
                // The archive may or may not have a top-level directory.
                let inner = fs::read_dir(&unpacked)?.filter_map(|e| Some(e.ok()?.path())).find(|p| p.join("include").is_dir());
                let from = inner.unwrap_or(unpacked);
                // The programs link with the shared library. The static ones have a gigabyte.
                for file in fs::read_dir(from.join("lib"))?.filter_map(|e| Some(e.ok()?.path())).filter(|p| p.extension().is_some_and(|e| e == "a")) {
                    fs::remove_file(file)?;
                }
                fs::rename(from, self.dir.join(format!("runtimes/{name}-{version}")))?;
            }
            println!("{name} {version}");
        }
        Ok(())
    }

    pub fn fixture(&self, name: &str) -> PathBuf {
        self.root.join("tests/fixtures").join(name)
    }

    /// A module by name, wherever it comes from.
    pub fn module(&self, name: &str) -> PathBuf {
        let fixture = self.fixture(&format!("{name}.wasm"));
        if fixture.exists() { fixture } else { self.sample(name) }
    }

    pub fn sample(&self, name: &str) -> PathBuf {
        self.dir.join(format!("samples/{name}.wasm"))
    }

    /// The Blood compiler, with its cache kept out of the user's home directory.
    pub fn blood(&self) -> Command {
        let mut command = Command::new(self.dir.join("blood").join("blood"));
        command.env("HOME", self.dir.join("home"));
        command
    }

    /// Go, with everything it downloads or caches kept in `.tools`.
    pub fn go(&self) -> Command {
        self.with_go(Command::new("go"))
    }

    /// Converts one module into `package/m.go`, and assembly next to it unless `-pure` is among the arguments.
    pub fn wasm2go_command(&self, args: &[&str], name: &str, wasm: &Path, package: &Path) -> Command {
        let mut command = self.with_go(Command::new(self.wasm2go()));
        command.args(args).args(["-pkg", name, "-import", &format!("bench/{name}"), "-i"]).arg(wasm).arg("-o").arg(package.join("m.go"));
        command
    }

    fn with_go(&self, mut command: Command) -> Command {
        command
            .env("GOPATH", self.dir.join("go"))
            .env("GOCACHE", self.dir.join("go-cache"))
            .env("GOBIN", self.dir.join("bin"))
            .env("GOFLAGS", "-modcacherw")
            .env("GOTOOLCHAIN", "local");
        command
    }

    /// A script that runs the pinned compiler, for `cargo test`, which takes a path.
    pub fn blood_script(&self) -> PathBuf {
        self.dir.join("bin/blood")
    }

    pub fn require(&self) -> Result<()> {
        for path in [self.blood_script(), self.wasm2go(), self.sample("esbuild"), self.sample("sqlite")] {
            if !path.exists() {
                return fail(format!("{} is missing. Run `cargo harness setup` first.", path.display()));
            }
        }
        Ok(())
    }

    pub fn setup(&self) -> Result<()> {
        fs::create_dir_all(self.dir.join("bin"))?;
        fs::create_dir_all(self.dir.join("samples"))?;
        fs::create_dir_all(self.dir.join("home"))?;
        if self.blood_script().exists() && !output(self.blood().arg("--version"))?.starts_with(&format!("blood {} ", release::version())) {
            fs::remove_dir_all(self.dir.join("blood"))?;
            fs::remove_file(self.blood_script())?;
        }
        if !self.blood_script().exists() {
            let (url, sha) = release::archive()?;
            let archive = self.download(&url, sha)?;
            let unpacked = self.dir.join("unpack");
            fs::create_dir_all(&unpacked)?;
            run(Command::new("tar").arg("xzf").arg(&archive).arg("-C").arg(&unpacked))?;
            // The archive may or may not have a top-level directory.
            let inner = fs::read_dir(&unpacked)?.filter_map(|e| Some(e.ok()?.path())).find(|p| p.join("blood").is_file());
            fs::rename(inner.unwrap_or(unpacked), self.dir.join("blood"))?;
            fs::remove_file(archive)?;
            let script = format!("#!/bin/sh\nHOME='{}' exec '{}' \"$@\"\n", self.dir.join("home").display(), self.dir.join("blood/blood").display());
            fs::write(self.blood_script(), script)?;
            run(Command::new("chmod").arg("+x").arg(self.blood_script()))?;
        }
        println!("{}", output(self.blood().arg("--version"))?.trim());
        for (name, url, sha, inside) in SAMPLES {
            if !self.sample(name).exists() {
                let archive = self.download(url, sha)?;
                let wasm = Command::new("tar").arg("xzOf").arg(&archive).arg(inside).output()?;
                if !wasm.status.success() {
                    return fail(format!("{inside} is not in {url}"));
                }
                fs::write(self.sample(name), wasm.stdout)?;
                fs::remove_file(archive)?;
            }
        }
        if !self.wasm2go().exists() {
            println!("building wasm2go {WASM2GO}");
            run(self.go().args(["install", &format!("github.com/goccy/wasm2go/cmd/wasm2go@{WASM2GO}")]))?;
        }
        if cfg!(all(target_os = "macos", target_arch = "aarch64")) && self.wavm().is_none() {
            let archive = self.download(WAVM, WAVM_SHA)?;
            fs::create_dir_all(self.dir.join("wavm"))?;
            run(Command::new("tar").arg("xzf").arg(&archive).arg("-C").arg(self.dir.join("wavm")))?;
            fs::remove_file(archive)?;
        }
        let spec = self.dir.join("spec").join(SPEC);
        if !spec.join("test/core").exists() {
            println!("fetching the WebAssembly tests");
            fs::create_dir_all(&spec)?;
            let git = |args: &[&str]| run(Command::new("git").current_dir(&spec).args(args));
            git(&["init", "-q"])?;
            // Git checks that the content belongs to this commit.
            git(&["fetch", "-q", "--depth", "1", "https://github.com/WebAssembly/spec.git", SPEC])?;
            git(&["checkout", "-q", "FETCH_HEAD", "--", "test/core"])?;
        }
        println!("ready: {}", self.dir.display());
        Ok(())
    }

    fn download(&self, url: &str, sha: &str) -> Result<PathBuf> {
        println!("downloading {url}");
        let path = self.dir.join("download");
        run(Command::new("curl").args(["-fsSL", "--retry", "2", "-o"]).arg(&path).arg(url))?;
        let actual: String = Sha256::digest(fs::read(&path)?).iter().map(|b| format!("{b:02x}")).collect();
        if actual != sha {
            fs::remove_file(&path)?;
            return fail(format!("{url}: expected SHA-256 {sha}, got {actual}"));
        }
        Ok(path)
    }
}

/// Runs a command and shows what it printed only if it fails.
pub fn output(command: &mut Command) -> Result<String> {
    let shown = format!("{:?}", command.get_program());
    let result = command.output().map_err(|e| format!("{shown}: {e}"))?;
    let text = String::from_utf8_lossy(&result.stdout).into_owned();
    if !result.status.success() {
        return fail(format!("{shown} failed ({})\n{text}{}", result.status, String::from_utf8_lossy(&result.stderr)));
    }
    Ok(text)
}

pub fn run(command: &mut Command) -> Result<()> {
    output(command).map(drop)
}
