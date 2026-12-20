//! slotPlus 3.4: `languages/English.xml`, the template a translator starts from, holds every
//! string slot can show in another language, and nothing else. Run with
//! `SLOT_WRITE_LANGUAGE_TEMPLATE=1` to write it again after slot's words change.

use std::path::{Path, PathBuf};

use slot_ui::{QuickRow, QuickValue, Toast};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every `t("…")`, `tf("…", …)` and `to_translate("…")` in the code, with the file it's in.
fn written_in_code() -> Vec<(String, Vec<String>)> {
    let mut files = Vec::new();
    for krate in ["slot-ui", "slot"] {
        collect(&repo().join("crates").join(krate).join("src"), &mut files);
    }
    files.sort();
    files
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            let found = calls(&text);
            let file = path
                .strip_prefix(repo())
                .unwrap_or(&path)
                .display()
                .to_string();
            (!found.is_empty()).then_some((place(&file), found))
        })
        .collect()
}

/// Where the strings in a file show, for the translator.
fn place(file: &str) -> String {
    let said = match file.rsplit('/').next().unwrap_or(file) {
        "quick_menu.rs" => "Settings: what the buttons do, along the foot of the screen",
        "frontend.rs" => "Settings: notes at the top of some pages",
        "toast.rs" => "Toasts with a name in them ({name} stays as it is)",
        _ => "",
    };
    match said.is_empty() {
        true => file.to_string(),
        false => format!("{said} ({file})"),
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") && !path.ends_with("lang.rs") {
            out.push(path);
        }
    }
}

/// The string literals that open each `t(`, `tf(` and `to_translate(` call in `text` (a line
/// break may come before the literal).
fn calls(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for name in ["t(", "tf(", "to_translate("] {
        let mut from = 0;
        while let Some(at) = text[from..].find(name) {
            let at = from + at;
            from = at + name.len();
            let before = text[..at].chars().next_back();
            if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') {
                continue;
            }
            let rest = text[from..].trim_start();
            let Some(rest) = rest.strip_prefix('"') else {
                continue;
            };
            let mut s = String::new();
            let mut chars = rest.chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => match chars.next() {
                        Some('n') => s.push('\n'),
                        Some(other) => s.push(other),
                        None => break,
                    },
                    c => s.push(c),
                }
            }
            found.push(s);
        }
    }
    found
}

fn groups() -> Vec<(String, Vec<String>)> {
    let mut groups = vec![
        (
            "Settings: the rows' names".to_string(),
            QuickRow::ALL
                .iter()
                .map(|r| r.english().to_string())
                .collect(),
        ),
        (
            "Settings: the rows' values".to_string(),
            QuickValue::ALL
                .iter()
                .map(|v| v.english().to_string())
                .collect(),
        ),
        (
            "Settings: the line of help under the chosen row (one line, about 70 characters)"
                .to_string(),
            QuickRow::ALL
                .iter()
                .flat_map(|r| [r.help_for_english(false), r.help_for_english(true)])
                .map(str::to_string)
                .collect(),
        ),
        (
            "Toasts: the note in the corner (short: about 30 characters)".to_string(),
            Toast::all()
                .into_iter()
                .flat_map(|t| [Some(t.fixed_text()), t.detail_english()])
                .flatten()
                .map(str::to_string)
                .collect(),
        ),
    ];
    groups.extend(written_in_code());
    groups
}

#[test]
fn the_english_template_holds_every_string() {
    let groups = groups();
    let borrowed: Vec<(&str, Vec<String>)> = groups
        .iter()
        .map(|(p, s)| (p.as_str(), s.clone()))
        .collect();
    let xml = slot_ui::lang::template(&borrowed);
    let path = repo().join("languages/English.xml");
    if std::env::var_os("SLOT_WRITE_LANGUAGE_TEMPLATE").is_some() {
        std::fs::write(&path, &xml).expect("write the template");
    }
    let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        on_disk == xml,
        "languages/English.xml is out of date: run this test with SLOT_WRITE_LANGUAGE_TEMPLATE=1"
    );
    let (_, strings) = slot_ui::lang::parse(&xml).expect("the template reads back");
    assert!(strings.len() > 300, "only {} strings", strings.len());
}

/// slotPlus's own languages: each reads, says its own name, and its help lines fit on one line
/// as the English ones do.
#[test]
fn every_shipped_language_reads_and_its_help_fits() {
    let helps: std::collections::HashSet<&str> = QuickRow::ALL
        .iter()
        .flat_map(|r| [r.help_for_english(false), r.help_for_english(true)])
        .collect();
    let dir = repo().join("languages");
    let mut long = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("languages/").flatten() {
        let path = entry.path();
        if path.file_name().is_some_and(|n| n == "English.xml") {
            continue;
        }
        let xml = std::fs::read_to_string(&path).expect("a language file");
        let (name, strings) = slot_ui::lang::parse(&xml).expect("it reads");
        assert_ne!(name, "English", "{}", path.display());
        for (en, said) in &strings {
            if helps.contains(en.as_str()) && !said.trim().is_empty() {
                let face = slot_ui::quick_description_face(&[said.as_str()]);
                if face.w > 640 || face.h > 23 {
                    long.push(format!("{name} {}px: {said}", face.w));
                }
            }
        }
    }
    assert!(long.is_empty(), "{}", long.join("\n"));
}
