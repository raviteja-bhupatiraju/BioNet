//! `.run.json` metadata sidecar written next to every exported file (WP-B): which app, engine, seed, time step and
//! document produced the data, and whether the in-memory history had already dropped old data.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const RUN_META_FORMAT: &str = "bionet-run-meta/1";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunMeta {
    /// "bionet-run-meta/1"
    pub format: String,
    /// File name of the export this sidecar describes.
    pub file: String,
    /// `spikes_csv`, `traces_csv`, `run_result`, `run_input`, `sweep_spec` or `sweep_csv`.
    pub kind: String,
    pub app_version: String,
    /// Engine name from `Ready` ("unknown" before the engine said hello).
    pub engine: String,
    pub engine_version: String,
    /// Backend setting: "auto", "cpu" or "gpu".
    pub backend: String,
    pub title: String,
    pub seed: u64,
    pub dt_ms: f64,
    /// Last recorded step (0 = nothing recorded).
    pub steps: u64,
    /// `steps * dt_ms`.
    pub t_ms: f64,
    /// `"sha256:<hex>"` of the saved document JSON (the same text Save writes).
    pub document_hash: String,
    /// `RunInput::input_hash` of the exported network (run input, sweep base and run result).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_hash: Option<String>,
    /// Sizes from the engine's last `Built` event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neurons: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synapses: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub timestamp: String,
    /// True when the history caps (2M spikes, 200k samples per trace) dropped the oldest data before the export.
    pub truncated: bool,
    pub spikes_dropped: u64,
    pub samples_dropped: u64,
    /// The bionet-cli command line for run inputs and sweep specs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cli_command: Option<String>,
}

impl RunMeta {
    pub fn to_json_bytes(&self) -> Vec<u8> {
        let mut v = serde_json::to_vec_pretty(self).unwrap_or_default();
        v.push(b'\n');
        v
    }
}

/// `x.spikes.csv` -> `x.spikes.run.json`.
pub fn sidecar_path(p: &Path) -> PathBuf {
    p.with_extension("run.json")
}

/// Unix seconds -> `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc_timestamp(secs: i64) -> String {
    let (y, m, d) = crate::filemenu::civil_from_days(secs.div_euclid(86_400));
    let r = secs.rem_euclid(86_400);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", r / 3600, (r % 3600) / 60, r % 60)
}

pub fn now_timestamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    utc_timestamp(secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_and_sidecar() {
        assert_eq!(utc_timestamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_timestamp(19_723 * 86_400 + 3_723), "2024-01-01T01:02:03Z");
        assert_eq!(sidecar_path(Path::new("/a/b.spikes.csv")), PathBuf::from("/a/b.spikes.run.json"));
    }
}
