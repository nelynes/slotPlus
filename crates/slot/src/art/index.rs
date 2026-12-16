use std::collections::HashMap;

use serde_json::Value;
use slot_ui::house_label::Band;

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub ground: [u8; 3],
    pub band: Option<Band>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub real: Option<String>,
    pub logo: Option<String>,
    pub boxed: Option<String>,
    pub look: Option<Look>,
}

pub struct ArtIndex {
    entries: Vec<Entry>,
    by_crc: HashMap<u32, usize>,
}

impl ArtIndex {
    pub fn parse(json: &str) -> Option<ArtIndex> {
        ArtIndex::parse_at(json, "")
    }

    /// slotPlus: an index whose files are at `base`: each path becomes `base` + path, so
    /// art from two sets can sit in one index and still be fetched from the right one.
    pub fn parse_at(json: &str, base: &str) -> Option<ArtIndex> {
        let Value::Object(map) = serde_json::from_str::<Value>(json).ok()? else {
            return None;
        };
        let mut index = ArtIndex {
            entries: Vec::new(),
            by_crc: HashMap::new(),
        };
        for (key, raw) in &map {
            let at = index.entries.len();
            index.entries.push(entry(raw, base));
            let mut crcs: Vec<u32> = crc_of(key).into_iter().collect();
            if let Some(list) = raw["crcs"].as_array() {
                crcs.extend(list.iter().filter_map(|c| c.as_str().and_then(crc_of)));
            }
            for crc in crcs {
                index.by_crc.insert(crc, at);
            }
        }
        Some(index)
    }

    pub fn get(&self, crc: u32) -> Option<&Entry> {
        self.by_crc.get(&crc).map(|&at| &self.entries[at])
    }

    /// slotPlus: `first`, with what it lacks filled from `then`: a checksum only `then`
    /// has comes from it, and for one both have, `first`'s label, logo, box and look win
    /// and `then` fills the rest.
    pub fn merge(mut first: ArtIndex, then: ArtIndex) -> ArtIndex {
        let mut copied: HashMap<usize, usize> = HashMap::new();
        for (crc, at) in then.by_crc {
            let theirs = &then.entries[at];
            match first.by_crc.get(&crc) {
                Some(&mine) => {
                    let e = &mut first.entries[mine];
                    e.real = e.real.take().or_else(|| theirs.real.clone());
                    e.logo = e.logo.take().or_else(|| theirs.logo.clone());
                    e.boxed = e.boxed.take().or_else(|| theirs.boxed.clone());
                    e.look = e.look.take().or_else(|| theirs.look.clone());
                }
                None => {
                    let next = first.entries.len();
                    let new = *copied.entry(at).or_insert(next);
                    if new == next {
                        first.entries.push(theirs.clone());
                    }
                    first.by_crc.insert(crc, new);
                }
            }
        }
        first
    }

    /// slotPlus: how many checksums it knows.
    pub fn len(&self) -> usize {
        self.by_crc.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_crc.is_empty()
    }
}

/// slotPlus (GKD): where a file of our art set is fetched from: its NES, SNES, N64, Master
/// System, Genesis and 32X folders are in the repository but not on the Pages site.
fn base_for<'a>(base: &'a str, path: &str) -> &'a str {
    let unpublished = ["NES/", "SNES/", "N64/", "SMS/", "Genesis/", "32X/"]
        .iter()
        .any(|f| path.starts_with(f));
    match base == crate::art::jobs::PLUS_ART_BASE && unpublished {
        true => crate::art::jobs::PLUS_ART_RAW,
        false => base,
    }
}

fn crc_of(key: &str) -> Option<u32> {
    match key.len() == 8 {
        true => u32::from_str_radix(key, 16).ok(),
        false => None,
    }
}

fn entry(raw: &Value, base: &str) -> Entry {
    let path = |k: &str| raw[k].as_str().map(|p| format!("{}{p}", base_for(base, p)));
    Entry {
        real: path("support-texture"),
        logo: path("wheel"),
        boxed: path("box-3D"),
        look: look(&raw["look"]),
    }
}

fn rgb(v: &Value) -> Option<[u8; 3]> {
    let s = v.as_str()?;
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let at = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
    Some([at(0)?, at(2)?, at(4)?])
}

fn look(raw: &Value) -> Option<Look> {
    if raw["sure"].as_bool() != Some(true) {
        return None;
    }
    let ground = rgb(&raw["ground"])?;
    let b = &raw["band"];
    if b.is_null() {
        return Some(Look { ground, band: None });
    }
    let size = b["size"].as_f64()? as f32;
    if !(size > 0.0 && size < 0.5) {
        return None;
    }
    let band = Band::parse(b["edge"].as_str()?, size, &rgb(&b["colour"])?)?;
    Some(Look {
        ground,
        band: Some(band),
    })
}
