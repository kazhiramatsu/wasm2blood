//! One command for everything that decides whether a change is good: checks, KPIs, history and charts.

mod cache;
mod chart;
mod converter;
mod history;
mod kpi;
mod measure;
mod process;
mod programs;
mod release;
mod spec;
mod tools;

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};
use tools::{Tools, output, run};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(message.into().into())
}

const USAGE: &str = "\
usage: cargo harness COMMAND

  setup                          download the pinned Blood, wasm2go and sample modules into .tools
  runtimes                       download the other runtimes that `measure` compares with
  blood [--update]               is there a newer release of Blood? Pins it if asked to
  check                          formatting, lints and all tests
  measure [--out DIR]            measure the KPIs, judge them, add this commit to the history, draw the charts
          [--rounds N]
  record --results FILE --out DIR  add measured results to the history in DIR, draw the charts
  render --out DIR               draw the charts again from the data in DIR
  spec [FILE...]                 run the official WebAssembly tests, or only the named files
  fuzz [--seed N] [--count N]    run random modules and compare with wasmtime
       [--again] [--mode MODE]     the modules of the last run; only one way of translating
  converter                      build the converter that is written in Blood
  converters [--rounds N]        time both converters with different numbers of threads
  compare [WASM...]              translate all test modules, or the given files, with both converters
          [--extract]              only write the modules to target/harness/compare/modules
  definitions                    print what each KPI means

The heavy commands are meant for GitHub Actions (.github/workflows/ci.yml).
";

