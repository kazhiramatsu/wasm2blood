//! Draws the README's charts as SVG, one file for light and one for dark backgrounds.

use crate::{
    history::Row,
    kpi::ratio,
    measure::{Results, WORKLOADS},
};
use std::fmt::Write;

pub struct Theme {
    pub name: &'static str,
    surface: &'static str,
    ink: &'static str,
    quiet: &'static str,
    grid: &'static str,
    series: [&'static str; 3],
}

pub const THEMES: [Theme; 2] = [
    Theme { name: "light", surface: "#ffffff", ink: "#191919", quiet: "#666666", grid: "#e4e4e4", series: ["#257de0", "#f47230", "#00b894"] },
    Theme { name: "dark", surface: "#191919", ink: "#efefef", quiet: "#9c9c9c", grid: "#333333", series: ["#338ced", "#e76624", "#00a888"] },
];

const WIDTH: f64 = 780.0;

struct Svg(String);

impl Svg {
    fn new(theme: &Theme, height: f64, title: &str, subtitle: &str) -> Self {
        let mut svg = Svg(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH} {height}\" width=\"{WIDTH}\" height=\"{height}\" role=\"img\" aria-label=\"{title}\" font-family=\"system-ui, sans-serif\">\n<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
            theme.surface
        ));
        svg.text(16.0, 26.0, 15, theme.ink, "start", title);
        svg.text(16.0, 45.0, 12, theme.quiet, "start", subtitle);
        svg
    }

    fn text(&mut self, x: f64, y: f64, size: u32, color: &str, anchor: &str, text: &str) {
        let weight = if size > 14 { " font-weight=\"600\"" } else { "" };
        writeln!(self.0, "<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" fill=\"{color}\" text-anchor=\"{anchor}\"{weight}>{text}</text>").unwrap();
    }

    fn line(&mut self, from: (f64, f64), to: (f64, f64), color: &str, style: &str) {
        writeln!(self.0, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{color}\" {style}/>", from.0, from.1, to.0, to.1).unwrap();
    }

    fn finish(mut self) -> String {
        self.0 += "</svg>\n";
        self.0
    }
}

const REFERENCE: &str = "stroke-width=\"1.5\" stroke-dasharray=\"6 4\"";

/// Every workload in the latest commit, relative to another engine.
pub fn comparison(theme: &Theme, results: &Results, base: &str) -> Option<String> {
    let value = |tool: &str, workload: &str, what: &str| ratio(results, "run", (tool, base), workload, what);
    // WAVM keeps a whole compiler in memory, so its peak says nothing about the code.
    let native = base == "wavm";
    let panels: Vec<(&str, &str)> = [("Run time", "ms"), ("Peak memory", "peak_mb"), ("Instructions", "minstr")]
        .into_iter()
        .filter(|p| value("blood", WORKLOADS[0], p.1).is_some() && !(native && p.1 == "peak_mb"))
        .collect();
    if panels.is_empty() {
        return None;
    }
    let (name, subtitle) = match base {
        "go" => ("wasm2go -pure", "The mode that writes Go source. Same Wasm, same input. Left of the dashed line, wasm2blood wins."),
        "goasm" => ("wasm2go default", "The mode that writes assembly. Same Wasm, same input. Left of the dashed line, wasm2blood wins."),
        _ => ("WAVM", "WAVM compiled ahead of time; only execution counts. Vertical marks: the same C source built natively."),
    };
    let (top, row, left) = (84.0, 26.0, 96.0);
    let height = top + row * WORKLOADS.len() as f64 + 20.0;
    let title = format!("Compared with {name} ({name} = 1.00, shorter is better)");
    let mut svg = Svg::new(theme, height, &title, subtitle);
    let width = (WIDTH - left - 16.0) / panels.len() as f64;
    let most = panels
        .iter()
        .flat_map(|p| WORKLOADS.iter().map(|w| (*w, p.1)))
        .flat_map(|(w, what)| [value("blood", w, what), value("native", w, what).filter(|_| native)])
        .flatten()
        .fold(1.0, f64::max);
    for (i, workload) in WORKLOADS.iter().enumerate() {
        svg.text(left - 10.0, top + row * i as f64 + 15.0, 12, theme.ink, "end", workload);
    }
    for (p, (title, what)) in panels.iter().enumerate() {
        let x = left + width * p as f64;
        let scale = (width - 72.0) / most;
        let end = top + row * WORKLOADS.len() as f64;
        svg.text(x, top - 14.0, 12, theme.quiet, "start", title);
        svg.line((x, top), (x, end), theme.grid, "stroke-width=\"1\"");
        svg.line((x + scale, top - 6.0), (x + scale, end), theme.quiet, REFERENCE);
        for (i, workload) in WORKLOADS.iter().enumerate() {
            let Some(blood) = value("blood", workload, what) else { continue };
            let (y, w) = (top + row * i as f64 + 3.0, (blood * scale).max(4.0));
            writeln!(
                svg.0,
                "<path d=\"M{x:.1} {y:.1}h{:.1}a4 4 0 0 1 4 4v8a4 4 0 0 1 -4 4h{:.1}z\" fill=\"{}\"><title>{workload} {title}: {blood:.2}</title></path>",
                w - 4.0,
                4.0 - w,
                theme.series[0]
            )
            .unwrap();
            svg.text(x + width - 24.0, y + 12.0, 12, theme.ink, "end", &format!("{blood:.2}"));
            let native = if native { value("native", workload, what) } else { None };
            if let Some(native) = native {
                let at = x + native * scale;
                svg.line((at, y - 2.0), (at, y + 18.0), theme.surface, "stroke-width=\"6\"");
                svg.line((at, y - 2.0), (at, y + 18.0), theme.ink, "stroke-width=\"2.5\"");
            }
        }
    }
    Some(svg.finish())
}

