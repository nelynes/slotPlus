//! How one system's picture is shown: its shader, bezel, size and frame blending. The state file
//! keeps one for each system that was changed, and a game can have its own beside it in
//! `Config/game_screen/<system>/<game>.txt`.

use std::path::{Path, PathBuf};

use crate::config::CONFIG_DIR;
use crate::slot_state::step;
use crate::{atomic_write, BezelPick, GbColors, GbPalette, Platform, Scale, Shader};

const FILE: &str = "file:";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ShaderPick {
    /// One of slot's own.
    Slot(Shader),
    /// A RetroArch preset on the card, by its path inside `Shaders`.
    File(String),
}

impl ShaderPick {
    pub fn key(&self) -> String {
        match self {
            ShaderPick::Slot(shader) => shader.name().to_string(),
            ShaderPick::File(name) => format!("{FILE}{name}"),
        }
    }

    pub fn parse(value: &str) -> Option<ShaderPick> {
        match value.strip_prefix(FILE) {
            Some(name) => inside(name).then(|| ShaderPick::File(name.to_string())),
            None => Shader::parse(value).map(ShaderPick::Slot),
        }
    }
}

/// Whether a path from a settings file stays in the folder it is looked up in.
fn inside(name: &str) -> bool {
    !name.is_empty()
        && Path::new(name)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
}

impl BezelPick {
    pub fn key(&self) -> String {
        match self {
            BezelPick::None => "none".to_string(),
            BezelPick::Default => "default".to_string(),
            BezelPick::File(name) => format!("{FILE}{name}"),
        }
    }

