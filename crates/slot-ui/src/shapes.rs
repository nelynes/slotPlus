//! slotPlus (GKD): which games came in a maker's own cart shape: Namco's and Konami's Famicom
//! cassettes, EA's, Accolade's and Codemasters' Genesis carts, Virtua Racing's and Sonic &
//! Knuckles', Japan's Master System cart and Codemasters' Game Gear cart.
//!
//! The lists are slot. for Android's (Baggio94/slot-for-android, GPL-3; read there from
//! ScreenScraper's cart pictures): `famicom_shapes.tsv` is title key, colour, shape, and
//! `home_shells.tsv` is system, shape, title key, region (us, eu or any), colour, finish. Only
//! the shapes are used here.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use slot_store::Platform;

use crate::bitmaps::Mould;

const FAMICOM_TSV: &str = include_str!("../assets/famicom_shapes.tsv");
const SHELLS_TSV: &str = include_str!("../assets/home_shells.tsv");

/// A game's title as the lists key it: its name without its bracketed tags, letters and
/// digits only, in lower case.
pub fn title_key(stem: &str) -> String {
    let mut depth = 0u32;
    let mut key = String::with_capacity(stem.len());
    for ch in stem.chars() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 && ch.is_ascii_alphanumeric() => key.push(ch.to_ascii_lowercase()),
            _ => {}
        }
    }
    key
}

/// Whether a name's region tags list the USA (or the world).
fn usa(stem: &str) -> bool {
    stem.split('(')
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(tag, _)| tag))
        .flat_map(|tag| tag.split(','))
        .any(|word| matches!(word.trim(), "USA" | "World" | "Canada"))
}

/// Whether a name's region tags list Japan and nowhere in the West.
pub fn japan_only(stem: &str) -> bool {
    let words: Vec<&str> = stem
        .split('(')
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(tag, _)| tag))
        .flat_map(|tag| tag.split(','))
        .map(str::trim)
        .collect();
    words.contains(&"Japan")
        && !words
            .iter()
            .any(|w| matches!(*w, "USA" | "Europe" | "World" | "Brazil" | "Korea"))
}

fn famicom() -> &'static HashMap<&'static str, Mould> {
    static TABLE: OnceLock<HashMap<&'static str, Mould>> = OnceLock::new();
    TABLE.get_or_init(|| {
        FAMICOM_TSV
            .lines()
            .filter_map(|line| {
                let mut cols = line.split('\t');
                let (key, _colour, shape) = (cols.next()?, cols.next()?, cols.next()?);
                let mould = match shape.trim() {
                    "konami" => Mould::FcKonami,
                    "namco" => Mould::FcNamco,
                    _ => return None,
                };
                Some((key, mould))
            })
            .collect()
    })
}

type Shells = HashMap<(usize, &'static str, &'static str), ()>;

fn shells() -> &'static Shells {
    static TABLE: OnceLock<Shells> = OnceLock::new();
    TABLE.get_or_init(|| {
        SHELLS_TSV
            .lines()
            .filter_map(|line| {
                let mut cols = line.split('\t');
                let (_system, shape, key, region) =
                    (cols.next()?, cols.next()?, cols.next()?, cols.next()?);
                let mould = match shape {
                    "megadrive-ea" => Mould::MdEa,
                    "megadrive-accolade" => Mould::MdAccolade,
                    "megadrive-codemasters" => Mould::MdCodemasters,
                    "megadrive-vr" => Mould::MdVr,
                    "megadrive-sk" => Mould::MdSk,
                    "mastersystem-jp" => Mould::SmsJp,
                    "gamegear-codemasters" => Mould::GgCodemasters,
                    _ => return None,
                };
                Some(((mould.index(), key, region), ()))
            })
            .collect()
    })
}

fn listed(moulds: &[Mould], key: &str, usa: bool) -> Option<Mould> {
    let region = if usa { "us" } else { "eu" };
    let table = shells();
    moulds.iter().copied().find(|&m| {
        table.contains_key(&(m.index(), key, region))
            || table.contains_key(&(m.index(), key, "any"))
    })
}

/// The maker's own shape a game came in, if it did. `famicom` says an NES game is a Famicom
/// one, and `japanese` that a Genesis game is Japan's (which came in the Mega Drive cart
/// whoever made it). Kept per game, as the shelf asks every frame.
pub fn own_shape(
    platform: Platform,
    stem: &str,
    famicom_game: bool,
    japanese: bool,
) -> Option<Mould> {
    static SEEN: OnceLock<Mutex<HashMap<(Platform, String), Option<Mould>>>> = OnceLock::new();
    if !matches!(
        platform,
        Platform::Nes | Platform::Md | Platform::Sms | Platform::Gg
    ) {
        return None;
    }
    let seen = SEEN.get_or_init(Default::default);
    let at = (platform, stem.to_string());
    if let Some(found) = seen.lock().ok().and_then(|s| s.get(&at).copied()) {
        return found;
    }
    let key = title_key(stem);
    let found = match platform {
        Platform::Nes if famicom_game => famicom().get(key.as_str()).copied(),
        Platform::Md if !japanese => listed(
            &[
                Mould::MdEa,
                Mould::MdAccolade,
                Mould::MdCodemasters,
                Mould::MdVr,
                Mould::MdSk,
            ],
            &key,
            usa(stem),
        ),
        Platform::Sms if japan_only(stem) => Some(Mould::SmsJp),
        Platform::Sms => listed(&[Mould::SmsJp], &key, usa(stem)),
        Platform::Gg => listed(&[Mould::GgCodemasters], &key, usa(stem)),
        _ => None,
    };
    if let Ok(mut s) = seen.lock() {
        s.insert(at, found);
    }
    found
}
