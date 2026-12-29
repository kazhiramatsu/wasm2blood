//! `history.tsv`: one row per commit, one column per KPI. The progress chart is drawn from this file alone.

use crate::{Result, kpi::KPIS, measure::Results};
use std::{fs, path::Path};

pub struct Row {
    pub commit: String,
    pub date: String,
    values: Vec<(String, f64)>,
}

impl Row {
    pub fn new(commit: String, date: String, results: &Results) -> Self {
        Row { commit, date, values: KPIS.iter().filter_map(|k| Some((k.id.to_string(), k.value(results)?))).collect() }
    }

    pub fn get(&self, id: &str) -> Option<f64> {
        self.values.iter().find(|v| v.0 == id).map(|v| v.1)
    }
}

/// Columns are found by name, so KPIs can come and go between commits.
pub fn read(path: &Path) -> Result<Vec<Row>> {
    let Ok(text) = fs::read_to_string(path) else { return Ok(vec![]) };
    let mut lines = text.lines();
    let names: Vec<&str> = lines.next().unwrap_or("").split('\t').skip(2).collect();
    let row = |line: &str| {
        let mut cells = line.split('\t').map(String::from);
        let (commit, date) = (cells.next().unwrap_or_default(), cells.next().unwrap_or_default());
        Row { commit, date, values: names.iter().zip(cells).filter_map(|(n, c)| Some((n.to_string(), c.parse().ok()?))).collect() }
    };
    Ok(lines.map(row).collect())
}

pub fn write(path: &Path, rows: &[Row]) -> Result<()> {
    let mut names: Vec<&str> = KPIS.iter().map(|k| k.id).collect();
    for (name, _) in rows.iter().flat_map(|r| &r.values) {
        if !names.contains(&name.as_str()) {
            names.push(name);
        }
    }
    let mut out = format!("commit\tdate\t{}\n", names.join("\t"));
    for row in rows {
        let cells: Vec<String> = names.iter().map(|n| row.get(n).map_or(String::new(), |v| format!("{v:.4}"))).collect();
        out += &format!("{}\t{}\t{}\n", row.commit, row.date, cells.join("\t"));
    }
    Ok(fs::write(path, out)?)
}