    pub fn parse(value: &str) -> Option<BezelPick> {
        match value {
            "none" => Some(BezelPick::None),
            "default" => Some(BezelPick::Default),
            other => other
                .strip_prefix(FILE)
                .filter(|name| inside(name))
                .map(|name| BezelPick::File(name.to_string())),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Blending {
    #[default]
    Off,
    Mix,
    Ghosting,
}

impl Blending {
    pub const ALL: [Blending; 3] = [Blending::Off, Blending::Mix, Blending::Ghosting];

    pub fn key(self) -> &'static str {
        match self {
            Blending::Off => "off",
            Blending::Mix => "mix",
            Blending::Ghosting => "ghosting",
        }
    }

    pub fn parse(value: &str) -> Option<Blending> {
        Blending::ALL.into_iter().find(|b| b.key() == value)
    }

    pub fn step(self, right: bool) -> Blending {
        step(&Blending::ALL, self, right)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ScreenPick {
    pub shader: ShaderPick,
    pub bezel: BezelPick,
    pub scale: Scale,
    pub blending: Blending,
}

impl ScreenPick {
    pub fn default_for(platform: Platform) -> ScreenPick {
        let gb = matches!(platform, Platform::Gb | Platform::Gbc);
        ScreenPick {
            shader: ShaderPick::Slot(match platform {
                Platform::Gba | Platform::Gbav | Platform::Ws | Platform::Lynx => Shader::Lcd3x,
                #[cfg(feature = "nds")]
                Platform::Nds => Shader::Off,
                Platform::Gb | Platform::Gbc | Platform::Pm => Shader::Simpletex,
            }),
            bezel: match gb {
                true => BezelPick::Default,
                false => BezelPick::None,
            },
            scale: Scale::SpFrame,
            blending: Blending::Off,
        }
    }

    pub(crate) fn lines(&self) -> [(&'static str, String); 4] {
        [
            ("shader", self.shader.key()),
            ("bezel", self.bezel.key()),
            ("scale", self.scale.name().to_string()),
            ("blending", self.blending.key().to_string()),
        ]
    }

    /// Takes one line. A value that can't be read leaves the setting as it was.
    pub(crate) fn take(&mut self, key: &str, value: &str) {
        match key {
            "shader" => self.shader = ShaderPick::parse(value).unwrap_or(self.shader.clone()),
            "bezel" => self.bezel = BezelPick::parse(value).unwrap_or(self.bezel.clone()),
            "scale" => self.scale = Scale::parse(value).unwrap_or(self.scale),
            "blending" => self.blending = Blending::parse(value).unwrap_or(self.blending),
            _ => {}
        }
    }
}

const LINE: &str = "picture.";

/// The systems whose picture was changed.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Screens(Vec<(Platform, ScreenPick)>);

impl Screens {
    pub fn get(&self, platform: Platform) -> ScreenPick {
        let platform = platform.hardware();
        self.0
            .iter()
            .find(|(p, _)| *p == platform)
            .map_or_else(|| ScreenPick::default_for(platform), |(_, s)| s.clone())
    }

    pub fn change(&mut self, platform: Platform) -> &mut ScreenPick {
        let platform = platform.hardware();
        let at = match self.0.iter().position(|(p, _)| *p == platform) {
            Some(at) => at,
            None => {
                self.0.push((platform, ScreenPick::default_for(platform)));
                self.0.len() - 1
            }
        };
        &mut self.0[at].1
    }

    pub(crate) fn text(&self) -> String {
        let mut out = String::new();
        for (platform, screen) in &self.0 {
            let system = platform.dir_name().to_ascii_lowercase();
            for (key, value) in screen.lines() {
                out.push_str(&format!("{LINE}{system}.{key}={value}\n"));
            }
        }
        out
    }

    pub(crate) fn take(&mut self, key: &str, value: &str) {
        let Some((system, key)) = key.strip_prefix(LINE).and_then(|k| k.split_once('.')) else {
            return;
        };
        let platform = Platform::ALL
            .into_iter()
            .find(|p| p.dir_name().eq_ignore_ascii_case(system));
        if let Some(platform) = platform {
            self.change(platform).take(key, value);
        }
    }
}

/// A game's own screen settings, which it keeps whatever its system's are changed to.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GameScreen {
    pub picture: ScreenPick,
    pub colour_correction: bool,
    pub gb_colors: GbColors,
}

impl GameScreen {
    fn path(root: &Path, platform: Platform, stem: &str) -> PathBuf {
        root.join(CONFIG_DIR)
            .join("game_screen")
            .join(platform.dir_name())
            .join(format!("{stem}.txt"))
    }

    /// The game's own, if it has any. What its file leaves out is as in `system`.
    pub fn read(root: &Path, platform: Platform, stem: &str, system: GameScreen) -> Option<Self> {
        let text = std::fs::read_to_string(Self::path(root, platform, stem)).ok()?;
        let mut own = system;
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            match key {
                "colour_correction" => own.colour_correction = value == "1",
                "gb_palette" if value == "auto" => own.gb_colors = GbColors::Auto,
                "gb_palette" => {
                    if let Some(p) = GbPalette::parse(value) {
                        own.gb_colors = GbColors::Palette(p);
                    }
                }
                _ => own.picture.take(key, value),
            }
        }
        Some(own)
    }

    pub fn write(&self, root: &Path, platform: Platform, stem: &str) -> std::io::Result<()> {
        let mut text: String = self
            .picture
            .lines()
            .iter()
            .map(|(k, v)| format!("{k}={v}\n"))
            .collect();
        text.push_str(&format!(
            "colour_correction={}\n",
            u8::from(self.colour_correction)
        ));
        if platform == Platform::Gb {
            let palette = match self.gb_colors {
                GbColors::Auto => "auto",
                GbColors::Palette(p) => p.core_name(),
            };
            text.push_str(&format!("gb_palette={palette}\n"));
        }
        let path = Self::path(root, platform, stem);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        atomic_write(&path, text.as_bytes())
    }

    /// The game follows its system again.
    pub fn forget(root: &Path, platform: Platform, stem: &str) -> std::io::Result<()> {
        match std::fs::remove_file(Self::path(root, platform, stem)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{read_slot_state, write_slot_state, SlotState};

    #[test]
    fn a_changed_system_is_kept_and_the_others_keep_their_defaults() {
        let d = tempfile::tempdir().unwrap();
        let mut s = SlotState::default();
        let ws = s.screens.change(Platform::Ws);
        ws.shader = ShaderPick::File("WS/dot.glslp".into());
        ws.bezel = BezelPick::File("Pearl White.png".into());
        ws.scale = Scale::Fit;
        ws.blending = Blending::Ghosting;
        write_slot_state(d.path(), &s).unwrap();
        let read = read_slot_state(d.path());
        assert_eq!(read.screens, s.screens);
        assert_eq!(
            read.screens.get(Platform::Gba),
            ScreenPick::default_for(Platform::Gba)
        );
    }

    #[test]
    fn a_line_that_cannot_be_read_changes_nothing() {
        let mut s = Screens::default();
        for (key, value) in [
            ("picture.gb.shader", "sparkles"),
            ("picture.gb.shader", "file:../../secret.glslp"),
            ("picture.gb.bezel", "file:/etc/passwd"),
            ("picture.gb.scale", "huge"),
            ("picture.nes.shader", "off"),
        ] {
            s.take(key, value);
        }
        assert_eq!(s.get(Platform::Gb), ScreenPick::default_for(Platform::Gb));
    }

    #[test]
    fn a_games_own_settings_come_back_and_can_be_forgotten() {
        let d = tempfile::tempdir().unwrap();
        let system = GameScreen {
            picture: ScreenPick::default_for(Platform::Gb),
            colour_correction: false,
            gb_colors: GbColors::Auto,
        };
        let read = || GameScreen::read(d.path(), Platform::Gb, "Tetris", system.clone());
        assert_eq!(read(), None);
        let mut own = system.clone();
        own.picture.shader = ShaderPick::Slot(Shader::Transparent);
        own.colour_correction = true;
        own.gb_colors = GbColors::Palette(GbPalette::parse("Grayscale").unwrap());
        own.write(d.path(), Platform::Gb, "Tetris").unwrap();
        assert_eq!(read(), Some(own));
        GameScreen::forget(d.path(), Platform::Gb, "Tetris").unwrap();
        assert_eq!(read(), None);
    }
}
