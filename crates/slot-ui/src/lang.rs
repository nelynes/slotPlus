//! slotPlus 3.4: slot's words in another language.
//!
//! A language is an XML file in `Languages/` on the card (or, for slotPlus's own, in
//! `System/languages/`), made from the English template
//! (`languages/English.xml` in the repository, which `tests/lang_template.rs` keeps up to
//! date):
//!
//! ```xml
//! <language name="Español">
//!   <!-- Settings rows -->
//!   <string en="Brightness">Brillo</string>
//!   <string en="Same as {name}">Igual que {name}</string>
//! </language>
//! ```
//!
//! Each string is found by its English text. One left out, or left empty, stays English, so a
//! translation can be finished a bit at a time and a newer slot's new words never show blank.
//! `{name}`-style placeholders are filled in by `tf`. The language is chosen under System →
//! Language and read once as slot starts (slot starts again to change it).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Where a player's own language files go on the card. One here wins over slotPlus's own of
/// the same name.
pub const DIR: &str = "Languages";

/// Where slotPlus's own languages ship, updated with the rest of `System`.
pub const BUILT_IN_DIR: &str = "System/languages";

/// The name of the language slot is written in, shown for it under System → Language.
pub const ENGLISH: &str = "English";

static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

/// `en` in the chosen language, or `en` itself. A string the template should hold is written
/// in the code as `t("…")` or `tf("…", …)`, which `tests/lang_template.rs` finds.
pub fn t(en: &str) -> &str {
    TABLE
        .get()
        .and_then(|table| table.get(en).copied())
        .unwrap_or(en)
}

/// Marks an English string for the template where it can't be translated yet (a `const`, a
/// table read before the language loads): it goes through `t` where it's shown.
pub const fn to_translate(en: &'static str) -> &'static str {
    en
}

/// `t`, with each `{key}` in it replaced by its value.
pub fn tf(en: &str, args: &[(&str, &str)]) -> String {
    let mut text = t(en).to_string();
    for (key, value) in args {
        text = text.replace(&format!("{{{key}}}"), value);
    }
    text
}

/// Whether a language other than English is in use.
pub fn translated() -> bool {
    TABLE.get().is_some_and(|table| !table.is_empty())
}

/// A language file on the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Language {
    /// Its own name for itself, from the file (`name="Español"`).
    pub name: String,
    pub path: PathBuf,
}

/// The languages on the card, by name; English (built in) is not among them.
pub fn available(root: &Path) -> Vec<Language> {
    let mut found: Vec<Language> = [DIR, BUILT_IN_DIR]
        .iter()
        .filter_map(|dir| std::fs::read_dir(root.join(dir)).ok())
        .flat_map(|entries| entries.flatten())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("xml")))
        .filter(|p| {
            !p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with('.'))
        })
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            let (name, _) = parse(&text)?;
            (!name.eq_ignore_ascii_case(ENGLISH)).then_some(Language { name, path })
        })
        .collect();
    // A stable sort keeps the player's own (read first) ahead of slotPlus's of the same name.
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found.dedup_by(|a, b| a.name == b.name);
    found
}

/// Reads the language named `name` from the card and uses it from now on. English, an empty
/// name, a language that isn't there or a second call change nothing. Returns whether the
/// language is in use.
pub fn load(root: &Path, name: &str) -> bool {
    if name.is_empty() || name == ENGLISH {
        return false;
    }
    let Some(language) = available(root).into_iter().find(|l| l.name == name) else {
        eprintln!("slot: language: {name} is not on the card, staying in English");
        return false;
    };
    let Some((_, strings)) = std::fs::read_to_string(&language.path)
        .ok()
        .and_then(|text| parse(&text))
    else {
        return false;
    };
    let count = strings.len();
    let used = install(strings);
    eprintln!(
        "slot: language: {name}, {count} strings from {}",
        language.path.display()
    );
    used
}

/// Uses these (English, translation) pairs from now on: once a process.
pub fn install(strings: Vec<(String, String)>) -> bool {
    let table: HashMap<&'static str, &'static str> = strings
        .into_iter()
        .filter(|(en, text)| !en.is_empty() && !text.trim().is_empty())
        .map(|(en, text)| -> (&'static str, &'static str) {
            (
                Box::leak(en.into_boxed_str()),
                Box::leak(text.into_boxed_str()),
            )
        })
        .collect();
    TABLE.set(table).is_ok()
}

/// A language file's name and its (English, translation) pairs. Comments are skipped, the
/// five XML entities and numeric ones are read, and anything else in the file is ignored.
pub fn parse(xml: &str) -> Option<(String, Vec<(String, String)>)> {
    let xml = strip_comments(xml);
    let open = xml.find("<language")?;
    let head_end = open + xml[open..].find('>')?;
    let name = attribute(&xml[open..head_end], "name")?;
    let mut strings = Vec::new();
    let mut rest = &xml[head_end..];
    while let Some(at) = rest.find("<string") {
        let after = &rest[at..];
        let Some(tag_end) = after.find('>') else {
            break;
        };
        let tag = &after[..tag_end];
        let body = &after[tag_end + 1..];
        if tag.ends_with('/') {
            rest = body;
            continue;
        }
        let Some(close) = body.find("</string>") else {
            break;
        };
        if let Some(en) = attribute(tag, "en") {
            strings.push((en, unescape(&body[..close])));
        }
        rest = &body[close + "</string>".len()..];
    }
    Some((unescape(&name), strings))
}

