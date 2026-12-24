//! The picture files a person puts on the card: bezels, and shaders from RetroArch.

use std::path::{Path, PathBuf};

use slot_store::Platform;

pub const BEZELS: &str = "Bezels";
pub const SHADERS: &str = "Shaders";

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct CardFiles {
    /// Names inside `Bezels/<system>`.
    pub bezels: Vec<String>,
    /// Paths inside `Shaders`: the ones for every system, then the system's own.
    pub shaders: Vec<String>,
}

impl CardFiles {
    pub fn list(root: &Path, platform: Platform) -> CardFiles {
        let system = platform.hardware().dir_name();
        let shaders = root.join(SHADERS);
        let own = names(&shaders.join(system), is_shader)
            .into_iter()
            .map(|name| format!("{system}/{name}"));
        CardFiles {
            bezels: names(&root.join(BEZELS).join(system), |p| has_ext(p, &["png"])),
            shaders: names(&shaders, is_shader).into_iter().chain(own).collect(),
        }
    }
}

pub fn bezel_path(root: &Path, platform: Platform, name: &str) -> PathBuf {
    root.join(BEZELS)
        .join(platform.hardware().dir_name())
        .join(name)
}

pub fn shader_path(root: &Path, name: &str) -> PathBuf {
    root.join(SHADERS).join(name)
}

/// What a file is called in the menu: its name without the folder and the ending.
pub fn label(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .map_or_else(|| name.to_string(), |s| s.to_string_lossy().into_owned())
}

/// A preset, or a shader that has no preset of its own beside it.
fn is_shader(path: &Path) -> bool {
    has_ext(path, &["glslp"])
        || (has_ext(path, &["glsl"]) && !path.with_extension("glslp").is_file())
}

fn has_ext(path: &Path, wanted: &[&str]) -> bool {
    path.extension()
        .is_some_and(|e| wanted.iter().any(|w| e.eq_ignore_ascii_case(w)))
}

fn names(dir: &Path, wanted: impl Fn(&Path) -> bool) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| !slot_store::is_hidden(p) && wanted(p))
        .filter_map(|p| Some(p.file_name()?.to_str()?.to_owned()))
        .collect();
    files.sort_by_key(|name| (name.to_lowercase(), name.clone()));
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_is_offered_the_shared_shaders_and_its_own() {
        let d = tempfile::tempdir().unwrap();
        for file in [
            "Shaders/crt.glslp",
            "Shaders/scanline.glsl",
            "Shaders/crt.glsl",
            "Shaders/new.slangp",
            "Shaders/shaders/pass0.glsl",
            "Shaders/WS/mono.glslp",
            "Shaders/GB/dmg.glslp",
            "Bezels/WS/White.png",
            "Bezels/WS/notes.txt",
        ] {
            let path = d.path().join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"").unwrap();
        }
        let ws = CardFiles::list(d.path(), Platform::Ws);
        assert_eq!(ws.shaders, ["crt.glslp", "scanline.glsl", "WS/mono.glslp"]);
        assert_eq!(ws.bezels, ["White.png"]);
        assert_eq!(label(&ws.shaders[2]), "mono");
    }
}
