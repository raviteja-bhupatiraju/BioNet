use bionet_app::{headless::Headless, polish_shots, shot, theme::ThemeChoice};
use std::path::PathBuf;

fn click_text(h: &mut Headless, label: &str) -> Result<(), String> {
    let point = shot::visible_texts(&h.last_shapes, h.screen)
        .into_iter()
        .find(|(text, _)| text == label)
        .map(|(_, rect)| rect.center())
        .ok_or_else(|| format!("Missing screenshot control: {label}"))?;
    h.click(point);
    h.frames(6);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args_os().nth(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("docs/guide/img"));
    std::fs::create_dir_all(&out)?;
    for (file, scene) in [
        ("lab-empty-canvas.png", "empty"),
        ("inspector.png", "inspector"),
        ("link-inspector.png", "link"),
        ("flip.png", "flip"),
        ("tidy.png", "tidy"),
        ("high-contrast.png", "high_contrast"),
        ("save-prompt.png", "save_prompt"),
        ("analyze-workspace.png", "ws_research"),
        ("keyboard-help.png", "pb_keyboard_help"),
        ("toolbox-synapse.png", "toolbox-synapse"),
        ("network-actions-connect.png", "network-actions-connect"),
        ("raster-and-voltage.png", "plots"),
        ("zoomed-in-neurons.png", "canvas_close"),
        ("docs-component.png", "docs"),
        ("docs-concept.png", "concept"),
        ("settings.png", "settings"),
        ("problems-panel.png", "problems"),
        ("examples-gallery.png", "gallery"),
    ] {
        let result = match scene {
            "link" | "flip" => shot::build_scene_themed("inspector", ThemeChoice::Dark).map(|mut h| {
                use bionet_app::ids::{PopId, ProjId, SelItem};
                h.app.selection.select_only(if scene == "link" { SelItem::Proj(ProjId(1)) } else { SelItem::Pop(PopId(3)) });
                if scene == "flip" {
                    h.app.flip_selection();
                }
                h.frames(6);
                h
            }),
            "pb_keyboard_help" => polish_shots::build(scene, ThemeChoice::Dark),
            "toolbox-synapse" => shot::build_scene_themed("inspector", ThemeChoice::Dark).and_then(|mut h| {
                click_text(&mut h, "Standard synapse")?;
                Ok(h)
            }),
            "network-actions-connect" => shot::build_scene_themed("network_actions", ThemeChoice::Dark).and_then(|mut h| {
                click_text(&mut h, "Connect")?;
                Ok(h)
            }),
            _ => shot::build_scene_themed(scene, ThemeChoice::Dark),
        };
        let h = result.map_err(std::io::Error::other)?;
        std::fs::write(out.join(file), shot::encode_png(&shot::render(&h)))?;
        println!("{}", out.join(file).display());
    }
    std::fs::create_dir_all(out.join("light"))?;
    for (file, scene) in [("settings.png", "settings"), ("raster-and-voltage.png", "plots")] {
        let h = shot::build_scene_themed(scene, ThemeChoice::Light).map_err(std::io::Error::other)?;
        std::fs::write(out.join("light").join(file), shot::encode_png(&shot::render(&h)))?;
    }
    Ok(())
}