/// The KPI averages from the first commit to the latest one.
pub fn progress(theme: &Theme, rows: &[Row]) -> String {
    let series = [("Run time", "run.time.mean"), ("Peak memory", "run.memory.mean"), ("Instructions", "run.count.mean")];
    let (left, right, top, bottom) = (52.0, WIDTH - 150.0, 68.0, 262.0);
    let subtitle = match rows {
        [] => "No measurements yet".into(),
        [one] => format!("First commit {} ({})", one.commit, one.date),
        [first, .., last] => {
            format!("From the first commit {} ({}) to the latest {} ({}), {} measurements", first.commit, first.date, last.commit, last.date, rows.len())
        }
    };
    let mut svg = Svg::new(theme, 304.0, "Progress by commit (wasm2go -pure = 1.00, lower is better)", &subtitle);
    let values = rows.iter().flat_map(|r| series.iter().filter_map(|s| r.get(s.1)));
    let ticks = (values.fold(1.0, f64::max) / 0.25 + 0.2).ceil() as u32;
    let y = |v: f64| bottom - (bottom - top) * v / (f64::from(ticks) * 0.25);
    let x = |i: usize| if rows.len() < 2 { (left + right) / 2.0 } else { left + 14.0 + (right - left - 28.0) * i as f64 / (rows.len() - 1) as f64 };
    for tick in 0..=ticks {
        let v = f64::from(tick) * 0.25;
        svg.text(left - 8.0, y(v) + 4.0, 11, theme.quiet, "end", &format!("{v:.2}"));
        if tick != 4 {
            svg.line((left, y(v)), (right, y(v)), theme.grid, "stroke-width=\"1\"");
        }
    }
    svg.line((left, y(1.0)), (right, y(1.0)), theme.quiet, REFERENCE);
    svg.text(right, y(1.0) - 6.0, 11, theme.quiet, "end", "wasm2go 1.00");
    // Labels under a readable number of commits, always with the first and the latest.
    let step = rows.len().div_ceil(8).max(1);
    for (i, row) in rows.iter().enumerate().filter(|(i, _)| *i == rows.len() - 1 || (i % step == 0 && i + step < rows.len())) {
        svg.text(x(i), bottom + 18.0, 11, theme.quiet, "middle", &row.commit);
        svg.text(x(i), bottom + 32.0, 11, theme.quiet, "middle", row.date.get(5..10).unwrap_or(""));
    }
    let mut labels = vec![];
    for ((name, id), color) in series.iter().zip(theme.series) {
        let points: Vec<(f64, f64, f64)> = rows.iter().enumerate().filter_map(|(i, r)| r.get(id).map(|v| (x(i), y(v), v))).collect();
        let Some(&last) = points.last() else { continue };
        if points.len() > 1 {
            let path: Vec<String> = points.iter().map(|p| format!("{:.1},{:.1}", p.0, p.1)).collect();
            writeln!(
                svg.0,
                "<polyline points=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
                path.join(" ")
            )
            .unwrap();
        }
        writeln!(
            svg.0,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"{color}\" stroke=\"{}\" stroke-width=\"2\"><title>{name}: {:.2}</title></circle>",
            last.0, last.1, theme.surface, last.2
        )
        .unwrap();
        labels.push((last, format!("{name} {:.2}", last.2), color));
    }
    // Names at the line ends, kept apart and tied to their line when they had to move.
    labels.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
    let mut lowest = top;
    for ((px, py, _), text, color) in labels {
        let at = py.max(lowest);
        lowest = at + 18.0;
        svg.line((px + 7.0, py), (right + 14.0, at), color, "stroke-width=\"1\"");
        svg.text(right + 18.0, at + 4.0, 12, theme.ink, "start", &text);
    }
    svg.finish()
}
