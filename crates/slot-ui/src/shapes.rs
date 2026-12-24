//! slotPlus (GKD): which games came in a maker's own cart shape: Namco's, Konami's and Bandai's
//! Famicom cassettes, EA's, Accolade's and Codemasters' Genesis carts, Virtua Racing's and Sonic &
//! Knuckles', Japan's Master System cart, Codemasters' Game Gear cart, and Tengen's and
//! Camerica's NES carts.
//!
//! The lists are slot. for Android's (Baggio94/slot-for-android, GPL-3; read there from
//! ScreenScraper's cart pictures): `famicom_shapes.tsv` is title key, colour, shape, and
//! `home_shells.tsv` is system, shape, title key, region (us, eu or any), colour, finish. A game's
//! shape comes from them (`own_shape`), and the colour its cart was (`own_colour`).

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

/// Whether this is a Famicom game under a fan translation's name that gives no region
/// ("Metal Max (English v1.0)", the user's, 2026-12-19): a translation, of a game the
/// Famicom list knows. A game also sold in the West would not have needed one.
pub fn translated_famicom(stem: &str) -> bool {
    let region = stem
        .split('(')
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(tag, _)| tag))
        .flat_map(|tag| tag.split(','))
        .any(|w| {
            matches!(
                w.trim(),
                "Japan"
                    | "USA"
                    | "Europe"
                    | "World"
                    | "Brazil"
                    | "Korea"
                    | "Asia"
                    | "J"
                    | "U"
                    | "E"
            )
        });
    let lower = stem.to_ascii_lowercase();
    let translated = ["(english", "[t-en", "[t+en", "translat", "(en)"]
        .iter()
        .any(|mark| lower.contains(mark));
    !region && translated && famicom().contains_key(title_key(stem).as_str())
}

/// The games Tengen sold for the NES only in its own cart, without Nintendo's licence.
const TENGEN: [&str; 15] = [
    "afterburner",
    "aliensyndrome",
    "fantasyzone",
    "klax",
    "pacmania",
    "rbibaseball2",
    "rbibaseball3",
    "roadrunner",
    "rollingthunder",
    "shinobi",
    "skullcrossbones",
    "supersprint",
    "tetristhesovietmindgame",
    "toobin",
    "vindicators",
];

/// And the games that also came in a licensed grey Game Pak, Tengen's own or another maker's:
/// only a name that says unlicensed is the black cart's.
const TENGEN_TOO: [&str; 6] = [
    "gauntlet",
    "indianajonesandthetempleofdoom",
    "mspacman",
    "pacman",
    "rbibaseball",
    "tetris",
];

/// Whether an NES game (not a Famicom one) came in Tengen's own cart: by its name, and for a
/// name sold with a licence too, by its "(Unl)" tag. "(Tengen)" is enough for the three whose
/// licensed cart was another maker's.
fn tengen(stem: &str, key: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    let unlicensed = lower.contains("(unl") || lower.contains(", unl");
    let others = matches!(key, "indianajonesandthetempleofdoom" | "mspacman" | "tetris");
    TENGEN.contains(&key)
        || (TENGEN_TOO.contains(&key) && (unlicensed || (others && lower.contains("(tengen"))))
}

/// Whether the art set's scan of a Tengen game's label is squeezed to a Game Pak label's tall
/// shape: Klax's and R.B.I. Baseball 2's, whose own are nearly square as the others' are.
pub fn squeezed_scan(stem: &str) -> bool {
    matches!(title_key(stem).as_str(), "klax" | "rbibaseball2")
}

/// Whether the art set's scan of a Camerica game's label takes in the cart's ribs below it.
pub fn ribs_in_scan(stem: &str) -> bool {
    title_key(stem) == "linusspaceheadscosmiccrusade"
}

