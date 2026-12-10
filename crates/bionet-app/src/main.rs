//! BioNet app entry point: `bionet-app` launches the GUI; `bionet-app --headless [--frames N | --shot NAME|all]` runs
//! scripted checks and screenshots without a window.
// Release builds on Windows are GUI-subsystem programs: double-clicking BioNet (or its shortcut) opens no terminal window.
// `attach_parent_console` gives `--help`, `--headless` and the like their output back when started from a terminal.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(all(windows, not(debug_assertions)))]
fn attach_parent_console() {
    extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }
    // ATTACH_PARENT_PROCESS = u32::MAX; fails harmlessly when there is no parent console (started from Explorer)
    unsafe {
        AttachConsole(u32::MAX);
    }
}
#[cfg(not(all(windows, not(debug_assertions))))]
fn attach_parent_console() {}

fn usage() {
    println!("usage: bionet-app [--engine julia|ref|mock] [--headless [--frames N] [--shot NAME|all [--out FILE] [--out-dir DIR]]] [--help]");
    println!("  --engine E     julia (default; falls back to ref when Julia is missing), ref (built-in engine), mock");
    println!("  --headless     run a scripted session without a window and print one JSON line");
    println!("  --frames N     number of frames for --headless (default 600)");
    println!("  --live SECS    with --headless: load the demo on the selected engine, run SECS seconds of wall time, report");
    println!("  --shot NAME    with --headless: write a screenshot scene (or `all`) as PNG");
    println!("  --theme T      with --shot: dark (default), light or both (writes dark/ and light/ subfolders)");
    println!("  --contact-sheet  with --shot all: also write contact-<theme>.png");
    println!("  --out FILE     output file for a single --shot");
    println!("  --out-dir DIR  output folder for --shot (default .)");
    println!("  --bench SLUG   with --headless: frame-time benchmark on an example (N = --frames per phase)");
    println!("  --profile ID   start with this game profile (classroom shortcuts)");
}

fn main() {
    attach_parent_console();
    let mut headless = false;
    let mut frames: usize = 600;
    let mut engine = String::from("default");
    let mut live: Option<f64> = None;
    let mut shot: Option<String> = None;
    let mut out: Option<String> = None;
    let mut out_dir = String::from(".");
    let mut theme = String::from("dark");
    let mut contact = false;
    let mut profile: Option<String> = None;
    let mut bench: Option<String> = None;
    // macOS may start an app bundle with a process serial number argument (`-psn_0_12345`); it is not ours.
    let mut args = std::env::args().skip(1).filter(|a| !a.starts_with("-psn_"));
    let need = |v: Option<String>, what: &str| match v {
        Some(v) => v,
        None => {
            eprintln!("{what} needs a value");
            std::process::exit(2);
        }
    };
    while let Some(a) = args.next() {
        match a.as_str() {
            "--headless" => headless = true,
            "--live" => match args.next().and_then(|v| v.parse::<f64>().ok()) {
                Some(v) => live = Some(v),
                None => {
                    eprintln!("--live needs seconds");
                    std::process::exit(2);
                }
            },
            "--frames" => match args.next().and_then(|v| v.parse().ok()) {
                Some(n) => frames = n,
                None => {
                    eprintln!("--frames needs a number");
                    std::process::exit(2);
                }
            },
            "--engine" => engine = need(args.next(), "--engine"),
            "--shot" => shot = Some(need(args.next(), "--shot")),
            "--out" => out = Some(need(args.next(), "--out")),
            "--theme" => theme = need(args.next(), "--theme"),
            "--contact-sheet" => contact = true,
            "--profile" => profile = Some(need(args.next(), "--profile")),
            "--out-dir" => out_dir = need(args.next(), "--out-dir"),
            "--bench" => bench = Some(need(args.next(), "--bench")),
            "--help" | "-h" => {
                usage();
                return;
            }
            other => {
                eprintln!("unknown argument: {other}");
                usage();
                std::process::exit(2);
            }
        }
    }
    if headless {
        #[cfg(feature = "mock")]
        {
            if let Some(slug) = bench {
                std::process::exit(bionet_app::headless::run_bench(&slug, frames.min(2000)));
            }
            if let Some(name) = shot {
                let code = match (name.as_str(), out) {
                    ("all", _) => bionet_app::shot::run_shots_themed(&["all".to_string()], std::path::Path::new(&out_dir), &theme, contact),
                    (n, Some(f)) => match bionet_app::shot::shot_one(n, std::path::Path::new(&f)) {
                        Ok(()) => {
                            println!("ok {n}");
                            0
                        }
                        Err(e) => {
                            println!("FAILED {n}: {e}");
                            1
                        }
                    },
                    (n, None) => bionet_app::shot::run_shots_themed(&[n.to_string()], std::path::Path::new(&out_dir), &theme, contact),
                };
                std::process::exit(code);
            }
            #[cfg(feature = "gui")]
            if let Some(secs) = live {
                std::process::exit(bionet_app::headless::run_live(make_engine(&engine), secs));
            }
            let _ = (&engine, &out_dir, live, &theme, contact);
            std::process::exit(bionet_app::headless::run_cli(frames));
        }
        #[cfg(not(feature = "mock"))]
        {
            let _ = (frames, shot, out, out_dir, engine, theme, contact, bench);
            eprintln!("headless mode needs feature `mock`");
            std::process::exit(1);
        }
    }
    run_gui(&engine, profile.as_deref());
}

