//! OS-level supervision helpers: resident memory of the engine process tree, process tree discovery,
//! and tree kill.
//!
//! What is and is not enforced (the engine is trusted code; these limits give robustness against bugs
//! such as hangs, leaks and crashes, not security against a malicious engine):
//!
//! | Protection | Linux | Windows | How |
//! |---|---|---|---|
//! | Wall-clock deadlines per command, startup, handshake, heartbeat while running | yes | yes | supervisor watchdog |
//! | Kill on hang/crash/limit | yes | yes | Child::kill + tree kill |
//! | Kill grandchildren (e.g. juliaup launcher -> real julia) | best effort: descendants found via /proc ppid scan, `kill -KILL`; PID reuse race possible; descendants that re-parent away (double fork) are missed | best effort: `taskkill /T /F` | no Job Objects / cgroups without extra deps |
//! | Orphan prevention if the host itself dies (kill -9, crash) | only with engine cooperation: engine must exit on stdin EOF and on TCP EOF | same | stdin pipe held open as lifeline |
//! | Memory cap | host-side polling of process-tree VmRSS every 500 ms -> kill + Failed; can overshoot between polls | NOT enforced (needs Job Objects or psapi) | /proc |
//! | Hard rlimits (RLIMIT_AS/DATA/CPU/NOFILE) | NOT enforced (needs libc/prlimit); RLIMIT_AS also breaks Julia's large virtual reservations | NOT enforced | |
//! | CPU time cap | NOT enforced (deadlines bound wall time instead) | NOT enforced | |
//! | Network isolation (engine opening other sockets) | NOT enforced; host only ever connects to 127.0.0.1 | NOT enforced | |
//! | Filesystem sandbox / seccomp / AppContainer | NOT enforced | NOT enforced | |
//! | Bounded memory from protocol | yes: max_line_bytes (64 MiB) per line, log lines capped at 1 MiB | yes | read_line_capped |
//! | Console window suppression | n/a | yes: CREATE_NO_WINDOW | std CommandExt |

/// Parse "VmRSS:   1234 kB" from /proc/<pid>/status text -> bytes.
pub fn parse_vmrss(status: &str) -> Option<u64> {
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb * 1024);
        }
    }
    None
}

/// Parse ppid from /proc/<pid>/stat text: field after the state char that follows the LAST ')'.
pub fn parse_stat_ppid(stat: &str) -> Option<u32> {
    let after = &stat[stat.rfind(')')? + 1..];
    after.split_whitespace().nth(1)?.parse().ok()
}

/// Linux: pid plus all descendants (scan /proc/[0-9]*/stat, build ppid map, BFS). Other OS: vec![pid].
pub fn process_tree(pid: u32) -> Vec<u32> {
    #[cfg(target_os = "linux")]
    {
        let mut children: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
        if let Ok(rd) = std::fs::read_dir("/proc") {
            for entry in rd.flatten() {
                let name = entry.file_name();
                let Some(p) = name.to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
                let Ok(stat) = std::fs::read_to_string(format!("/proc/{p}/stat")) else { continue };
                if let Some(pp) = parse_stat_ppid(&stat) {
                    children.entry(pp).or_default().push(p);
                }
            }
        }
        let mut out = vec![pid];
        let mut i = 0;
        while i < out.len() {
            if let Some(ch) = children.get(&out[i]) {
                for c in ch {
                    if !out.contains(c) {
                        out.push(*c);
                    }
                }
            }
            i += 1;
        }
        out
    }
    #[cfg(not(target_os = "linux"))]
    {
        vec![pid]
    }
}

/// Linux: sum VmRSS over process_tree(pid); None if /proc/<pid>/status unreadable. Other OS: None.
pub fn tree_rss_bytes(pid: u32) -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let root = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        let mut total = parse_vmrss(&root).unwrap_or(0);
        for p in process_tree(pid).into_iter().filter(|&p| p != pid) {
            if let Ok(s) = std::fs::read_to_string(format!("/proc/{p}/status")) {
                total += parse_vmrss(&s).unwrap_or(0);
            }
        }
        Some(total)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        None
    }
}

/// Kill the child and its descendants, then reap the child. Returns the exit code.
pub fn kill_tree(child: &mut std::process::Child) -> Option<i32> {
    #[cfg(target_os = "linux")]
    {
        let pid = child.id();
        let descendants: Vec<u32> = process_tree(pid).into_iter().filter(|&p| p != pid).collect();
        let _ = child.kill();
        if !descendants.is_empty() {
            let _ = std::process::Command::new("kill")
                .arg("-KILL")
                .args(descendants.iter().map(|p| p.to_string()))
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &child.id().to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        let _ = child.kill();
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        let _ = child.kill();
    }
    child.wait().ok().and_then(|s| s.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_vmrss_cases() {
        assert_eq!(parse_vmrss("Name:\tx\nVmRSS:\t  2048 kB\n"), Some(2_097_152));
        assert_eq!(parse_vmrss("Name:\tx\n"), None);
    }

    #[test]
    fn parse_stat_ppid_cases() {
        assert_eq!(parse_stat_ppid("1234 (my (weird) proc) S 77 1 1"), Some(77));
        assert_eq!(parse_stat_ppid("garbage"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn self_rss_positive() {
        let x = tree_rss_bytes(std::process::id()).unwrap();
        assert!(x > 1024 * 1024, "{x}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn process_tree_contains_child() {
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let pid = child.id();
        assert!(process_tree(std::process::id()).contains(&pid));
        kill_tree(&mut child);
        assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists());
    }
}