/// The Famicom games that came in Bandai's own cassette (the user's photograph, 2026-12-24).
/// slot. for Android's list has the three shapes above and puts most of these in Namco's; the
/// first Kitarou it has in Nintendo's. Told apart by their labels in the art set: the carts
/// Bandai made have a wide label with rounded corners and neither Nintendo's mark nor a part
/// code, which the ones Nintendo made for it have ("SHI-2G").
const BANDAI: [&str; 28] = [
    "akumakunmakainowana",
    "crayonshinchanoratopoipoi",
    "dragonball3gokuuden",
    "dragonballdaimaoufukkatsu",
    "dragonballshenlongnonazo",
    "dragonballzgaidensaiyajinzetsumetsukeikaku",
    "dragonballziigekishinfreeza",
    "dragonballziiiressenjinzouningen",
    "dragonballzkyoushuusaiyajin",
    "gegegenokitarou2youkaigundannochousen",
    "gegegenokitarouyoukaidaimakyou",
    "kamenriderclub",
    "kidousenshizgundamhotscramble",
    "kinnikumanmuscletagmatch",
    "magicaltaruruutokun2mahoudaibouken",
    "magicaltaruruutokunfantasticworld",
    "meimondaisanyakyuubu",
    "obakenoqtarouwanwanpanic",
    "oekakidsanpanmannohiraganadaisuki",
    "oekakidsanpanmantooekakishiyou",
    "pocketzaurusjuuoukennonazo",
    "rokudenashiblues",
    "saintseiyaougondensetsu",
    "sakigakeotokojukushippuuichigousei",
    "sdgundamgaidenknightgundammonogatari",
    "sdgundamgaidenknightgundammonogatari2hikarinoknight",
    "sdgundamgaidenknightgundammonogatari3densetsunokishidan",
    "spaceshadow",
];

/// The ones in Bandai's tall cassette, with the series' name moulded in it.
const FAMILY_TRAINER: &str = "familytrainer";

/// The NES games Camerica sold in its own plated cart (their labels in the art set are its
/// label, with Camerica's name on them). Codemasters' European carts are another shape, and
/// the ones on Aladdin's small cards another again.
const CAMERICA: [&str; 15] = [
    "bee52",
    "bignosefreaksout",
    "bignosethecaveman",
    "fantasticadventuresofdizzy",
    "fantasticadventuresofdizzythe",
    "firehawk",
    "linusspaceheadscosmiccrusade",
    "micromachines",
    "mig29sovietfighter",
    "quattroadventure",
    "quattroarcade",
    "quattrosports",
    "stuntkids",
    "ultimatestuntman",
    "ultimatestuntmanthe",
];

/// Whether an NES game (not a Famicom one) came in Camerica's own cart.
fn camerica(stem: &str, key: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    let europes = lower.contains("europe") && !usa(stem);
    CAMERICA.contains(&key) && !europes && !lower.contains("aladdin")
}

/// Whether Camerica's cart of this game is drawn silver: the two the user photographed so.
/// They were gold first and silver later, and which games were which isn't recorded.
pub(crate) fn silver_camerica(stem: &str) -> bool {
    matches!(title_key(stem).as_str(), "firehawk" | "mig29sovietfighter")
}

fn hex(word: &str) -> Option<[u8; 3]> {
    if word.len() != 6 || !word.is_ascii() {
        return None;
    }
    let at = |i: usize| u8::from_str_radix(&word[i..i + 2], 16).ok();
    Some([at(0)?, at(2)?, at(4)?])
}

fn famicom() -> &'static HashMap<&'static str, ([u8; 3], Option<Mould>)> {
    static TABLE: OnceLock<HashMap<&'static str, ([u8; 3], Option<Mould>)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        FAMICOM_TSV
            .lines()
            .filter_map(|line| {
                let mut cols = line.split('\t');
                let (key, colour, shape) = (cols.next()?, cols.next()?, cols.next()?);
                let mould = match shape.trim() {
                    _ if BANDAI.contains(&key) => Some(Mould::FcBandai),
                    _ if key.starts_with(FAMILY_TRAINER) => Some(Mould::FcTall),
                    "konami" => Some(Mould::FcKonami),
                    "namco" => Some(Mould::FcNamco),
                    _ => None,
                };
                Some((key, (hex(colour)?, mould)))
            })
            .collect()
    })
}

/// A listed cart's colour, and whether it glitters.
type Shells = HashMap<(usize, &'static str, &'static str), ([u8; 3], bool)>;