fn main() -> ExitCode {
    match dispatch(std::env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: Vec<String>) -> Result<ExitCode> {
    // One of the measured programs, so nothing else may happen before it.
    if let [workload, reps] = &args[..]
        && workload == "zstd"
    {
        programs::native_zstd(reps.parse()?)?;
        return Ok(ExitCode::SUCCESS);
    }
    let tools = Tools::new();
    cache::trim(&tools)?;
    let option = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let out = option("--out").map_or(tools.root.join("target/kpi"), PathBuf::from);
    match args.first().map(String::as_str) {
        Some("setup") => tools.setup()?,
        Some("runtimes") => tools.setup_runtimes()?,
        Some("blood") => release::check(&tools, args.iter().any(|a| a == "--update"))?,
        Some("check") => return check(&tools),
        Some("measure") => return measure(&tools, &out, option("--rounds").map_or(Ok(5), |n| n.parse())?),
        Some("record") => _ = record(&tools, &out, &read_results(Path::new(option("--results").ok_or("record needs --results FILE")?))?)?,
        Some("render") => render(&out)?,
        // Steps of `measure` that run as separate processes.
        Some("build-programs") => programs::Programs::build(&tools)?,
        Some("converter-facts") => measure::converter_facts(&tools)?,
        Some("spec") => return spec(&tools, "spec", &spec::official(&tools), &args[1..], None),
        Some("fuzz") => {
            if !args.iter().any(|a| a == "--again") {
                let seed = option("--seed").map_or(Ok(0), |n| n.parse())?;
                spec::generate(&tools, seed, option("--count").map_or(Ok(240), |n| n.parse())?)?;
            }
            return spec(&tools, "fuzz", &spec::generated(&tools), &[], option("--mode"));
        }
        Some("converter") => converter::build(&tools)?,
        Some("converters") => {
            run(Command::new("cargo").args(["build", "--release"]).current_dir(&tools.root))?;
            converter::build(&tools)?;
            let mut results = measure::Results::new();
            converter::measure(&tools, option("--rounds").map_or(Ok(5), |n| n.parse())?, &mut results)?;
            println!("{}", kpi::converters(&results));
        }
        Some("compare") => return compare(&tools, &args[1..]),
        Some("definitions") => print!("{}", kpi::definitions()),
        _ => {
            print!("{USAGE}");
            return Ok(ExitCode::from(2));
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Runs a directory of `.wast` files in every mode and keeps the numbers for `measure`.
fn spec(tools: &Tools, group: &str, dir: &Path, only: &[String], mode: Option<&String>) -> Result<ExitCode> {
    run(Command::new("cargo").args(["build", "--release"]).current_dir(&tools.root))?;
    let (mut results, mut failed) = (measure::Results::new(), false);
    for mode in spec::MODES.iter().filter(|m| mode.is_none_or(|only| m.name == only)) {
        let outcome = spec::run(tools, mode, dir, only)?;
        let skipped = outcome.skipped.values().sum::<usize>();
        outcome.failures.iter().take(200).for_each(|f| println!("FAILED {f}"));
        outcome.skipped.iter().for_each(|(why, n)| println!("skipped {n:6}  {why}"));
        println!("{}: {} passed, {} failed, {skipped} skipped", mode.name, outcome.passed, outcome.failures.len());
        failed |= !outcome.failures.is_empty();
        let numbers = [
            ("passed", outcome.passed),
            ("failed", outcome.failures.len()),
            ("skipped", skipped),
            ("accesses", outcome.accesses),
            ("stopped", outcome.stopped),
        ];
        results.extend(numbers.map(|(what, n)| (format!("{group}.{}.{what}", mode.name), n as f64)));
    }
    write_results(&spec::results(tools, group), &results)?;
    Ok(if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}

fn compare(tools: &Tools, only: &[String]) -> Result<ExitCode> {
    run(Command::new("cargo").args(["build", "--release"]).current_dir(&tools.root))?;
    converter::build(tools)?;
    let extract = only.iter().any(|a| a == "--extract");
    let (modules, found) = converter::compare(tools, if extract { &[] } else { only }, extract)?;
    found.iter().take(100).for_each(|f| println!("DIFFERENT {f}"));
    println!("{modules} modules, {} differences", found.len());
    Ok(if found.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

fn check(tools: &Tools) -> Result<ExitCode> {
    tools.require()?;
    converter::check(tools)?;
    let fuzz = "fuzz/Cargo.toml";
    let steps: [&[&str]; 5] = [
        &["fmt", "--all", "--check"],
        &["fmt", "--manifest-path", fuzz, "--check"],
        &["clippy", "--release", "--workspace", "--all-targets", "--", "-D", "warnings"],
        &["clippy", "--release", "--manifest-path", fuzz, "--target-dir", "target/fuzz", "--", "-D", "warnings"],
        &["test", "--release", "--workspace"],
    ];
    let mut failed = vec![];
    for step in steps {
        println!("== cargo {}", step.join(" "));
        let status = Command::new("cargo").args(step).current_dir(&tools.root).env("BLOOD", tools.blood_script()).stdin(Stdio::null()).status()?;
        if !status.success() {
            failed.push(step[0]);
        }
    }
    if failed.is_empty() {
        return Ok(ExitCode::SUCCESS);
    }
    fail(format!("failed: {}", failed.join(", ")))
}

fn measure(tools: &Tools, out: &Path, rounds: u32) -> Result<ExitCode> {
    tools.require()?;
    fs::create_dir_all(out)?;
    run(Command::new("cargo").args(["build", "--release"]).current_dir(&tools.root))?;
    // By a child process, like everything large; see `measure::all`.
    run(Command::new(std::env::current_exe()?).arg("converter"))?;
    let results = measure::all(tools, rounds)?;
    write_results(&tools.root.join("target/harness/results.tsv"), &results)?;
    let (report, failures) = record(tools, out, &results)?;
    println!("{report}");
    if failures.is_empty() { Ok(ExitCode::SUCCESS) } else { fail(failures.join("\n       ")) }
}

/// Adds the results of the current commit to the history in `out`. Returns the report and the limits missed.
fn record(tools: &Tools, out: &Path, results: &measure::Results) -> Result<(String, Vec<String>)> {
    let git = |args: &[&str]| output(Command::new("git").args(args).current_dir(&tools.root)).unwrap_or_default();
    let commits = git(&["log", "--reverse", "--format=%h %cd", "--date=short"]);
    let commits: Vec<(&str, &str)> = commits.lines().filter_map(|l| l.split_once(' ')).collect();
    let (commit, date) = commits.last().copied().unwrap_or(("working-tree", ""));

    let path = out.join("history.tsv");
    let mut rows = history::read(&path)?;
    // Measuring a commit again replaces its row. Runs may finish in any order; unknown commits are newer ones.
    rows.retain(|r| r.commit != commit);
    rows.push(history::Row::new(commit.into(), date.into(), results));
    rows.sort_by_key(|r| commits.iter().position(|c| c.0 == r.commit).unwrap_or(usize::MAX));
    let at = rows.iter().position(|r| r.commit == commit).unwrap();
    let host = rows[at].get("host");
    let verdict = kpi::judge(results, &|kpi| {
        let mut earlier = rows[..at].iter().rev();
        if kpi.depends_on_host() { earlier.find(|r| host.is_some() && r.get("host") == host) } else { earlier.next() }
    });
    history::write(&path, &rows)?;

    let report = format!("# KPIs ({commit})\n\n{}\n## Details\n\n{}\n## How it is measured\n\n{}", verdict.markdown, kpi::details(results), kpi::definitions());
    // The program of an older commit may not know all that is in the results of the latest one, so it leaves them alone.
    if at + 1 == rows.len() {
        write_results(&out.join("results.tsv"), results)?;
        fs::write(out.join("KPI.md"), &report)?;
        render(out)?;
    } else {
        draw_progress(out, &rows)?;
    }
    Ok((report, verdict.failures))
}

fn write_results(path: &Path, results: &measure::Results) -> Result<()> {
    let text: String = results.iter().map(|(k, v)| format!("{k}\t{v:.4}\n")).collect();
    Ok(fs::write(path, text)?)
}

fn read_results(path: &Path) -> Result<measure::Results> {
    let text = fs::read_to_string(path)?;
    text.lines().filter_map(|l| l.split_once('\t')).map(|(k, v)| Ok((k.to_string(), v.parse()?))).collect()
}

fn draw_progress(out: &Path, rows: &[history::Row]) -> Result<()> {
    for theme in &chart::THEMES {
        fs::write(out.join(format!("progress-{}.svg", theme.name)), chart::progress(theme, rows))?;
    }
    Ok(())
}

fn render(out: &Path) -> Result<()> {
    draw_progress(out, &history::read(&out.join("history.tsv"))?)?;
    let results = read_results(&out.join("results.tsv"))?;
    for theme in &chart::THEMES {
        let charts = [
            ("comparison", chart::comparison(theme, &results, "go")),
            ("goasm", chart::comparison(theme, &results, "goasm")),
            ("runtimes", chart::runtimes(theme, &results)),
        ];
        for (file, chart) in charts {
            if let Some(chart) = chart {
                fs::write(out.join(format!("{file}-{}.svg", theme.name)), chart)?;
            }
        }
    }
    Ok(())
}
