//! Restart on the free bench (Critic N6): a test run from 0 ms of a set, visible length, played at the bar speed. It
//! stops by itself and leaves the whole run in the Scope (the window is set to its length), so a timed idea (a One
//! spike, a beat that starts late) can be looked at for as long as the student likes. Run afterwards keeps going.
use crate::app::BioNetApp;
use crate::model::NetworkModel;
use crate::transport::{speed_from_slider, TransportCmd};
use bionet_proto::Command;

/// Length of a test run with no timed inputs, ms.
pub const DEFAULT_MS: f64 = 2000.0;
/// Longest test run (the Scope keeps about 20 s of voltage), ms.
pub const MAX_MS: f64 = 10_000.0;
/// Time shown after the last timed input, ms.
const AFTER_LAST_MS: f64 = 500.0;
/// Simulated time sent ahead of the last frame, ms (keeps Pause quick).
const IN_FLIGHT_MS: f64 = 50.0;

#[derive(Clone, Debug, PartialEq)]
pub struct TestRun {
    /// Last step of the run.
    pub target: u64,
    /// Steps sent so far.
    sent: u64,
    /// Fractional steps owed by the pacing.
    due: f64,
    /// Wall time of the last pacing, s (the pacing follows real time, not the frame rate).
    last_s: Option<f64>,
}

/// Times of a part's timed inputs (a One spike, a beat's switch on or off), ms.
fn timed_events(m: &NetworkModel, p: &crate::model::Population) -> Vec<f64> {
    let names: &[&str] = match p.component.as_str() {
        "bionet.single_spike" => &["t_spike"],
        "bionet.regular_input" => &["t_start", "t_stop"],
        _ => &[],
    };
    names.iter().filter_map(|n| m.param(p.id, n)).filter(|t| *t < MAX_MS).collect()
}

/// How long a test run of `m` lasts: 2 s, or until half a second after its last timed input, in half seconds, at
/// most 10 s.
pub fn length_ms(m: &NetworkModel) -> f64 {
    let last = m.pops.values().flat_map(|p| timed_events(m, p)).fold(0.0, f64::max);
    (((last + AFTER_LAST_MS) / 500.0).ceil() * 500.0).clamp(DEFAULT_MS, MAX_MS)
}

/// "2 s", "2.5 s".
pub fn seconds(ms: f64) -> String {
    format!("{} s", (ms / 100.0).round() / 10.0)
}

impl TestRun {
    /// Steps to send now: paced by `speed` (biological ms per wall ms, 0 = as fast as possible), never more than
    /// `in_flight` ahead of `received`.
    fn next(&mut self, speed: f64, dt_ms: f64, now_s: f64, received: u64, in_flight: u64) -> u64 {
        let wall_ms = self.last_s.map_or(crate::lesson::plan::FRAME_MS, |t| ((now_s - t) * 1000.0).clamp(0.0, 100.0));
        self.last_s = Some(now_s);
        let paced = if speed > 0.0 && speed.is_finite() {
            self.due = (self.due + speed * wall_ms / dt_ms).min(in_flight as f64);
            let n = self.due.floor();
            self.due -= n;
            n as u64
        } else {
            in_flight
        };
        let n = paced.min((received + in_flight).saturating_sub(self.sent)).min(self.target - self.sent);
        self.sent += n;
        n
    }
}

impl BioNetApp {
    /// Restart outside lessons: build, then play a test run from 0 ms (`length_ms`).
    pub(crate) fn start_test_run(&mut self) {
        let ms = length_ms(&self.model);
        self.run_transport(TransportCmd::Build);
        if !self.status.can_command() || self.model.pops.is_empty() {
            return;
        }
        self.test_run = Some(TestRun { target: (ms / self.model.dt_ms).round() as u64, sent: 0, due: 0.0, last_s: None });
        self.transport.running = true;
        self.transport.follow = true;
        self.window_ms = ms;
        self.test_run_tick();
    }

    /// Once per frame: send the next steps of the test run, and end it at its last step.
    pub(crate) fn test_run_tick(&mut self) {
        if self.test_run.is_none() {
            return;
        }
        if self.lesson.is_some() || matches!(self.status, crate::engine::EngineStatus::Failed(_)) {
            self.end_test_run();
            return;
        }
        let dt = self.model.dt_ms;
        let speed = speed_from_slider(self.transport.speed_slider);
        let (received, now) = (self.history.latest_step.unwrap_or(0), self.now_s);
        let Some(tr) = self.test_run.as_mut() else { return };
        if tr.sent >= tr.target && received >= tr.target {
            self.end_test_run();
            return;
        }
        let n = tr.next(speed, dt, now, received, ((IN_FLIGHT_MS / dt).ceil() as u64).max(1));
        if n > 0 {
            self.outbox.push(Command::Step { steps: n.min(u32::MAX as u64) as u32 });
        }
    }