fn shells() -> &'static Shells {
    static TABLE: OnceLock<Shells> = OnceLock::new();
    TABLE.get_or_init(|| {
        SHELLS_TSV
            .lines()
            .filter_map(|line| {
                let mut cols = line.split('\t');
                let (_system, shape, key, region) =
                    (cols.next()?, cols.next()?, cols.next()?, cols.next()?);
                let (colour, finish) = (cols.next()?, cols.next()?);
                let mould = match shape {
                    "nes" => Mould::Nes,
                    "snes-us" => Mould::Snes,
                    "snes" => Mould::Sfc,
                    "megadrive" => Mould::Md,
                    "megadrive-ea" => Mould::MdEa,
                    "megadrive-accolade" => Mould::MdAccolade,
                    "megadrive-codemasters" => Mould::MdCodemasters,
                    "megadrive-vr" => Mould::MdVr,
                    "megadrive-sk" => Mould::MdSk,
                    "mastersystem-jp" => Mould::SmsJp,
                    "gamegear" => Mould::Gg,
                    "gamegear-codemasters" => Mould::GgCodemasters,
                    _ => return None,
                };
                Some((
                    (mould.index(), key, region),
                    (hex(colour)?, finish.trim() == "glitter"),
                ))
            })
            .collect()
    })
}

fn listed_shell(mould: Mould, key: &str, usa: bool) -> Option<([u8; 3], bool)> {
    let region = if usa { "us" } else { "eu" };
    let table = shells();
    table
        .get(&(mould.index(), key, region))
        .or_else(|| table.get(&(mould.index(), key, "any")))
        .copied()
}

/// The colour a game's cart was in `mould`'s shape, where the lists know it, and whether it
/// glitters: a Famicom cassette's (they came in dozens), a black or sky-blue unlicensed NES
/// cart's, the red of Maximum Carnage and Doom.
///
/// The Sega systems' carts were black whoever made them, so a black one there says nothing
/// the system's own black doesn't, and is left to it.
pub fn own_colour(mould: Mould, stem: &str) -> Option<([u8; 3], bool)> {
    static SEEN: OnceLock<Mutex<HashMap<(usize, String), Option<([u8; 3], bool)>>>> =
        OnceLock::new();
    let sega = match mould {
        Mould::Fc
        | Mould::FcNamco
        | Mould::FcKonami
        | Mould::FcBandai
        | Mould::FcTall
        | Mould::Nes
        | Mould::Tengen
        | Mould::Snes
        | Mould::Sfc => false,
        Mould::Md
        | Mould::MdEa
        | Mould::MdAccolade
        | Mould::MdCodemasters
        | Mould::MdVr
        | Mould::MdSk
        | Mould::SmsJp
        | Mould::Gg
        | Mould::GgCodemasters => true,
        _ => return None,
    };
    let seen = SEEN.get_or_init(Default::default);
    let at = (mould.index(), stem.to_string());
    if let Some(found) = seen.lock().ok().and_then(|s| s.get(&at).copied()) {
        return found;
    }
    let key = title_key(stem);
    let found = match mould {
        Mould::Fc
        | Mould::FcNamco
        | Mould::FcKonami
        | Mould::FcBandai
        | Mould::FcTall => famicom()
            .get(key.as_str())
            .map(|&(colour, _)| (colour, false)),
        // Killer Instinct's black cart, which the lists leave to the code.
        Mould::Snes if key == "killerinstinct" => Some(([0x11, 0x10, 0x11], false)),
        // The lists have Tengen's black for these, which is its own cart's: the ones that came
        // in a licensed Game Pak too were grey there (the user's photographs, 2026-12-23).
        Mould::Nes if TENGEN.contains(&key.as_str()) || TENGEN_TOO.contains(&key.as_str()) => None,
        // The lists have no Tengen shape: its games are there as black Game Paks.
        Mould::Tengen => listed_shell(Mould::Nes, &key, usa(stem)),
        _ => listed_shell(mould, &key, usa(stem)),
    }
    .filter(|(colour, _)| !sega || colour.iter().any(|&c| c >= 0x30));
    if let Ok(mut s) = seen.lock() {
        s.insert(at, found);
    }
    found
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
        Platform::Nes if famicom_game => famicom().get(key.as_str()).and_then(|&(_, mould)| mould),
        Platform::Nes if camerica(stem, &key) => Some(Mould::Camerica),
        Platform::Nes => tengen(stem, &key).then_some(Mould::Tengen),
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
