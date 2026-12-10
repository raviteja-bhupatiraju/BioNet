#[cfg(target_os = "linux")]
mod linux {
    use crate::support::*;
    use bionet_host::{ConnState, EngineClient, HostError, HostEvent, ProcessClient};
    use std::time::Duration;

    #[test]
    fn memory_limit() {
        let dir = TestDir::new("ml");
        let mut cfg = fake_config("alloc-once", &["--alloc-mb", "512"], &dir);
        cfg.limits.max_rss_mb = Some(200);
        let mut c = ProcessClient::spawn(cfg);
        let ev = wait_for(&mut c, EVENT_WAIT, |e| matches!(e, HostEvent::Failed(HostError::MemoryLimit { .. })));
        match ev {
            Some(HostEvent::Failed(HostError::MemoryLimit { limit_mb, rss_mb })) => {
                assert_eq!(limit_mb, 200);
                assert!(rss_mb > 200, "{rss_mb}");
            }
            other => panic!("{other:?}"),
        }
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(launches(&dir), 1);
        assert_eq!(c.state(), ConnState::Failed);
    }
}