    fn end_test_run(&mut self) {
        self.test_run = None;
        self.transport.running = false;
    }

    /// A bar command during a test run: a speed change paces it, Pause stops it where it is; anything else ends it
    /// and goes on as usual. True = handled here.
    pub(crate) fn test_run_intercept(&mut self, cmd: TransportCmd) -> bool {
        if self.test_run.is_none() {
            return false;
        }
        match cmd {
            TransportCmd::SpeedChanged | TransportCmd::InspectAt(_) => true,
            TransportCmd::Pause | TransportCmd::Toggle => {
                self.end_test_run();
                true
            }
            _ => {
                self.end_test_run();
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_run_lasts_past_the_last_timed_input() {
        let (cat, _) = crate::library::load_catalog();
        let mut m = NetworkModel::new();
        m.add_pop(&cat, "bionet.lif", egui::pos2(0.0, 0.0)).unwrap();
        assert_eq!(length_ms(&m), DEFAULT_MS, "no timed input: 2 s");
        let s = m.add_pop(&cat, "bionet.single_spike", egui::pos2(0.0, 0.0)).unwrap();
        m.set_param(s, "t_spike", 2300.0);
        assert_eq!(length_ms(&m), 3000.0, "the One spike at 2.3 s and half a second after it");
        let b = m.add_pop(&cat, "bionet.regular_input", egui::pos2(0.0, 0.0)).unwrap();
        m.set_param(b, "t_start", 4000.0);
        assert_eq!(length_ms(&m), 4500.0, "a beat that starts at 4 s (it never stops: no stop time counts)");
        m.set_param(s, "t_spike", 60_000.0);
        m.set_param(b, "t_start", 0.0);
        assert_eq!(length_ms(&m), DEFAULT_MS, "inputs later than 10 s do not stretch it");
        assert_eq!((seconds(2000.0), seconds(2500.0)), ("2 s".to_string(), "2.5 s".to_string()));
    }

    #[test]
    fn pacing_follows_the_speed_and_stays_close_to_the_frames() {
        let mut t = TestRun { target: 20_000, sent: 0, due: 0.0, last_s: None };
        // real time at dt 0.1 ms: one frame's worth first, then what the wall clock says, capped by 500 in flight
        assert_eq!(t.next(1.0, 0.1, 1.0, 0, 500), 166);
        assert_eq!(t.next(1.0, 0.1, 1.005, 0, 500), 50, "5 ms of wall time later: 5 ms of simulated time");
        assert_eq!(t.next(0.0, 0.1, 1.01, 0, 500), 284, "as fast as possible: up to the in-flight limit");
        assert_eq!(t.next(0.0, 0.1, 1.02, 0, 500), 0, "nothing more until frames arrive");
        t.sent = 19_990;
        assert_eq!(t.next(0.0, 0.1, 1.03, 19_990, 500), 10, "never past the last step");
    }

    /// Critic N6: Restart on the free bench plays a test run from 0 ms that stops by itself at its length, with the
    /// whole run in the Scope; Rewind to 0 ms then shows the run's start; Run afterwards keeps going.
    #[test]
    fn restart_plays_a_test_run_that_stops_with_the_whole_run_in_view() {
        use crate::lesson::playthrough::app_with_ref;
        let (mut app, clock) = app_with_ref();
        let frame = |app: &mut BioNetApp| {
            clock.advance(16.6667);
            app.pump_engine();
            app.test_run_tick();
            app.flush();
        };
        app.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter("bionet.single_spike".into())]);
        let s = app.selection.single_pop().unwrap();
        app.model.set_param(s, "t_spike", 1800.0);
        app.transport.speed_slider = 1.0;
        app.bench_run();
        for _ in 0..30 {
            frame(&mut app);
        }
        assert!(app.history.t_ms() > 0.0);
        app.restart_run();
        assert!(app.transport.running && app.test_run.is_some());
        assert_eq!(app.window_ms, 2500.0, "the Scope holds the whole run: the One spike at 1.8 s and after it");
        for _ in 0..2000 {
            frame(&mut app);
            if app.test_run.is_none() {
                break;
            }
        }
        assert!(app.test_run.is_none() && !app.transport.running, "it stops by itself");
        assert_eq!(app.history.latest_step, Some(25_000), "exactly 2.5 s at dt 0.1 ms");
        app.run_transport(TransportCmd::InspectAt(0));
        assert_eq!(app.plot_view.t_end, app.window_ms, "Rewind to 0 ms shows the run from its start");
        app.bench_run();
        for _ in 0..10 {
            frame(&mut app);
        }
        assert!(app.transport.running && app.history.t_ms() > 2500.0, "Run keeps going after it");
    }
}