fn strip_comments(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(at) = rest.find("<!--") {
        out.push_str(&rest[..at]);
        match rest[at..].find("-->") {
            Some(end) => rest = &rest[at + end + 3..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

fn attribute(tag: &str, key: &str) -> Option<String> {
    let mut rest = tag;
    loop {
        let at = rest.find(key)?;
        let before_ok = at == 0 || rest[..at].ends_with(char::is_whitespace);
        let after = rest[at + key.len()..].trim_start();
        if before_ok {
            if let Some(after) = after.strip_prefix('=') {
                let after = after.trim_start();
                let quote = after.chars().next()?;
                if quote == '"' || quote == '\'' {
                    let value = &after[1..];
                    let end = value.find(quote)?;
                    return Some(unescape(&value[..end]));
                }
            }
        }
        rest = &rest[at + key.len()..];
    }
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        let Some(end) = after.find(';') else {
            out.push_str(after);
            return out;
        };
        let entity = &after[1..end];
        let ch = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => out.push(c),
            None => out.push_str(&after[..=end]),
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// `text` written safely inside an XML attribute or element.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The English template: every string, grouped under a comment saying where it shows, each
/// translated to itself, for a translator to copy and fill in.
pub fn template(groups: &[(&str, Vec<String>)]) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(concat!(
        "<!--\n",
        "  slotPlus's words, in English. To translate them:\n",
        "  1. Copy this file and give it your language's name, such as Español.xml.\n",
        "  2. Change name=\"English\" below to your language's own name for itself.\n",
        "  3. Replace the English between <string ...> and </string> with your words. Leave en=\"...\"\n",
        "     as it is: it is how slot finds each one. Keep anything in {braces} as it is.\n",
        "  4. Put the file in the Languages folder on the card, and choose it under\n",
        "     Settings > System > Language.\n",
        "  A string you leave in English, or empty, shows in English.\n",
        "-->\n",
    ));
    out.push_str("<language name=\"English\">\n");
    let mut seen = std::collections::HashSet::new();
    for (place, strings) in groups {
        let fresh: Vec<&String> = strings
            .iter()
            .filter(|s| worth_translating(s) && seen.insert(s.to_string()))
            .collect();
        if fresh.is_empty() {
            continue;
        }
        out.push_str(&format!("\n  <!-- {place} -->\n"));
        for s in fresh {
            let s = escape(s);
            out.push_str(&format!("  <string en=\"{s}\">{s}</string>\n"));
        }
    }
    out.push_str("</language>\n");
    out
}

/// Whether a string has words in it (not just `4×`, `50%` or `—`).
pub fn worth_translating(s: &str) -> bool {
    s.chars().filter(|c| c.is_alphabetic()).count() >= 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_file_reads_its_name_and_strings() {
        let xml = r#"<?xml version="1.0"?>
<!-- a note -->
<language name="Espa&#241;ol">
  <!-- Settings -->
  <string en="Brightness">Brillo</string>
  <string en='Same as {name}'>Igual que {name}</string>
  <string en="Saves &amp; States">Partidas &amp; estados</string>
  <string en="Empty"></string>
  <!-- <string en="Commented">Comentado</string> -->
</language>"#;
        let (name, strings) = parse(xml).expect("a language");
        assert_eq!(name, "Español");
        assert_eq!(
            strings,
            vec![
                ("Brightness".into(), "Brillo".into()),
                ("Same as {name}".into(), "Igual que {name}".into()),
                ("Saves & States".into(), "Partidas & estados".into()),
                ("Empty".into(), String::new()),
            ]
        );
    }

    #[test]
    fn the_template_reads_back_as_english() {
        let groups = [
            (
                "Settings rows",
                vec!["Brightness".to_string(), "Saves & \"States\"".into()],
            ),
            (
                "Toasts",
                vec!["Brightness".to_string(), "4×".into(), "Game Reset".into()],
            ),
        ];
        let xml = template(&groups);
        let (name, strings) = parse(&xml).expect("the template parses");
        assert_eq!(name, "English");
        let en: Vec<&str> = strings.iter().map(|(e, _)| e.as_str()).collect();
        assert_eq!(en, ["Brightness", "Saves & \"States\"", "Game Reset"]);
        assert!(strings.iter().all(|(e, t)| e == t));
    }

    #[test]
    fn placeholders_are_filled_in() {
        assert_eq!(tf("Same as {name}", &[("name", "A")]), "Same as A");
    }
}
