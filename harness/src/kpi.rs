//! The KPIs: what each one means, its limit, and how a run is judged.

use crate::{
    converter::{MEASURED, THREADS},
    history::Row,
    measure::{CONVERTED, Results, WORKLOADS},
    spec,
};
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Must hold. The harness fails otherwise.
    Must,
    /// A goal. Missing it is reported, not failed; getting worse than the previous commit fails.
    Goal,
    /// Written down only: mostly decided by the Blood compiler, not by this project.
    Record,
}

#[derive(Clone, Copy)]
pub enum Limit {
    Below(f64),
    AtMost(f64),
    AtLeast(f64),
}

pub struct Kpi {
    pub id: &'static str,
    pub title: &'static str,
    pub kind: Kind,
    pub limit: Limit,
    /// How much worse than the previous commit still counts as noise, as a fraction.
    pub noise: f64,
    pub how: &'static str,
    value: fn(&Results) -> Option<f64>,
}

fn get(results: &Results, key: &str) -> Option<f64> {
    results.get(key).copied()
}

/// One tool divided by another, so below 1 is better.
pub fn ratio(results: &Results, group: &str, (tool, base): (&str, &str), name: &str, what: &str) -> Option<f64> {
    Some(get(results, &format!("{group}.{tool}.{name}.{what}"))? / get(results, &format!("{group}.{base}.{name}.{what}"))?)
}

const GO: (&str, &str) = ("blood", "go");
/// wasm2go without `-pure`.
const GOASM: (&str, &str) = ("blood", "goasm");
const WAVM: (&str, &str) = ("blood", "wavm");
const WASMER: (&str, &str) = ("blood", "wasmer");
const WASMTIME: (&str, &str) = ("blood", "wasmtime");
const NATIVE: (&str, &str) = ("blood", "native");

fn worst(results: &Results, group: &str, pair: (&str, &str), names: &[&str], what: &str) -> Option<f64> {
    names.iter().map(|n| ratio(results, group, pair, n, what)).try_fold(0f64, |a, b| Some(a.max(b?)))
}

pub fn mean(results: &Results, group: &str, pair: (&str, &str), names: &[&str], what: &str) -> Option<f64> {
    let sum = names.iter().map(|n| ratio(results, group, pair, n, what)).try_fold(0f64, |a, b| Some(a + b?.ln()))?;
    Some((sum / names.len() as f64).exp())
}

/// How one allocator compares with another over both JSON workloads.
fn allocators(results: &Results, a: &str, b: &str) -> Option<f64> {
    let one = |w: &str| Some(get(results, &format!("run.blood.{w}{a}.ms"))? / get(results, &format!("run.blood.{w}{b}.ms"))?);
    Some((one("json")? * one("json_small")?).sqrt())
}

const TIME: f64 = 0.10;
const COUNT: f64 = 0.02;
const MEMORY: f64 = 0.06;

/// Whether a KPI sums up all workloads, so that adding one changes it.
fn covers_workloads(id: &str) -> bool {
    ["run.", "goasm.", "wavm.", "wasmer.", "wasmtime.", "native."].iter().any(|p| id.starts_with(p)) && ![".convert.", ".whole."].iter().any(|p| id.contains(p))
}

