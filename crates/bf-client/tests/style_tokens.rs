//! Colours, fonts and their sizes come from `bf-ui-kit` (`tokens`, `palette`, `theme`): a screen
//! that writes its own does not follow a change of style.

use std::path::{Path, PathBuf};

/// Files still to move, with what they may keep. Remove a file from here when it is clean.
const PENDING: [&str; 3] = ["screens/keys_editor.rs", "screens/pen.rs", "pen.rs"];

const FORBIDDEN: [&str; 6] = [
    "Color32::from_",
    "Rgba::from_",
    "FontId::new",
    "FontId::proportional",
    "FontId::monospace",
    "FontFamily::",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// `sans(13.0)`, `serif(17.0)`: a size written by hand.
fn sized_by_hand(line: &str) -> bool {
    [
        "sans(",
        "sans_medium(",
        "sans_semibold(",
        "serif(",
        "serif_medium(",
        "stamp(",
        "typed(",
        "typed_bold(",
        "hand(",
    ]
    .iter()
    .any(|f| {
        line.match_indices(f)
            .any(|(i, _)| line[i + f.len()..].starts_with(|c: char| c.is_ascii_digit()))
    })
}

#[test]
fn screens_take_colours_and_fonts_from_the_kit() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    assert!(files.len() > 50, "only {} sources read", files.len());
    let mut wrong = Vec::new();
    for file in files {
        let name = file.strip_prefix(&root).unwrap();
        if PENDING.iter().any(|p| name == Path::new(p)) {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap();
            if FORBIDDEN.iter().any(|f| code.contains(f)) || sized_by_hand(code) {
                wrong.push(format!("{}:{}: {}", name.display(), n + 1, line.trim()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "take these from bf_ui_kit::tokens, palette or theme:\n{}",
        wrong.join("\n")
    );
}
