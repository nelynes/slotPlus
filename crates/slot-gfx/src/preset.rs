//! RetroArch's GLSL shader presets (`.glslp`), and the parameters its shaders declare.
//! The format is described at docs.libretro.com/development/shader/glsl-shaders.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// More than any preset in RetroArch's own collection uses.
const MAX_PASSES: usize = 32;
/// How deep `#reference` may go, so one that names itself ends.
const MAX_REFERENCES: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scale {
    Source(f32),
    Viewport(f32),
    Absolute(u32),
}

impl Scale {
    pub fn size(self, source: u32, viewport: u32) -> u32 {
        let px = match self {
            Scale::Source(by) => source as f32 * by,
            Scale::Viewport(by) => viewport as f32 * by,
            Scale::Absolute(px) => px as f32,
        };
        (px.round() as u32).max(1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wrap {
    Edge,
    Repeat,
    Mirror,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Pass {
    pub shader: PathBuf,
    /// How the pass reads what came before it.
    pub linear: bool,
    pub wrap: Wrap,
    pub mipmap: bool,
    /// The size it draws at, across and down. `None` on the last pass is the picture's own size
    /// on the screen, and on any other the size it was given.
    pub scale: Option<(Scale, Scale)>,
    pub float: bool,
    pub srgb: bool,
    pub frame_mod: u32,
    pub alias: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Lut {
    pub name: String,
    pub path: PathBuf,
    pub linear: bool,
    pub wrap: Wrap,
    pub mipmap: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Preset {
    pub passes: Vec<Pass>,
    pub luts: Vec<Lut>,
    /// The pass whose last frame shaders can read, if any do.
    pub feedback: Option<usize>,
    pub parameters: BTreeMap<String, f32>,
}

impl Preset {
    /// A preset file, or a single `.glsl` shader drawn at the picture's size.
    pub fn read(path: &Path) -> Result<Preset, String> {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match ext.to_ascii_lowercase().as_str() {
            "glsl" => Ok(Preset {
                passes: vec![Pass {
                    shader: path.to_path_buf(),
                    linear: false,
                    wrap: Wrap::Edge,
                    mipmap: false,
                    scale: None,
                    float: false,
                    srgb: false,
                    frame_mod: 0,
                    alias: None,
                }],
                luts: Vec::new(),
                feedback: None,
                parameters: BTreeMap::new(),
            }),
            "glslp" => Preset::from_values(&values(path, 0)?),
            "slang" | "slangp" | "cg" | "cgp" => {
                Err(format!("{ext} shaders aren't supported, only glsl ones"))
            }
            _ => Err("not a shader preset".into()),
        }
    }

    fn from_values(all: &Values) -> Result<Preset, String> {
        let get = |key: &str| all.get(key).map(|(v, _)| v.as_str());
        let file = |key: &str| all.get(key).map(|(v, dir)| find(dir, v));
        let number = |key: &str| get(key).and_then(|v| v.parse::<f32>().ok());
        let count = number("shaders").unwrap_or(0.0) as usize;
        if count == 0 {
            return Err("the preset names no shaders".into());
        }
        if count > MAX_PASSES {
            return Err(format!("{count} passes, more than {MAX_PASSES}"));
        }
        let mut passes = Vec::with_capacity(count);
        for i in 0..count {
            let key = |name: &str| format!("{name}{i}");
            passes.push(Pass {
                shader: file(&key("shader")).ok_or(format!("the preset has no shader{i}"))?,
                linear: get(&key("filter_linear")).is_some_and(truth),
                wrap: get(&key("wrap_mode")).map_or(Wrap::Edge, wrap),
                mipmap: get(&key("mipmap_input")).is_some_and(truth),
                scale: scale(&get, i, i + 1 == count),
                float: get(&key("float_framebuffer")).is_some_and(truth),
                srgb: get(&key("srgb_framebuffer")).is_some_and(truth),
                frame_mod: number(&key("frame_count_mod")).unwrap_or(0.0) as u32,
                alias: get(&key("alias"))
                    .filter(|a| !a.is_empty())
                    .map(str::to_string),
            });
        }
        let names = |key: &str| -> Vec<String> {
            get(key)
                .unwrap_or("")
                .split(';')
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map(str::to_string)
                .collect()
        };
        let mut luts = Vec::new();
        for name in names("textures") {
            luts.push(Lut {
                path: file(&name).ok_or(format!("the preset has no file for {name}"))?,
                linear: get(&format!("{name}_linear")).is_some_and(truth),
                wrap: get(&format!("{name}_wrap_mode")).map_or(Wrap::Edge, wrap),
                mipmap: get(&format!("{name}_mipmap")).is_some_and(truth),
                name,
            });
        }
        // Every other line that is a number may set a parameter: newer presets don't list them.
        let parameters = all
            .iter()
            .filter_map(|(k, (v, _))| Some((k.clone(), v.parse().ok()?)))
            .collect();
        Ok(Preset {
            passes,
            luts,
            feedback: number("feedback_pass")
                .filter(|p| *p >= 0.0 && (*p as usize) < count)
                .map(|p| p as usize),
            parameters,
        })
    }
}

/// The file a preset names, or one by that name beside the preset or in its `shaders`, for a
/// player who copied the files without their folders.
fn find(dir: &Path, named: &str) -> PathBuf {
    let asked = dir.join(named.replace('\\', "/"));
    let Some(name) = asked.file_name().filter(|_| !asked.is_file()) else {
        return asked;
    };
    [dir.join(name), dir.join("shaders").join(name)]
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or(asked)
}

/// Each key's value, and the folder of the file that set it, which its paths start from.
type Values = BTreeMap<String, (String, PathBuf)>;

fn values(path: &Path, depth: usize) -> Result<Values, String> {
    if depth > MAX_REFERENCES {
        return Err("the preset refers to itself".into());
    }
    let text = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8_lossy(&text);
    let dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
    let (mut under, mut own) = (Values::new(), Values::new());
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}').trim();
        if let Some(other) = line.strip_prefix("#reference") {
            let other = dir.join(unquoted(other).replace('\\', "/"));
            under.extend(values(&other, depth + 1)?);
        } else if !line.starts_with('#') && !line.starts_with("//") {
            if let Some((key, value)) = line.split_once('=') {
                let value = unquoted(value);
                own.insert(key.trim().to_string(), (value.to_string(), dir.clone()));
            }
        }
    }
    under.extend(own);
    Ok(under)
}

fn unquoted(value: &str) -> &str {
    let value = value.trim();
    match value.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or(rest),
        None => {
            let end = ["//", "#"].iter().filter_map(|c| value.find(c)).min();
            value[..end.unwrap_or(value.len())].trim()
        }
    }
}

fn truth(value: &str) -> bool {
    value.eq_ignore_ascii_case("true") || value == "1"
}

fn wrap(value: &str) -> Wrap {
    match value {
        "repeat" => Wrap::Repeat,
        "mirrored_repeat" => Wrap::Mirror,
        // ES has no border colour to clamp to.
        _ => Wrap::Edge,
    }
}

fn scale<'a>(
    get: &impl Fn(&str) -> Option<&'a str>,
    i: usize,
    last: bool,
) -> Option<(Scale, Scale)> {
    let both = get(&format!("scale_type{i}"));
    let axis = |a: &str| {
        let kind = both.or_else(|| get(&format!("scale_type_{a}{i}")));
        let by = get(&format!("scale{i}")).or_else(|| get(&format!("scale_{a}{i}")));
        let by = by.and_then(|v| v.parse::<f32>().ok());
        match kind {
            Some("viewport") => Scale::Viewport(by.unwrap_or(1.0)),
            Some("absolute") => Scale::Absolute(by.unwrap_or(1.0) as u32),
            _ => Scale::Source(by.unwrap_or(1.0)),
        }
    };
    let given = both.is_some()
        || [
            "scale_type_x",
            "scale_type_y",
            "scale",
            "scale_x",
            "scale_y",
        ]
        .iter()
        .any(|k| get(&format!("{k}{i}")).is_some());
    (given || !last).then(|| (axis("x"), axis("y")))
}

/// The parameters a shader declares, with the values it starts them at.
pub fn declared_parameters(source: &str) -> Vec<(String, f32)> {
    source
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("#pragma")?.trim_start();
            let rest = rest.strip_prefix("parameter")?;
            let name = rest.split_whitespace().next()?;
            let start = rest.rsplit_once('"')?.1.split_whitespace().next()?;
            Some((name.to_string(), start.parse().ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, text) in files {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        dir
    }

    #[test]
    fn a_preset_s_passes_textures_and_parameters_are_read() {
        let text = "shaders = \"2\" // two\r\nshader0 = \"shaders/a.glsl\"\r\n\
            filter_linear0 = true\nscale_type_x0 = absolute\nscale_x0 = 640\n\
            scale_type_y0 = source\nscale_y0 = \"2.0\"\nalias0 = \"FIRST\"\n\
            shader1 = shaders\\b.glsl\nwrap_mode1 = \"repeat\"\n# shader2 = c.glsl\n\
            textures = \"BORDER;MASK\"\nBORDER = luts/border.png\nBORDER_linear = true\n\
            MASK = luts/mask.png\nparameters = \"gain\"\ngain = 1.5\n";
        let d = card(&[("p.glslp", text)]);
        let p = Preset::read(&d.path().join("p.glslp")).unwrap();
        assert_eq!(p.passes.len(), 2);
        let first = &p.passes[0];
        assert_eq!(first.shader, d.path().join("shaders/a.glsl"));
        assert_eq!(
            first.scale,
            Some((Scale::Absolute(640), Scale::Source(2.0)))
        );
        assert!(first.linear && first.alias.as_deref() == Some("FIRST"));
        assert_eq!(p.passes[1].shader, d.path().join("shaders/b.glsl"));
        assert_eq!((p.passes[1].scale, p.passes[1].wrap), (None, Wrap::Repeat));
        assert_eq!(p.luts.len(), 2);
        assert!(p.luts[0].linear && !p.luts[1].linear);
        assert_eq!(p.parameters["gain"], 1.5);
    }

    #[test]
    fn a_preset_can_build_on_another_from_its_own_folder() {
        let d = card(&[
            (
                "base/b.glslp",
                "shaders = 1\nshader0 = b.glsl\ngain = 1.0\n",
            ),
            ("mine.glslp", "#reference \"base/b.glslp\"\ngain = 2.0\n"),
            ("loop.glslp", "#reference \"loop.glslp\"\n"),
        ]);
        let p = Preset::read(&d.path().join("mine.glslp")).unwrap();
        assert_eq!(p.passes[0].shader, d.path().join("base/b.glsl"));
        assert_eq!(p.parameters["gain"], 2.0);
        assert!(Preset::read(&d.path().join("loop.glslp")).is_err());
    }

    #[test]
    fn a_preset_finds_files_copied_without_their_folders() {
        let text = "shaders = 2\nshader0 = shaders/a.glsl\nshader1 = ../other/b.glsl\n";
        let d = card(&[("p.glslp", text), ("a.glsl", ""), ("shaders/b.glsl", "")]);
        let p = Preset::read(&d.path().join("p.glslp")).unwrap();
        assert_eq!(p.passes[0].shader, d.path().join("a.glsl"));
        assert_eq!(p.passes[1].shader, d.path().join("shaders/b.glsl"));
    }

    #[test]
    fn a_file_that_is_no_glsl_preset_says_why() {
        let d = card(&[("a.slangp", "shaders = 1\n"), ("b.glslp", "nothing\n")]);
        for name in ["a.slangp", "b.glslp", "gone.glslp"] {
            assert!(Preset::read(&d.path().join(name)).is_err(), "{name}");
        }
    }

    #[test]
    fn a_shader_s_own_parameters_start_where_it_says() {
        let text = "#pragma parameter gain \"Gain, 1 to 2\" 1.25 1.0 2.0 0.05\nvoid main() {}\n";
        assert_eq!(declared_parameters(text), [("gain".to_string(), 1.25)]);
    }
}