pub const KPIS: [Kpi; 44] = [
    Kpi {
        id: "workloads",
        title: "Workloads",
        kind: Kind::Record,
        limit: Limit::AtLeast(8.0),
        noise: 0.0,
        how: "Number of workloads that the run-time KPIs cover. When it changes, those are not compared with the previous commit",
        value: |_| Some(WORKLOADS.len() as f64),
    },
    Kpi {
        id: "host",
        title: "Processor of the host",
        kind: Kind::Record,
        limit: Limit::AtLeast(0.0),
        noise: 0.0,
        how: "The part number that Linux reports. GitHub's hosts differ in speed, and not every engine by as much, so times are compared with the latest earlier commit measured on the same processor",
        value: |r| get(r, "host.cpu"),
    },
    Kpi {
        id: "correct",
        title: "Wrong results",
        kind: Kind::Must,
        limit: Limit::AtMost(0.0),
        noise: 0.0,
        how: "How often the answer of any workload differs from wasm2go or between allocators, plus the corruption that heap_stress finds",
        value: |r| get(r, "mismatches"),
    },
    Kpi {
        id: "run.time.worst",
        title: "Run time vs wasm2go (worst)",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: TIME,
        how: "Worst time ratio among the 8 workloads",
        value: |r| worst(r, "run", GO, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "run.memory.worst",
        title: "Peak memory at run time vs wasm2go (worst)",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: MEMORY,
        how: "Worst ratio of the maximum RSS of processes that run the same workload",
        value: |r| worst(r, "run", GO, &WORKLOADS, "peak_mb"),
    },
    Kpi {
        id: "convert.time.worst",
        title: "Translation time vs wasm2go (worst)",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: 0.5,
        how: "Worst ratio of the time to translate zstd, cJSON and SQLite",
        value: |r| worst(r, "convert", GO, &CONVERTED, "ms"),
    },
    Kpi {
        id: "convert.memory.worst",
        title: "Peak memory of translation vs wasm2go (worst)",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "Worst ratio of the maximum RSS during the same translations",
        value: |r| worst(r, "convert", GO, &CONVERTED, "peak_mb"),
    },
    Kpi {
        id: "whole.time",
        title: "Translate + build time vs wasm2go",
        kind: Kind::Record,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "Ratio of the time until a small program that uses zstd is finished, starting with empty caches. Blood needs about 40% of this even for an empty program",
        value: |r| ratio(r, "whole", GO, "zstd", "ms"),
    },
    Kpi {
        id: "whole.memory",
        title: "Peak memory of translate + build vs wasm2go",
        kind: Kind::Record,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "Ratio of the maximum RSS of the steps above. On a clean machine, Blood needs about 240 MB for an empty program alone",
        value: |r| ratio(r, "whole", GO, "zstd", "peak_mb"),
    },
    Kpi {
        id: "heap.leak",
        title: "Memory growth over repetitions",
        kind: Kind::Must,
        limit: Limit::AtMost(0.0),
        noise: 0.0,
        how: "Difference in linear memory between the 2nd and the 12th round of JSON processing (pages)",
        value: |r| Some(get(r, "heap.json.12.pages")? - get(r, "heap.json.2.pages")?),
    },
    Kpi {
        id: "run.time.mean",
        title: "Run time vs wasm2go (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.80),
        noise: TIME,
        how: "Geometric mean of the time ratios of the 8 workloads",
        value: |r| mean(r, "run", GO, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "run.memory.mean",
        title: "Peak memory at run time vs wasm2go (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.70),
        noise: MEMORY,
        how: "Geometric mean of the ratios of maximum RSS",
        value: |r| mean(r, "run", GO, &WORKLOADS, "peak_mb"),
    },
    Kpi {
        id: "run.count.worst",
        title: "Instructions vs wasm2go (worst)",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: COUNT,
        how: "Worst ratio of CPU instructions executed when the same Wasm function is called with the same input",
        value: |r| worst(r, "run", GO, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "run.count.mean",
        title: "Instructions vs wasm2go (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.80),
        noise: COUNT,
        how: "Geometric mean of the instruction ratios",
        value: |r| mean(r, "run", GO, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "goasm.time.worst",
        title: "Run time vs wasm2go default (worst)",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: TIME,
        how: "Ratio to wasm2go without `-pure`, the mode that writes the output of the Go compiler as assembly during translation",
        value: |r| worst(r, "run", GOASM, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "goasm.memory.worst",
        title: "Peak memory at run time vs wasm2go default (worst)",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: MEMORY,
        how: "Worst ratio of maximum RSS",
        value: |r| worst(r, "run", GOASM, &WORKLOADS, "peak_mb"),
    },
    Kpi {
        id: "goasm.convert.time.worst",
        title: "Translation time vs wasm2go default (worst)",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: 0.5,
        how: "Worst ratio of the time to translate zstd, cJSON and SQLite, including the Go compiler that wasm2go calls",
        value: |r| worst(r, "convert", GOASM, &CONVERTED, "ms"),
    },
    Kpi {
        id: "goasm.convert.memory.worst",
        title: "Peak memory of translation vs wasm2go default (worst)",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "Worst ratio of the maximum RSS during the same translations",
        value: |r| worst(r, "convert", GOASM, &CONVERTED, "peak_mb"),
    },
    Kpi {
        id: "goasm.whole.time",
        title: "Translate + build time vs wasm2go default",
        kind: Kind::Record,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "Ratio to the steps of `whole.time` in the default mode",
        value: |r| ratio(r, "whole", GOASM, "zstd", "ms"),
    },
    Kpi {
        id: "goasm.whole.memory",
        title: "Peak memory of translate + build vs wasm2go default",
        kind: Kind::Record,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "Ratio of the maximum RSS of the steps above",
        value: |r| ratio(r, "whole", GOASM, "zstd", "peak_mb"),
    },
    Kpi {
        id: "goasm.time.mean",
        title: "Run time vs wasm2go default (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.80),
        noise: TIME,
        how: "Geometric mean of the time ratios of the 8 workloads",
        value: |r| mean(r, "run", GOASM, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "goasm.count.mean",
        title: "Instructions vs wasm2go default (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.80),
        noise: COUNT,
        how: "Geometric mean of the instruction ratios",
        value: |r| mean(r, "run", GOASM, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "wavm.time.mean",
        title: "Run time vs WAVM (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "Geometric mean of the ratios to the time that WAVM needs for the same Wasm. WAVM compiles ahead of time, and only execution is measured",
        value: |r| mean(r, "run", WAVM, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "wavm.time.worst",
        title: "Run time vs WAVM (worst)",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "Worst time ratio among the 8 workloads",
        value: |r| worst(r, "run", WAVM, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "wavm.count.mean",
        title: "Instructions vs WAVM (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: COUNT,
        how: "Geometric mean of the instruction ratios for the same work",
        value: |r| mean(r, "run", WAVM, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "wasmer.time.mean",
        title: "Run time vs Wasmer (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.9),
        noise: TIME,
        how: "Geometric mean of the ratios to the time that Wasmer needs for the same Wasm, compiled ahead of time with LLVM, its best compiler. Only execution is measured",
        value: |r| mean(r, "run", WASMER, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "wasmer.time.worst",
        title: "Run time vs Wasmer (worst)",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "Worst time ratio among the 8 workloads",
        value: |r| worst(r, "run", WASMER, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "wasmer.count.mean",
        title: "Instructions vs Wasmer (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.9),
        noise: COUNT,
        how: "Geometric mean of the instruction ratios for the same work",
        value: |r| mean(r, "run", WASMER, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "wasmtime.time.mean",
        title: "Run time vs Wasmtime (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.8),
        noise: TIME,
        how: "Geometric mean of the ratios to the time that Wasmtime needs for the same Wasm, compiled ahead of time with its default settings. Only execution is measured",
        value: |r| mean(r, "run", WASMTIME, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "wasmtime.time.worst",
        title: "Run time vs Wasmtime (worst)",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "Worst time ratio among the 8 workloads",
        value: |r| worst(r, "run", WASMTIME, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "wasmtime.count.mean",
        title: "Instructions vs Wasmtime (mean)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.8),
        noise: COUNT,
        how: "Geometric mean of the instruction ratios for the same work",
        value: |r| mean(r, "run", WASMTIME, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "native.time.mean",
        title: "Run time vs native (mean)",
        kind: Kind::Record,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "Ratio to the same C source built directly with `clang -O3` (without SQLite). Shows how much room is left",
        value: |r| mean(r, "run", NATIVE, &WORKLOADS[..7], "ms"),
    },
    Kpi {
        id: "alloc.default",
        title: "Default arena vs original malloc",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.90),
        noise: TIME,
        how: "Time ratio for cJSON (geometric mean of one 6 MB document and 20,000 documents of 1 KB)",
        value: |r| allocators(r, "", ".own"),
    },
    Kpi {
        id: "alloc.fast",
        title: "--fast vs default",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.95),
        noise: TIME,
        how: "As above. Close to 1, --fast is not worth its risks",
        value: |r| allocators(r, ".fast", ""),
    },
    Kpi {
        id: "heap.worst",
        title: "Heap size vs original malloc (worst)",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.5),
        noise: 0.0,
        how: "Ratio of the largest number of linear memory pages in four patterns: random, with long-lived blocks, changing sizes, JSON",
        value: |r| {
            ["random", "pinned", "sizes"]
                .iter()
                .map(|k| (format!("heap.{k}.pages"), format!("heap.{k}.own.pages")))
                .chain([("heap.json.12.pages".into(), "heap.json.own.12.pages".into())])
                .map(|(a, b)| Some(get(r, &a)? / get(r, &b)?))
                .try_fold(0f64, |a, b| Some(a.max(b?)))
        },
    },
    Kpi {
        id: "instance.kb",
        title: "Physical memory per instance (KB)",
        kind: Kind::Goal,
        limit: Limit::AtMost(64.0),
        noise: 0.1,
        how: "Growth of the RSS per instance from 1024 to 3072 zstd instances",
        value: |r| get(r, "instance.kb"),
    },
    Kpi {
        id: "convert.covered",
        title: "Functions translated (%)",
        kind: Kind::Goal,
        limit: Limit::AtLeast(100.0),
        noise: 0.0,
        how: "Of all functions in esbuild 0.28.2",
        value: |r| get(r, "convert.esbuild.covered"),
    },
    Kpi {
        id: "convert.growth",
        title: "Source growth (worst, factor)",
        kind: Kind::Goal,
        limit: Limit::AtMost(8.0),
        noise: 0.01,
        how: "Generated code ÷ Wasm, for zstd, cJSON, SQLite and esbuild",
        value: |r| ["zstd", "cjson", "sqlite", "esbuild"].iter().map(|n| get(r, &format!("convert.{n}.growth"))).try_fold(0f64, |a, b| Some(a.max(b?))),
    },
    Kpi {
        id: "convert.allocations",
        title: "Allocations in the translator (per function)",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.5),
        noise: 0.05,
        how: "Heap allocations while translating esbuild on one thread ÷ number of functions",
        value: |r| get(r, "convert.esbuild.allocations"),
    },
    Kpi {
        id: "spec",
        title: "Official spec tests failed",
        kind: Kind::Must,
        limit: Limit::AtMost(0.0),
        noise: 0.0,
        how: "Assertions of the official WebAssembly 2.0 tests (without SIMD) with an unexpected result, in total for `--strict`, no options, `--restructure` and `--state-machines`. Does not count where the default differs from the specification on purpose (out-of-bounds accesses and signaling NaN)",
        value: |r| spec::MODES.iter().map(|m| get(r, &format!("spec.{}.failed", m.name))).sum(),
    },
    Kpi {
        id: "spec.coverage",
        title: "Official spec tests covered (%)",
        kind: Kind::Record,
        limit: Limit::AtLeast(100.0),
        noise: 0.0,
        how: "Share of all assertions that ran and passed (`--strict`). The others need unsupported features, link modules or test the text format",
        value: |r| {
            let of = |what: &str| get(r, &format!("spec.strict.{what}"));
            Some(100.0 * of("passed")? / (of("passed")? + of("failed")? + of("skipped")?))
        },
    },
    Kpi {
        id: "fuzz",
        title: "Differences from wasmtime in fuzzing",
        kind: Kind::Must,
        limit: Limit::AtMost(0.0),
        noise: 0.0,
        how: "Calls the functions of 240 random modules, a third of them from wasm-smith, and counts differences from wasmtime in results, traps and the whole memory. Total for the same four modes as the spec tests. The modules change with every commit",
        value: |r| spec::MODES.iter().map(|m| get(r, &format!("fuzz.{}.failed", m.name))).sum(),
    },
    Kpi {
        id: "strict",
        title: "Out-of-bounds accesses that trap with `--strict` (%)",
        kind: Kind::Must,
        limit: Limit::AtLeast(100.0),
        noise: 0.0,
        how: "Share of the out-of-bounds memory accesses in the official spec tests that trapped",
        value: |r| Some(100.0 * get(r, "spec.strict.stopped")? / get(r, "spec.strict.accesses")?),
    },
    Kpi {
        id: "strict.time",
        title: "Run time with `--strict` vs default",
        kind: Kind::Record,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "Time ratio for zstd and cJSON with a 6 MB document (geometric mean)",
        value: |r| {
            let one = |w: &str| Some(get(r, &format!("run.blood.{w}.strict.ms"))? / get(r, &format!("run.blood.{w}.ms"))?);
            Some((one("zstd")? * one("json")?).sqrt())
        },
    },
];

impl Kpi {
    pub fn value(&self, results: &Results) -> Option<f64> {
        (self.value)(results)
    }

    fn met(&self, value: f64) -> bool {
        match self.limit {
            Limit::Below(l) => value < l,
            Limit::AtMost(l) => value <= l,
            Limit::AtLeast(l) => value >= l,
        }
    }

    /// Whether the value depends on how fast the host is.
    pub fn depends_on_host(&self) -> bool {
        self.noise == TIME
    }

    fn worse(&self, value: f64, before: f64) -> bool {
        // The history keeps four digits.
        let value = (value * 1e4).round() / 1e4;
        match self.limit {
            Limit::AtLeast(_) => value < before * (1.0 - self.noise) - 1e-9,
            _ => value > before * (1.0 + self.noise) + 1e-9,
        }
    }
}

pub fn number(value: f64) -> String {
    if value == value.trunc() || value.abs() >= 100.0 { format!("{value:.0}") } else { format!("{value:.2}") }
}

pub struct Verdict {
    pub markdown: String,
    pub failures: Vec<String>,
}

/// Judges a run against the limits and against the earlier commit that `earlier` finds for a KPI.
pub fn judge<'a>(results: &Results, earlier: &dyn Fn(&Kpi) -> Option<&'a Row>) -> Verdict {
    let mut failures = vec![];
    let mut out = String::from("| Kind | KPI | Limit | Before | Now | Verdict |\n|---|---|---|---|---|---|\n");
    for kpi in &KPIS {
        let limit = match kpi.limit {
            Limit::Below(l) => format!("below {}", number(l)),
            Limit::AtMost(l) => format!("at most {}", number(l)),
            Limit::AtLeast(l) => format!("at least {}", number(l)),
        };
        let kind = match kpi.kind {
            Kind::Must => "**must**",
            Kind::Goal => "goal",
            Kind::Record => "record",
        };
        let earlier = earlier(kpi);
        let (value, before) = (kpi.value(results), earlier.and_then(|r| r.get(kpi.id)));
        let same_workloads = earlier.and_then(|r| r.get("workloads")) == Some(WORKLOADS.len() as f64);
        let comparable = same_workloads || !covers_workloads(kpi.id);
        let worse = comparable && value.zip(before).is_some_and(|(v, b)| kpi.worse(v, b));
        let state = match value {
            None if kpi.kind == Kind::Must => "❌ could not be measured",
            None => "— not measured",
            Some(_) if kpi.kind == Kind::Record => "—",
            Some(v) if !kpi.met(v) && kpi.kind == Kind::Must => "❌ required, but missed",
            Some(_) if worse => "❌ worse than before",
            Some(v) if !kpi.met(v) => "⚠️ not reached yet",
            Some(_) => "✅",
        };
        let show = |v: Option<f64>| v.map_or("—".into(), number);
        if state.starts_with('❌') {
            failures.push(format!("{}: {} ({state}, limit: {limit}, before: {})", kpi.title, show(value), show(before)));
        }
        writeln!(out, "| {kind} | {} | {limit} | {} | {} | {state} |", kpi.title, show(before), show(value)).unwrap();
    }
    Verdict { markdown: out, failures }
}

pub fn definitions() -> String {
    let mut out = String::from("| ID | KPI | How it is measured |\n|---|---|---|\n");
    KPIS.iter().for_each(|k| writeln!(out, "| `{}` | {} | {} |", k.id, k.title, k.how).unwrap());
    out
}

/// Raw numbers side by side, for reading a KPI's cause.
pub fn details(results: &Results) -> String {
    let mut out = String::new();
    for (tool, title) in [("go", "wasm2go -pure"), ("goasm", "wasm2go default")] {
        writeln!(out, "**Compared with {title}** (blood / wasm2go / ratio)\n\n| Step | Time, ms | Peak, MB | Million instructions |\n|---|---|---|---|")
            .unwrap();
        let rows = WORKLOADS.iter().map(|w| ("run", *w)).chain(CONVERTED.iter().map(|w| ("convert", *w))).chain([("whole", "zstd")]);
        for (group, name) in rows {
            let step = match group {
                "run" => "run",
                "convert" => "translate",
                _ => "translate + build",
            };
            write!(out, "| {step} {name} |").unwrap();
            for what in ["ms", "peak_mb", "minstr"] {
                let side = |tool: &str| get(results, &format!("{group}.{tool}.{name}.{what}"));
                match side("blood").zip(side(tool)) {
                    Some((a, b)) => write!(out, " {a:.1} / {b:.1} / **{:.2}** |", a / b).unwrap(),
                    None => out += " — |",
                }
            }
            out.push('\n');
        }
        out.push('\n');
    }
    let engines = [("blood", "blood"), ("wavm", "WAVM"), ("wasmer", "Wasmer"), ("wasmtime", "Wasmtime"), ("native", "native")];
    let names = engines.map(|e| e.1).join(" / ");
    writeln!(out, "| Run | Time, ms ({names}) | Million instructions ({names}) | Peak, MB ({names}) |\n|---|---|---|---|").unwrap();
    for name in WORKLOADS {
        write!(out, "| {name} |").unwrap();
        for what in ["ms", "minstr", "peak_mb"] {
            let side = |tool: &str| get(results, &format!("run.{tool}.{name}.{what}")).map_or("—".into(), |v| format!("{v:.1}"));
            write!(out, " {} |", engines.map(|e| side(e.0)).join(" / ")).unwrap();
        }
        out.push('\n');
    }
    out + &converters(results)
}

/// The converter in Blood and the one in Rust.
pub fn converters(results: &Results) -> String {
    let mut out = String::from(
        "\n**The converter in Blood and the one in Rust**, by number of threads (time, ms / peak, MB / million instructions)\n\n| Module | Converter |",
    );
    THREADS.iter().for_each(|t| write!(out, " {t} |").unwrap());
    out += "\n|---|---|";
    THREADS.iter().for_each(|_| out += "---|");
    out.push('\n');
    for name in MEASURED {
        for (engine, title) in [("blood", "Blood"), ("rust", "Rust")] {
            write!(out, "| {name} | {title} |").unwrap();
            for threads in THREADS {
                let value = |what: &str| get(results, &format!("self.{engine}.{name}.{threads}.{what}")).map_or("—".into(), |v| format!("{v:.1}"));
                write!(out, " {} / {} / {} |", value("ms"), value("peak_mb"), value("minstr")).unwrap();
            }
            out.push('\n');
        }
    }
    out
}