#[cfg(all(feature = "gui", feature = "mock"))]
fn make_engine(which: &str) -> Box<dyn bionet_app::EngineClient> {
    use bionet_app::hostclient::FallbackClient;
    use bionet_app::mock::SystemClock;
    // the practice engine steps on its own thread in the GUI (headless scenes keep the synchronous RefClient)
    let make_ref = || -> Box<dyn bionet_app::EngineClient> { Box::new(bionet_app::refclient::ThreadedRefClient::spawn()) };
    match which {
        "mock" => Box::new(bionet_app::mock::MockEngine::new(Box::new(SystemClock::new()))),
        "ref" => make_ref(),
        _ => {
            #[cfg(feature = "julia")]
            {
                let primary: Option<Box<dyn bionet_app::EngineClient>> =
                    bionet_app::hostclient::locate_engine_root().map(|r| Box::new(bionet_app::hostclient::HostAdapter::spawn_julia(&r)) as Box<dyn bionet_app::EngineClient>);
                Box::new(FallbackClient::new(primary, Box::new(make_ref)))
            }
            #[cfg(not(feature = "julia"))]
            {
                make_ref()
            }
        }
    }
}

#[cfg(all(feature = "gui", feature = "mock"))]
fn run_gui(engine: &str, profile: Option<&str>) {
    use bionet_app::storage::Paths;
    use bionet_app::titlebar::{startup_mode, TitlebarMode};
    bionet_app::crash::install(Paths::from_env().crash_log());
    // decorations are fixed when the window is created: decide the title bar now (setting, or BIONET_SYSTEM_TITLEBAR)
    let (titlebar, titlebar_forced) = startup_mode(&Paths::from_env());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BioNet")
            .with_icon(egui::IconData { rgba: include_bytes!("../assets/icon/window-128.rgba").to_vec(), width: 128, height: 128 })
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([900.0, 600.0])
            .with_decorations(titlebar == TitlebarMode::System),
        renderer: eframe::Renderer::Wgpu,
        // One queued frame instead of the default two: about one refresh less input-to-screen delay when panning or
        // dragging (the GPU work per frame is small, so throughput does not suffer).
        wgpu_options: eframe::WgpuConfiguration { surface: eframe::SurfaceConfig::LOW_LATENCY, ..Default::default() },
        ..Default::default()
    };
    let engine = engine.to_string();
    let profile = profile.map(|s| s.to_string());
    let result = eframe::run_native(
        "BioNet",
        options,
        Box::new(move |_cc| {
            let mut app = bionet_app::BioNetApp::startup(make_engine(&engine), Paths::from_env());
            app.titlebar = titlebar;
            app.titlebar_forced = titlebar_forced;
            if let Some(p) = profile.as_deref() {
                app.game_select_profile(p);
            }
            Ok(Box::new(bionet_app::eframe_app::EframeApp { inner: app }))
        }),
    );
    if let Err(e) = result {
        bionet_app::crash::show_error_box(&format!("BioNet could not open its window.\n\nPlease update your graphics driver and try again.\n\nDetails: {e}"));
        std::process::exit(1);
    }
}

#[cfg(not(all(feature = "gui", feature = "mock")))]
fn run_gui(_engine: &str, _profile: Option<&str>) {
    eprintln!("built without GUI or engine backend (enable features `gui` and `mock`)");
    std::process::exit(1);
}
