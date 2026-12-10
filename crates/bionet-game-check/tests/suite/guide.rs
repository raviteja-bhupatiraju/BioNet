//! docs/plans/game.md §19: every image the user guides reference exists (`guide_images_exist`).
use crate::common::root;

/// Targets of `![alt](target)` and `<img src="target">` in a Markdown text.
fn image_targets(md: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = md;
    while let Some(i) = rest.find("![") {
        rest = &rest[i + 2..];
        if let Some(j) = rest.find("](") {
            let after = &rest[j + 2..];
            if let Some(k) = after.find(')') {
                out.push(after[..k].split_whitespace().next().unwrap_or("").to_string());
            }
        }
    }
    let mut rest = md;
    while let Some(i) = rest.find("<img") {
        rest = &rest[i..];
        if let Some(j) = rest.find("src=\"") {
            let after = &rest[j + 5..];
            if let Some(k) = after.find('"') {
                out.push(after[..k].to_string());
            }
        }
        rest = &rest[4..];
    }
    out
}

#[test]
fn image_targets_parse() {
    assert_eq!(image_targets("a ![x](img/a.png) b ![y](img/light/b.png \"t\") <img src=\"img/c.png\">"), vec!["img/a.png", "img/light/b.png", "img/c.png"]);
}

#[test]
fn guide_images_exist() {
    let dir = root().join("docs").join("guide");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        eprintln!("no docs/guide in this copy");
        return;
    };
    let mut missing = Vec::new();
    let mut n = 0;
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "md") {
            continue;
        }
        let md = std::fs::read_to_string(&p).unwrap();
        for t in image_targets(&md) {
            if t.starts_with("http://") || t.starts_with("https://") {
                continue;
            }
            n += 1;
            if !dir.join(&t).is_file() {
                missing.push(format!("{}: {t}", p.file_name().unwrap().to_string_lossy()));
            }
        }
    }
    assert!(missing.is_empty(), "missing guide images: {missing:#?}");
    assert!(n > 0, "no images found in docs/guide/*.md");
}
