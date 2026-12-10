//! Renders the README hero image: a large example network, running, in the Lab workspace.
//! Usage: cargo run -p bionet-app --example readme_screenshot -- <example-slug> <out.png>
use bionet_app::{headless::Headless, shot, theme::ThemeChoice, workspace::Workspace};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let slug = args.next().unwrap_or_else(|| "synfire_chain".into());
    let out = args.next().unwrap_or_else(|| "readme.png".into());
    let mut h = Headless::with_ref().themed(ThemeChoice::Dark);
    h.frames(5);
    let i = h.app.examples.iter().position(|e| e.slug == slug).ok_or("unknown example")?;
    h.app.set_workspace(Workspace::Lab);
    h.app.open_example(i);
    h.frames(10);
    let run = shot::visible_texts(&h.last_shapes, h.screen)
        .into_iter()
        .find(|(t, _)| t == "Run")
        .map(|(_, r)| r.center())
        .ok_or("no Run button")?;
    h.click(egui::pos2(1555.0, 131.0)); // close the "What to watch" card
    h.frames(5);
    h.click(run);
    h.frames(240);
    h.settle(10, 60);
    std::fs::write(out, shot::encode_png(&shot::render(&h)))?;
    Ok(())
}
