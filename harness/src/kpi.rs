//! The KPIs: what each one means, its limit, and how a run is judged.

use crate::{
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

pub const KPIS: [Kpi; 36] = [
    Kpi {
        id: "correct",
        title: "結果の不一致",
        kind: Kind::Must,
        limit: Limit::AtMost(0.0),
        noise: 0.0,
        how: "全ワークロードの答えがwasm2go、各アロケータと一致しない回数。heap_stressが見つけた破損も含む",
        value: |r| get(r, "mismatches"),
    },
    Kpi {
        id: "run.time.worst",
        title: "実行時間 対wasm2go（最悪）",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: TIME,
        how: "8ワークロードの時間比のうち最も悪い値",
        value: |r| worst(r, "run", GO, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "run.memory.worst",
        title: "実行時ピークメモリ 対wasm2go（最悪）",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: MEMORY,
        how: "同じワークロードを走らせたプロセスの最大RSSの比。最も悪い値",
        value: |r| worst(r, "run", GO, &WORKLOADS, "peak_mb"),
    },
    Kpi {
        id: "convert.time.worst",
        title: "変換時間 対wasm2go（最悪）",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: 0.5,
        how: "zstd、cJSON、SQLiteの変換時間の比。最も悪い値",
        value: |r| worst(r, "convert", GO, &CONVERTED, "ms"),
    },
    Kpi {
        id: "convert.memory.worst",
        title: "変換ピークメモリ 対wasm2go（最悪）",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "同じ変換の最大RSSの比。最も悪い値",
        value: |r| worst(r, "convert", GO, &CONVERTED, "peak_mb"),
    },
    Kpi {
        id: "whole.time",
        title: "変換＋ビルド時間 対wasm2go",
        kind: Kind::Record,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "zstdを使う小さなプログラムが、空のキャッシュから完成するまでの時間の比。Bloodは中身のないプログラムでもこの値の4割ほどを使う",
        value: |r| ratio(r, "whole", GO, "zstd", "ms"),
    },
    Kpi {
        id: "whole.memory",
        title: "変換＋ビルドのピークメモリ 対wasm2go",
        kind: Kind::Record,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "上の手順の最大RSSの比。Bloodは、まっさらな環境では中身のないプログラムだけで約240MBを使う",
        value: |r| ratio(r, "whole", GO, "zstd", "peak_mb"),
    },
    Kpi {
        id: "heap.leak",
        title: "繰り返しで増えるメモリ",
        kind: Kind::Must,
        limit: Limit::AtMost(0.0),
        noise: 0.0,
        how: "JSON処理の2回目と12回目の線形メモリの差（ページ）",
        value: |r| Some(get(r, "heap.json.12.pages")? - get(r, "heap.json.2.pages")?),
    },
    Kpi {
        id: "run.time.mean",
        title: "実行時間 対wasm2go（平均）",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.80),
        noise: TIME,
        how: "8ワークロードの時間比の幾何平均",
        value: |r| mean(r, "run", GO, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "run.memory.mean",
        title: "実行時ピークメモリ 対wasm2go（平均）",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.70),
        noise: MEMORY,
        how: "最大RSSの比の幾何平均",
        value: |r| mean(r, "run", GO, &WORKLOADS, "peak_mb"),
    },
    Kpi {
        id: "run.count.worst",
        title: "命令数 対wasm2go（最悪）",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: COUNT,
        how: "同じWASM関数を同じ入力で呼び、CPUが実行した命令の数の比。最も悪い値",
        value: |r| worst(r, "run", GO, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "run.count.mean",
        title: "命令数 対wasm2go（平均）",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.80),
        noise: COUNT,
        how: "命令数の比の幾何平均",
        value: |r| mean(r, "run", GO, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "goasm.time.worst",
        title: "実行時間 対wasm2go標準（最悪）",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: TIME,
        how: "`-pure`を付けないwasm2goとの比。変換中にGoコンパイラの出力をアセンブリとして書き出すモード",
        value: |r| worst(r, "run", GOASM, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "goasm.memory.worst",
        title: "実行時ピークメモリ 対wasm2go標準（最悪）",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: MEMORY,
        how: "最大RSSの比のうち最も悪い値",
        value: |r| worst(r, "run", GOASM, &WORKLOADS, "peak_mb"),
    },
    Kpi {
        id: "goasm.convert.time.worst",
        title: "変換時間 対wasm2go標準（最悪）",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: 0.5,
        how: "zstd、cJSON、SQLiteの変換時間の比。wasm2goが呼ぶGoコンパイラの時間を含む。最も悪い値",
        value: |r| worst(r, "convert", GOASM, &CONVERTED, "ms"),
    },
    Kpi {
        id: "goasm.convert.memory.worst",
        title: "変換ピークメモリ 対wasm2go標準（最悪）",
        kind: Kind::Must,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "同じ変換の最大RSSの比。最も悪い値",
        value: |r| worst(r, "convert", GOASM, &CONVERTED, "peak_mb"),
    },
    Kpi {
        id: "goasm.whole.time",
        title: "変換＋ビルド時間 対wasm2go標準",
        kind: Kind::Record,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "`whole.time`と同じ手順を標準モードで行った場合との比",
        value: |r| ratio(r, "whole", GOASM, "zstd", "ms"),
    },
    Kpi {
        id: "goasm.whole.memory",
        title: "変換＋ビルドのピークメモリ 対wasm2go標準",
        kind: Kind::Record,
        limit: Limit::Below(1.0),
        noise: 0.2,
        how: "上の手順の最大RSSの比",
        value: |r| ratio(r, "whole", GOASM, "zstd", "peak_mb"),
    },
    Kpi {
        id: "goasm.time.mean",
        title: "実行時間 対wasm2go標準（平均）",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.80),
        noise: TIME,
        how: "8ワークロードの時間比の幾何平均",
        value: |r| mean(r, "run", GOASM, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "goasm.count.mean",
        title: "命令数 対wasm2go標準（平均）",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.80),
        noise: COUNT,
        how: "命令数の比の幾何平均",
        value: |r| mean(r, "run", GOASM, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "wavm.time.mean",
        title: "実行時間 対WAVM（平均）",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "WAVMで同じWASMを実行した時間との比の幾何平均。WAVMは事前にコンパイルし、実行だけを測る",
        value: |r| mean(r, "run", WAVM, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "wavm.time.worst",
        title: "実行時間 対WAVM（最悪）",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "8ワークロードの時間比のうち最も悪い値",
        value: |r| worst(r, "run", WAVM, &WORKLOADS, "ms"),
    },
    Kpi {
        id: "wavm.count.mean",
        title: "命令数 対WAVM（平均）",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.0),
        noise: COUNT,
        how: "同じ処理の命令数の比の幾何平均",
        value: |r| mean(r, "run", WAVM, &WORKLOADS, "minstr"),
    },
    Kpi {
        id: "native.time.mean",
        title: "実行時間 対ネイティブ（平均）",
        kind: Kind::Record,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "同じCのソースを`clang -O3`で直接ビルドしたものとの比（SQLiteを除く）。どこまで縮められるかの目安",
        value: |r| mean(r, "run", NATIVE, &WORKLOADS[..7], "ms"),
    },
    Kpi {
        id: "alloc.default",
        title: "デフォルトのarena 対 元のmalloc",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.90),
        noise: TIME,
        how: "cJSONの時間比（6MB級1回と1KB級2万回の幾何平均）",
        value: |r| allocators(r, "", ".own"),
    },
    Kpi {
        id: "alloc.fast",
        title: "--fast 対 デフォルト",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.95),
        noise: TIME,
        how: "同上。1に近いと、--fastのリスクを取る意味がない",
        value: |r| allocators(r, ".fast", ""),
    },
    Kpi {
        id: "heap.worst",
        title: "ヒープの大きさ 対 元のmalloc（最悪）",
        kind: Kind::Goal,
        limit: Limit::AtMost(1.5),
        noise: 0.0,
        how: "ランダム、固定物あり、サイズ変化、JSONの4種で、線形メモリの最大ページ数の比",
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
        title: "インスタンス1個の物理メモリ（KB）",
        kind: Kind::Goal,
        limit: Limit::AtMost(64.0),
        noise: 0.1,
        how: "zstdのインスタンスを32個増やしたときのRSSの増分",
        value: |r| get(r, "instance.kb"),
    },
    Kpi {
        id: "convert.covered",
        title: "変換できた関数（%）",
        kind: Kind::Goal,
        limit: Limit::AtLeast(100.0),
        noise: 0.0,
        how: "esbuild 0.28.2の全関数のうち",
        value: |r| get(r, "convert.esbuild.covered"),
    },
    Kpi {
        id: "convert.growth",
        title: "ソースの膨張（最悪、倍）",
        kind: Kind::Goal,
        limit: Limit::AtMost(8.0),
        noise: 0.01,
        how: "生成したコード ÷ WASM。zstd、cJSON、SQLite、esbuild",
        value: |r| ["zstd", "cjson", "sqlite", "esbuild"].iter().map(|n| get(r, &format!("convert.{n}.growth"))).try_fold(0f64, |a, b| Some(a.max(b?))),
    },
    Kpi {
        id: "convert.allocations",
        title: "変換器のメモリ確保（回／関数）",
        kind: Kind::Goal,
        limit: Limit::AtMost(0.5),
        noise: 0.05,
        how: "esbuildの変換中にヒープ確保を呼んだ回数 ÷ 関数の数",
        value: |r| get(r, "convert.esbuild.allocations"),
    },
    Kpi {
        id: "spec",
        title: "公式specテストの不合格",
        kind: Kind::Must,
        limit: Limit::AtMost(0.0),
        noise: 0.0,
        how: "WebAssembly 2.0の公式テスト（SIMD以外）のうち、期待と違った項目の数。`--strict`、指定なし、`--state-machines`の3通りで実行した合計。指定なしで仕様と異なると決めた動作（範囲外アクセスとシグナリングNaN）は数えない",
        value: |r| spec::MODES.iter().map(|m| get(r, &format!("spec.{}.failed", m.name))).sum(),
    },
    Kpi {
        id: "spec.coverage",
        title: "公式specテストの対象率（%）",
        kind: Kind::Record,
        limit: Limit::AtLeast(100.0),
        noise: 0.0,
        how: "全項目のうち、実行して合格した割合（`--strict`）。残りは、未対応の機能、モジュール間の連結、テキスト形式の検査",
        value: |r| {
            let of = |what: &str| get(r, &format!("spec.strict.{what}"));
            Some(100.0 * of("passed")? / (of("passed")? + of("failed")? + of("skipped")?))
        },
    },
    Kpi {
        id: "fuzz",
        title: "wasmtimeとの差分ファジングの不一致",
        kind: Kind::Must,
        limit: Limit::AtMost(0.0),
        noise: 0.0,
        how: "wasm-smithで作ったランダムなモジュール240個の関数を呼び、戻り値、停止の有無、メモリ全体の内容をwasmtimeと比べた不一致の数。公式specテストと同じ3通りの合計で、モジュールはコミットごとに変わる",
        value: |r| spec::MODES.iter().map(|m| get(r, &format!("fuzz.{}.failed", m.name))).sum(),
    },
    Kpi {
        id: "strict",
        title: "`--strict`で停止した範囲外アクセス（%）",
        kind: Kind::Must,
        limit: Limit::AtLeast(100.0),
        noise: 0.0,
        how: "公式specテストにある、メモリ範囲外のアクセスのうち、停止した割合",
        value: |r| Some(100.0 * get(r, "spec.strict.stopped")? / get(r, "spec.strict.accesses")?),
    },
    Kpi {
        id: "strict.time",
        title: "`--strict`の実行時間 対 指定なし",
        kind: Kind::Record,
        limit: Limit::AtMost(1.0),
        noise: TIME,
        how: "zstdと6MB級のcJSONの時間比（幾何平均）",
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

/// Judges a run against the limits and against the previous commit's values.
pub fn judge(results: &Results, before: &dyn Fn(&str) -> Option<f64>) -> Verdict {
    let mut failures = vec![];
    let mut out = String::from("| 種別 | KPI | 目標 | 前回 | 今回 | 判定 |\n|---|---|---|---|---|---|\n");
    for kpi in &KPIS {
        let limit = match kpi.limit {
            Limit::Below(l) => format!("{}未満", number(l)),
            Limit::AtMost(l) => format!("{}以下", number(l)),
            Limit::AtLeast(l) => format!("{}以上", number(l)),
        };
        let kind = match kpi.kind {
            Kind::Must => "**必須**",
            Kind::Goal => "目標",
            Kind::Record => "記録",
        };
        let (value, before) = (kpi.value(results), before(kpi.id));
        let worse = value.zip(before).is_some_and(|(v, b)| kpi.worse(v, b));
        let state = match value {
            None if kpi.kind == Kind::Must => "❌ 測れていない",
            None => "— 未計測",
            Some(_) if kpi.kind == Kind::Record => "—",
            Some(v) if !kpi.met(v) && kpi.kind == Kind::Must => "❌ 必須条件に違反",
            Some(_) if worse => "❌ 前回より悪化",
            Some(v) if !kpi.met(v) => "⚠️ 未達",
            Some(_) => "✅",
        };
        let show = |v: Option<f64>| v.map_or("—".into(), number);
        if state.starts_with('❌') {
            failures.push(format!("{}: {} ({state}, 目標 {limit}, 前回 {})", kpi.title, show(value), show(before)));
        }
        writeln!(out, "| {kind} | {} | {limit} | {} | {} | {state} |", kpi.title, show(before), show(value)).unwrap();
    }
    Verdict { markdown: out, failures }
}

pub fn definitions() -> String {
    let mut out = String::from("| ID | KPI | 測り方 |\n|---|---|---|\n");
    KPIS.iter().for_each(|k| writeln!(out, "| `{}` | {} | {} |", k.id, k.title, k.how).unwrap());
    out
}

/// Raw numbers side by side, for reading a KPI's cause.
pub fn details(results: &Results) -> String {
    let mut out = String::new();
    for (tool, title) in [("go", "wasm2go -pure"), ("goasm", "wasm2go標準")] {
        writeln!(out, "**{title}との比較**（blood / wasm2go / 比）\n\n| 処理 | 時間 ms | ピークMB | 百万命令 |\n|---|---|---|---|").unwrap();
        let rows = WORKLOADS.iter().map(|w| ("run", *w)).chain(CONVERTED.iter().map(|w| ("convert", *w))).chain([("whole", "zstd")]);
        for (group, name) in rows {
            let step = match group {
                "run" => "実行",
                "convert" => "変換",
                _ => "変換＋ビルド",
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
    out +=
        "| 実行 | 時間 ms（blood / WAVM / ネイティブ） | 百万命令（blood / WAVM / ネイティブ） | ピークMB（blood / WAVM / ネイティブ） |\n|---|---|---|---|\n";
    for name in WORKLOADS {
        write!(out, "| {name} |").unwrap();
        for what in ["ms", "minstr", "peak_mb"] {
            let side = |tool: &str| get(results, &format!("run.{tool}.{name}.{what}")).map_or("—".into(), |v| format!("{v:.1}"));
            write!(out, " {} / {} / {} |", side("blood"), side("wavm"), side("native")).unwrap();
        }
        out.push('\n');
    }
    out
}
