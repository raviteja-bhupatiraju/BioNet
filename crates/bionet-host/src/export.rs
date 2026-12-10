//! CSV export of recorded spikes and probes (the JSON export is the `RunResult` file itself).
//!
//! Floats are written with `Display`, the shortest text that parses back to the same value, so export followed by
//! import is bit-exact. `t_ms = step * dt_ms`.
//! - Spikes: header `pop,neuron,step,t_ms`, one row per spike, populations in result order, (step, neuron) ascending.
//! - Probes (wide): header `step,t_ms,<pop>.<state>[<neuron>],...`, one row per step (ascending union of all traces'
//!   steps); a cell is empty when that trace has no value at that step. Population ids must not contain commas;
//!   the state is the text between the last '.' before '[' and the '['.
use crate::record::{PopSpikes, ProbeTrace, RunResult};
use crate::summary::probe_column_key;
use std::collections::BTreeMap;

pub fn spikes_to_csv(r: &RunResult) -> String {
    let mut out = String::from("pop,neuron,step,t_ms\n");
    for p in &r.spikes {
        for (&k, &n) in p.steps.iter().zip(&p.neurons) {
            out.push_str(&format!("{},{},{},{}\n", p.pop, n, k, k as f64 * r.dt_ms));
        }
    }
    out
}

/// Inverse of `spikes_to_csv`. `pops` gives order and sizes (e.g. from the network); each appears in the output,
/// with empty vectors if it has no rows. Rows of unknown populations are an error.
pub fn spikes_from_csv(text: &str, pops: &[(String, u32)]) -> Result<Vec<PopSpikes>, String> {
    let mut out: Vec<PopSpikes> = pops
        .iter()
        .map(|(p, s)| PopSpikes { pop: p.clone(), size: *s, steps: Vec::new(), neurons: Vec::new() })
        .collect();
    let mut lines = text.lines();
    match lines.next() {
        Some(h) if h.trim() == "pop,neuron,step,t_ms" => {}
        other => return Err(format!("bad spikes CSV header {other:?}")),
    }
    for (i, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != 4 {
            return Err(format!("line {}: expected 4 fields", i + 2));
        }
        let j = out.iter().position(|p| p.pop == f[0]).ok_or_else(|| format!("line {}: unknown population {}", i + 2, f[0]))?;
        let n: u32 = f[1].parse().map_err(|_| format!("line {}: bad neuron {:?}", i + 2, f[1]))?;
        let k: u64 = f[2].parse().map_err(|_| format!("line {}: bad step {:?}", i + 2, f[2]))?;
        out[j].steps.push(k);
        out[j].neurons.push(n);
    }
    Ok(out)
}

pub fn probes_to_csv(r: &RunResult) -> String {
    let mut header = String::from("step,t_ms");
    let mut cols = 0usize;
    for t in &r.probes {
        for &n in &t.neurons {
            header.push(',');
            header.push_str(&probe_column_key(&t.pop, &t.state, n));
            cols += 1;
        }
    }
    // step -> row cells
    let mut rows: BTreeMap<u64, Vec<Option<f32>>> = BTreeMap::new();
    let mut base = 0usize;
    for t in &r.probes {
        for (k, vals) in t.steps.iter().zip(&t.values) {
            let row = rows.entry(*k).or_insert_with(|| vec![None; cols]);
            for (c, v) in vals.iter().take(t.neurons.len()).enumerate() {
                row[base + c] = Some(*v);
            }
        }
        base += t.neurons.len();
    }
    let mut out = header;
    out.push('\n');
    for (k, row) in rows {
        out.push_str(&format!("{},{}", k, k as f64 * r.dt_ms));
        for cell in row {
            out.push(',');
            if let Some(v) = cell {
                out.push_str(&v.to_string());
            }
        }
        out.push('\n');
    }
    out
}

fn parse_column(col: &str) -> Result<(String, String, u32), String> {
    let (head, rest) = col.split_once('[').ok_or_else(|| format!("bad probe column {col:?}"))?;
    let idx = rest.strip_suffix(']').ok_or_else(|| format!("bad probe column {col:?}"))?;
    let (pop, state) = head.rsplit_once('.').ok_or_else(|| format!("bad probe column {col:?}"))?;
    let n: u32 = idx.parse().map_err(|_| format!("bad neuron index in {col:?}"))?;
    Ok((pop.to_string(), state.to_string(), n))
}

