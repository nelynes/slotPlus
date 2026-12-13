//! slotPlus: finding a game's art by its title when its checksum finds none.
//!
//! Art is filed by a dump's checksum, so a patched rom (a fan translation, say, named
//! "Mother (Japan) (Translated En)") has none of its own. The art set publishes, per system,
//! which dump each title's art is under (`names/<folder>.json`, written by its
//! `tools/names.py`); the title is the file's name up to its first bracket.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::Value;
use slot_store::Cart;

use super::index::{ArtIndex, Entry};
use crate::update::UpdateFail;

/// The art set's repository, where the names files are read from.
const PLUS_ART_RAW: &str = "https://raw.githubusercontent.com/nelynes/slotPlus-art/main/";

/// A system's titles: each title's key to its regions and their dumps' checksums.
type Names = HashMap<String, Vec<(String, u32)>>;

/// The regions tried, in order, when the file's name gives none the title was released in.
const REGIONS: [&str; 4] = ["USA", "World", "Europe", "Japan"];

/// A title's key: the name up to its first bracket, without a leading or trailing article,
/// in lower case, letters and digits only. The art set's `tools/names.py` has the same rule.
pub fn title_key(name: &str) -> String {
    let end = name.find(['(', '[']).unwrap_or(name.len());
    let mut title = name[..end].trim().to_lowercase();
    for article in ["the", "a", "an"] {
        if let Some(rest) = title.strip_suffix(&format!(", {article}")) {
            title = rest.to_string();
        }
        title = title.replace(&format!(", {article} - "), " - ");
        if let Some(rest) = title.strip_prefix(&format!("{article} ")) {
            title = rest.to_string();
        }
    }
    title.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// What a file's name says in its brackets, piece by piece: "(USA, Europe) [T-En]" gives
/// USA, Europe and T-En.
fn bracketed(name: &str) -> Vec<&str> {
    name.split(['(', '['])
        .skip(1)
        .filter_map(|part| part.split([')', ']']).next())
        .flat_map(|inside| inside.split(','))
        .map(str::trim)
        .collect()
}

/// The dump a title's art is under: the region the file names if the title has it, or else
/// the first of USA, World, Europe, Japan, or else any.
fn pick(regions: &[(String, u32)], stem: &str) -> Option<u32> {
    let said = bracketed(stem);
    let has = |want: &str, region: &str| region.split(',').any(|r| r.trim() == want);
    said.iter()
        .chain(REGIONS.iter())
        .find_map(|want| regions.iter().find(|(r, _)| has(want, r)))
        .or(regions.first())
        .map(|(_, crc)| *crc)
}

fn parse(json: &[u8]) -> Names {
    let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(json) else {
        return Names::new();
    };
    map.iter()
        .map(|(key, regions)| {
            let regions = regions
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(region, crc)| {
                    let crc = u32::from_str_radix(crc.as_str()?, 16).ok()?;
                    Some((region.clone(), crc))
                })
                .collect();
            (key.clone(), regions)
        })
        .collect()
}

type Kept = Mutex<HashMap<(PathBuf, String), Arc<Names>>>;

/// Each system's titles, fetched once a run.
fn kept() -> &'static Kept {
    static KEPT: std::sync::OnceLock<Kept> = std::sync::OnceLock::new();
    KEPT.get_or_init(Default::default)
}

fn names_for(
    root: &Path,
    folder: &str,
    fetch: &mut dyn FnMut(&str) -> Result<Vec<u8>, UpdateFail>,
) -> Result<Arc<Names>, UpdateFail> {
    let key = (root.to_path_buf(), folder.to_string());
    if let Some(names) = kept().lock().expect("names").get(&key) {
        return Ok(names.clone());
    }
    let names = match fetch(&format!("{PLUS_ART_RAW}names/{folder}.json")) {
        Ok(json) => parse(&json),
        Err(e @ (UpdateFail::Offline | UpdateFail::Clock | UpdateFail::NoWifi)) => return Err(e),
        // A system the set has no list for: nothing to find, and no need to ask again.
        Err(_) => Names::new(),
    };
    let names = Arc::new(names);
    kept().lock().expect("names").insert(key, names.clone());
    Ok(names)
}

/// The art for a cart whose own checksum found none, by its title.
pub fn entry_by_title<'a>(
    root: &Path,
    cart: &Cart,
    index: &'a ArtIndex,
    fetch: &mut dyn FnMut(&str) -> Result<Vec<u8>, UpdateFail>,
) -> Result<Option<&'a Entry>, UpdateFail> {
    let key = title_key(&cart.stem);
    if key.is_empty() {
        return Ok(None);
    }
    let folder = cart.platform.hardware().dir_name();
    let names = names_for(root, folder, fetch)?;
    Ok(names
        .get(&key)
        .and_then(|regions| pick(regions, &cart.stem))
        .and_then(|crc| index.get(crc)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_titles_key_drops_brackets_articles_and_punctuation() {
        assert_eq!(title_key("Mother (Japan) (Translated En)"), "mother");
        assert_eq!(title_key("Mega Man 2 (USA)"), "megaman2");
        assert_eq!(title_key("Legend of Zelda, The (USA) (Rev 1)"), "legendofzelda");
        assert_eq!(title_key("The Legend of Zelda [T-En]"), "legendofzelda");
        assert_eq!(
            title_key("Legend of Zelda, The - A Link to the Past (USA)"),
            "legendofzeldaalinktothepast"
        );
    }

    #[test]
    fn the_region_in_the_files_name_picks_the_dump() {
        let regions = vec![("Europe".to_string(), 2), ("Japan".to_string(), 3), ("USA".to_string(), 1)];
        assert_eq!(pick(&regions, "Mega Man 2 (Japan) (Translated)"), Some(3));
        assert_eq!(pick(&regions, "Mega Man 2 (Translated)"), Some(1));
        assert_eq!(pick(&regions, "Mega Man 2 [T-En by Someone]"), Some(1));
        let both = vec![("USA, Europe".to_string(), 7)];
        assert_eq!(pick(&both, "Game (Europe) (Translated Es)"), Some(7));
        let odd = vec![("Korea".to_string(), 9)];
        assert_eq!(pick(&odd, "Game (Translated)"), Some(9));
    }

    #[test]
    fn a_systems_list_is_read_from_the_art_sets_file() {
        let names = parse(br#"{"mother":{"Japan":"CB084AC5"},"megaman2":{"USA":"0000000A","Europe":"0000000B"}}"#);
        assert_eq!(names["mother"], vec![("Japan".to_string(), 0xCB084AC5)]);
        assert_eq!(names["megaman2"].len(), 2);
    }
}