/// Inverse of `probes_to_csv`: consecutive columns with the same `pop.state` form one trace. A trace gets a row
/// for each step where at least one of its cells is non-empty; all of its cells must then be present.
pub fn probes_from_csv(text: &str) -> Result<Vec<ProbeTrace>, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("empty probes CSV")?;
    let cols: Vec<&str> = header.split(',').collect();
    if cols.len() < 2 || cols[0] != "step" || cols[1] != "t_ms" {
        return Err(format!("bad probes CSV header {header:?}"));
    }
    let mut traces: Vec<ProbeTrace> = Vec::new();
    let mut col_trace: Vec<usize> = Vec::new();
    for c in &cols[2..] {
        let (pop, state, n) = parse_column(c)?;
        match traces.last_mut() {
            Some(t) if t.pop == pop && t.state == state => t.neurons.push(n),
            _ => traces.push(ProbeTrace { pop, state, neurons: vec![n], steps: Vec::new(), values: Vec::new() }),
        }
        col_trace.push(traces.len() - 1);
    }
    for (i, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != cols.len() {
            return Err(format!("line {}: expected {} fields", i + 2, cols.len()));
        }
        let k: u64 = f[0].parse().map_err(|_| format!("line {}: bad step {:?}", i + 2, f[0]))?;
        let mut rows: Vec<Vec<Option<f32>>> = traces.iter().map(|_| Vec::new()).collect();
        for (c, cell) in f[2..].iter().enumerate() {
            let v = if cell.is_empty() {
                None
            } else {
                Some(cell.parse::<f32>().map_err(|_| format!("line {}: bad value {cell:?}", i + 2))?)
            };
            rows[col_trace[c]].push(v);
        }
        for (t, row) in traces.iter_mut().zip(rows) {
            if row.iter().all(|v| v.is_none()) {
                continue;
            }
            let vals: Option<Vec<f32>> = row.into_iter().collect();
            let vals = vals.ok_or_else(|| format!("line {}: partial row for {}.{}", i + 2, t.pop, t.state))?;
            t.steps.push(k);
            t.values.push(vals);
        }
    }
    Ok(traces)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::{MockConfig, MockEngine};
    use crate::record::ProbeSpec;
    use crate::runner::{run_headless, RunOptions};
    use crate::testing::sample_run_input;

    fn run_with_probes() -> RunResult {
        let mut input = sample_run_input(5);
        input.network.dt_ms = 0.1;
        input.probes = vec![
            ProbeSpec { pop: "exc".into(), state: "v".into(), neurons: vec![0, 3, 7] },
            ProbeSpec { pop: "inh".into(), state: "u".into(), neurons: vec![1] },
        ];
        let mut m = MockEngine::new(MockConfig { rate_hz: 200.0, ..MockConfig::default() });
        let opts = RunOptions { steps: 250, chunk: 64, ..RunOptions::default() };
        run_headless(&mut m, &input, &opts, &mut |_| {}).unwrap()
    }

    #[test]
    fn spikes_roundtrip() {
        let r = run_with_probes();
        assert!(r.total_spikes > 10);
        let csv = spikes_to_csv(&r);
        let pops: Vec<(String, u32)> = r.spikes.iter().map(|p| (p.pop.clone(), p.size)).collect();
        assert_eq!(spikes_from_csv(&csv, &pops).unwrap(), r.spikes);
        let first = csv.lines().nth(1).unwrap();
        let f: Vec<&str> = first.split(',').collect();
        let k: u64 = f[2].parse().unwrap();
        assert_eq!(f[3].parse::<f64>().unwrap(), k as f64 * 0.1);
        assert!(spikes_from_csv("pop,neuron,step,t_ms\nzz,1,1,0.1\n", &pops).unwrap_err().contains("zz"));
        assert!(spikes_from_csv("x\n", &pops).is_err());
    }

    #[test]
    fn probes_roundtrip() {
        let r = run_with_probes();
        assert_eq!(r.probes.len(), 2);
        assert_eq!(r.probes[0].steps.len(), 250);
        let csv = probes_to_csv(&r);
        assert!(csv.starts_with("step,t_ms,exc.v[0],exc.v[3],exc.v[7],inh.u[1]\n"));
        assert_eq!(probes_from_csv(&csv).unwrap(), r.probes);
    }

    #[test]
    fn probes_sparse_cells_and_dotted_pop() {
        let mut r = run_with_probes();
        r.probes = vec![
            ProbeTrace { pop: "a.b".into(), state: "v".into(), neurons: vec![2], steps: vec![1, 3], values: vec![vec![0.1], vec![-1e-7]] },
            ProbeTrace { pop: "c".into(), state: "w".into(), neurons: vec![0, 1], steps: vec![2, 3], values: vec![vec![1.5, 2.5], vec![f32::MAX, f32::MIN_POSITIVE]] },
        ];
        let csv = probes_to_csv(&r);
        assert_eq!(csv.lines().nth(1).unwrap(), "1,0.1,0.1,,");
        assert_eq!(probes_from_csv(&csv).unwrap(), r.probes);
        assert!(probes_from_csv("step,t_ms,x.v[0],x.v[1]\n1,1,2,\n").unwrap_err().contains("partial"));
    }
}
