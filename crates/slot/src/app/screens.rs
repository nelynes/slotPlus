//! The picture settings on Android: a shader, bezel, size and frame blending for each system,
//! and a game's own when SELECT is held on the in-game page.

use super::*;
use crate::card_files::{self, CardFiles};
use slot_store::{Blending, GameScreen, ScreenPick, ShaderPick, CONTRAST_MAX, SATURATION_MAX};
use slot_ui::FacePair;

const SCOPE_HOLD_MS: Millis = 3_000;

pub(super) struct FilesScan {
    platform: Platform,
    at: std::time::Instant,
    files: CardFiles,
}

pub(super) struct OwnScreen {
    platform: Platform,
    stem: String,
    screen: GameScreen,
}

/// What the picture settings on Android keep besides the state file.
pub(super) struct ScreenSettings {
    /// The system whose page is open in Settings, Screen.
    system: Platform,
    game: Option<OwnScreen>,
    files: std::sync::Mutex<Vec<FilesScan>>,
    /// Shaders from the card that could not be drawn, and why in a few words.
    broken: Vec<(String, String)>,
    select_held: Option<Millis>,
    scope_faces: Option<[(TexId, u32, u32); 2]>,
    shader_faces: Option<FacePair>,
    bezel_faces: Option<FacePair>,
}

impl Default for ScreenSettings {
    fn default() -> Self {
        ScreenSettings {
            system: Platform::Gba,
            game: None,
            files: std::sync::Mutex::new(Vec::new()),
            broken: Vec::new(),
            select_held: None,
            scope_faces: None,
            shader_faces: None,
            bezel_faces: None,
        }
    }
}

const SYSTEM_ROWS: [(QuickRow, Platform); 6] = [
    (QuickRow::ScreenGba, Platform::Gba),
    (QuickRow::ScreenGbc, Platform::Gbc),
    (QuickRow::ScreenGb, Platform::Gb),
    (QuickRow::ScreenWs, Platform::Ws),
    (QuickRow::ScreenPm, Platform::Pm),
    (QuickRow::ScreenLynx, Platform::Lynx),
];

/// The in-game page's row for a row of a system's page.
fn in_game(row: QuickRow) -> QuickRow {
    match row {
        QuickRow::SysShader => QuickRow::Shader,
        QuickRow::SysBezel => QuickRow::Bezel,
        QuickRow::SysScale => QuickRow::Scale,
        QuickRow::SysBlending => QuickRow::Blending,
        QuickRow::SysPalette => QuickRow::Palette,
        QuickRow::SysColour => QuickRow::ColourCorrection,
        row => row,
    }
}

fn cycle<T: Clone + PartialEq>(choices: &[T], from: &T, right: bool) -> Option<T> {
    let n = choices.len();
    let at = choices.iter().position(|c| c == from).unwrap_or(0);
    let to = match right {
        true => at + 1,
        false => at + n.checked_sub(1)?,
    };
    choices.get(to % n).cloned()
}

fn step_level(level: u8, right: bool, max: u8) -> u8 {
    match right {
        true => (level + 1).min(max),
        false => level.saturating_sub(1),
    }
}

impl App {
    /// The game's own screen settings, while it is the one in the slot.
    fn own_screen(&self) -> Option<&GameScreen> {
        let own = self.screens.game.as_ref()?;
        self.seated_cart()
            .is_some_and(|c| c.platform == own.platform && c.stem == own.stem)
            .then_some(&own.screen)
    }

    pub fn game_screen_on(&self) -> bool {
        self.own_screen().is_some()
    }

    fn system_screen(&self, platform: Platform) -> GameScreen {
        GameScreen {
            picture: self.state.screens.get(platform),
            colour_correction: self.system_colour(platform),
            gb_colors: self.state.gb_colors(),
        }
    }

    /// Reads a game's own screen settings from the card, before its core opens.
    pub fn enter_game_screen(&mut self, platform: Platform, stem: &str) {
        let system = self.system_screen(platform);
        self.screens.game = self
            .root
            .as_deref()
            .and_then(|root| GameScreen::read(root, platform, stem, system))
            .map(|screen| OwnScreen {
                platform,
                stem: stem.to_string(),
                screen,
            });
    }

    /// How a system's picture is shown now: the game's own way if it is playing and has one.
    pub fn screen_pick(&self, platform: Platform) -> ScreenPick {
        if !self.on_android {
            return ScreenPick::default_for(platform);
        }
        match self.own_screen() {
            Some(own) if platform.hardware() == self.playing_platform().hardware() => {
                own.picture.clone()
            }
            _ => self.state.screens.get(platform),
        }
    }

    fn system_colour(&self, platform: Platform) -> bool {
        match platform {
            Platform::Gba | Platform::Gbav => self.state.colour_correction_gba,
            Platform::Ws | Platform::Pm | Platform::Lynx => false,
            #[cfg(feature = "nds")]
            Platform::Nds => false,
            Platform::Gb => self.state.colour_correction_gb,
            Platform::Gbc => self.state.colour_correction_gbc,
        }
    }

    pub fn colour_correction_for(&self, platform: Platform) -> bool {
        match self.own_screen() {
            Some(own) if platform.hardware() == self.playing_platform().hardware() => {
                own.colour_correction
            }
            _ => self.system_colour(platform),
        }
    }

    pub fn gb_colors(&self) -> GbColors {
        self.own_screen()
            .map_or_else(|| self.state.gb_colors(), |own| own.gb_colors)
    }

    /// Whether the game in play takes only the colours armGBA has.
    fn armgba_palette(&self) -> bool {
        self.palette_live && self.core() == Core::Armgba
    }

    /// The Game Boy colours as the game in play shows them.
    pub fn shown_gb_colors(&self) -> GbColors {
        match self.armgba_palette() {
            true => self.gb_colors().on_armgba(),
            false => self.gb_colors(),
        }
    }

    pub(super) fn palette_waits(&self) -> bool {
        self.armgba_palette()
            && crate::core::armgba_colours_it(self.gb_colors()) != self.palette_on_color
    }

    /// Which console the game in play is on, which a state or a reset can change.
    pub fn set_palette_console(&mut self, color: bool) {
        self.palette_on_color = color;
    }

    /// Sends the game its new colours. armGBA changes console only on a reset, so between Auto and
    /// an original Game Boy they show then, and this says so.
    pub(super) fn recolour(&mut self) {
        self.palette_pending = Some(self.gb_colors());
        if self.palette_waits() {
            let now = self.now();
            self.hud.toast(Toast::PaletteFreshStart, now);
        }
    }

    /// The Game Boy colours the open menu page is about.
    pub fn gb_colors_label(&self) -> &'static str {
        match self.phase {
            Phase::QuickMenu { .. } => self.state.gb_colors().label(),
            _ => self.shown_gb_colors().label(),
        }
    }

    fn card_files(&self, platform: Platform) -> CardFiles {
        let Some(root) = self.root() else {
            return CardFiles::default();
        };
        let platform = platform.hardware();
        let now = std::time::Instant::now();
        let mut scans = self
            .screens
            .files
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(scan) = scans
            .iter()
            .find(|s| s.platform == platform && now.duration_since(s.at) < OVERLAY_RESCAN)
        {
            return scan.files.clone();
        }
        let files = CardFiles::list(root, platform);
        scans.retain(|s| s.platform != platform);
        scans.push(FilesScan {
            platform,
            at: now,
            files: files.clone(),
        });
        files
    }

    fn slot_shaders(&self, platform: Platform) -> &'static [Shader] {
        match platform.hardware() {
            Platform::Gba => self.gba_shaders(),
            platform => Shader::choices(platform),
        }
    }

    fn shader_choices(&self, platform: Platform) -> Vec<ShaderPick> {
        let files = self.card_files(platform).shaders;
        self.slot_shaders(platform)
            .iter()
            .map(|s| ShaderPick::Slot(*s))
            .chain(files.into_iter().map(ShaderPick::File))
            .collect()
    }

    fn bezel_choices(&self, platform: Platform) -> Vec<BezelPick> {
        let mut choices = vec![BezelPick::None];
        if matches!(platform, Platform::Gb | Platform::Gbc) {
            choices.push(BezelPick::Default);
        }
        let files = self.card_files(platform).bezels;
        choices.extend(files.into_iter().map(BezelPick::File));
        choices
    }

    /// The slot shader in use. One from the card is drawn over a picture without any.
    pub fn screen_shader(&self) -> Shader {
        let platform = self.playing_platform();
        match self.screen_pick(platform).shader {
            ShaderPick::Slot(s) if !self.on_android || self.slot_shaders(platform).contains(&s) => {
                s
            }
            _ => Shader::Off,
        }
    }

    /// The shader from the card to draw the game with, by its path inside `Shaders`.
    pub fn card_shader(&self) -> Option<String> {
        match self.screen_pick(self.playing_platform()).shader {
            ShaderPick::File(name) if self.why_broken(&name).is_none() => Some(name),
            _ => None,
        }
    }

    /// Notes a shader from the card that can't be drawn here, so the menu can say so.
    pub fn card_shader_failed(&mut self, name: &str, why: &slot_gfx::ShaderError) {
        eprintln!("slot: shader {name}: {why}");
        if self.why_broken(name).is_none() {
            self.screens.broken.push((name.to_string(), why.short()));
        }
    }

    fn why_broken(&self, name: &str) -> Option<&str> {
        let broken = self.screens.broken.iter().find(|(b, _)| b == name)?;
        Some(&broken.1)
    }

    pub fn frame_blend(&self) -> slot_gfx::FrameBlend {
        match self.screen_pick(self.playing_platform()).blending {
            Blending::Off => slot_gfx::FrameBlend::Off,
            Blending::Mix => slot_gfx::FrameBlend::Mix,
            Blending::Ghosting => slot_gfx::FrameBlend::Ghosting,
        }
    }

    pub fn saturation(&self) -> u8 {
        self.state.saturation
    }

    pub fn contrast(&self) -> u8 {
        self.state.contrast
    }

    pub fn resolved_bezel(&self, platform: Platform) -> BezelPick {
        match self.screen_pick(platform).bezel {
            BezelPick::Default if self.overlay_file(platform).is_some() => BezelPick::None,
            bezel => bezel,
        }
    }

    /// The size a system's picture has on a 720x480 canvas when it isn't stretched.
    fn natural_size(&self, platform: Platform, scale: Scale) -> (f32, f32) {
        let (sizing, source) = video_mode::picture_for(
            platform,
            VideoMode::Actual,
            scale,
            self.stretch_of(platform),
        );
        let [_, _, w, h] = slot_gfx::game_layout(
            self.panel,
            match source == WHOLE_TEXTURE {
                true => (slot_gfx::SRC_W, slot_gfx::SRC_H),
                false => platform.picture(),
            },
            sizing,
        )
        .rect;
        if source != WHOLE_TEXTURE {
            return (w, h);
        }
        let ((pw, ph), (bw, bh)) = (platform.picture(), platform.buffer());
        (w * pw as f32 / bw as f32, h * ph as f32 / bh as f32)
    }

    /// The rows, as the in-game page names them, that have nothing to choose for a system.
    fn screen_rows_hidden(&self, platform: Platform) -> Vec<QuickRow> {
        let mut hidden = Vec::new();
        let whole = self.natural_size(platform, Scale::SpFrame);
        let fit = self.natural_size(platform, Scale::Fit);
        let fills = whole.0 >= OUT_W as f32 && whole.1 >= OUT_H as f32;
        if fills || self.bezel_choices(platform).len() < 2 {
            hidden.push(QuickRow::Bezel);
        }
        if (fit.0 - whole.0).abs() < 2.0 {
            hidden.push(QuickRow::Scale);
        }
        if platform != Platform::Gb {
            hidden.push(QuickRow::Palette);
        }
        if !matches!(
            platform.hardware(),
            Platform::Gba | Platform::Gb | Platform::Gbc
        ) {
            hidden.push(QuickRow::ColourCorrection);
        }
        hidden
    }

    /// Puts the picture's rows in or out of the in-game menu.
    pub(super) fn hide_play_screen_rows(&self, hidden: &mut Vec<QuickRow>) {
        if !self.on_android {
            if !cfg!(feature = "nds") {
                hidden.push(QuickRow::Settings);
            }
            return hidden.extend([QuickRow::Bezel, QuickRow::Scale, QuickRow::Blending]);
        }
        hidden.retain(|r| *r != QuickRow::Shader);
        hidden.push(QuickRow::PlayBrightness);
        hidden.extend(self.screen_rows_hidden(self.playing_platform()));
    }

    /// Puts the picture's rows in or out of Settings, Screen.
    pub(super) fn hide_screen_rows(&self, hidden: &mut Vec<QuickRow>) {
        if !self.on_android {
            hidden.extend(QuickRow::SCREEN_SYSTEM);
            return hidden.extend([
                QuickRow::ScreenWs,
                QuickRow::ScreenPm,
                QuickRow::ScreenLynx,
                QuickRow::Saturation,
                QuickRow::Contrast,
            ]);
        }
        let own_page = |r: &QuickRow| {
            *r == QuickRow::Screen
                || [
                    &QuickRow::SCREEN_GBA[..],
                    &QuickRow::SCREEN_GBC,
                    &QuickRow::SCREEN_GB,
                ]
                .contains(&r.page())
        };
        hidden.retain(|r| !own_page(r));
        for (row, platform) in SYSTEM_ROWS {
            let has_games = self.shelves.iter().any(|(rack, shelf)| {
                rack.platform().is_some_and(|p| p.hardware() == platform) && !shelf.carts.is_empty()
            });
            if !has_games {
                hidden.push(row);
            }
        }
        let nothing = self.screen_rows_hidden(self.screens.system);
        hidden.extend(
            QuickRow::SCREEN_SYSTEM
                .into_iter()
                .filter(|r| nothing.contains(&in_game(*r))),
        );
    }

    /// The first row of the page a row of the Settings menu opens.
    pub(super) fn menu_child(&mut self, row: QuickRow) -> Option<QuickRow> {
        let system = SYSTEM_ROWS.into_iter().find(|(r, _)| *r == row);
        match system.filter(|_| self.on_android) {
            Some((_, platform)) => {
                self.screens.system = platform;
                Some(QuickRow::SCREEN_SYSTEM[0])
            }
            None => row.child(),
        }
    }

    /// The row of the Settings menu that a row's page was opened from.
    pub(super) fn menu_parent(&self, row: QuickRow) -> Option<QuickRow> {
        if row.page() != QuickRow::SCREEN_SYSTEM {
            return row.parent();
        }
        SYSTEM_ROWS
            .into_iter()
            .find(|(_, p)| *p == self.screens.system)
            .map(|(r, _)| r)
    }

    /// The system and settings a row of either page is about.
    fn screen_of(&self, row: QuickRow) -> (Platform, GameScreen) {
        if row.page() == QuickRow::SCREEN_SYSTEM {
            let platform = self.screens.system;
            return (platform, self.system_screen(platform));
        }
        let platform = self.playing_platform();
        let screen = self.own_screen().cloned();
        (
            platform,
            screen.unwrap_or_else(|| self.system_screen(platform)),
        )
    }

    pub(super) fn screen_value(&self, row: QuickRow) -> Option<QuickValue> {
        let level = |n| match n {
            0 => QuickValue::Off,
            n => QuickValue::level(n),
        };
        match row {
            QuickRow::Saturation => return Some(level(self.state.saturation)),
            QuickRow::Contrast => return Some(level(self.state.contrast)),
            _ => {}
        }
        let (platform, screen) = self.screen_of(row);
        match in_game(row) {
            QuickRow::Shader => match screen.picture.shader {
                ShaderPick::Slot(s) if self.slot_shaders(platform).contains(&s) => {
                    Some(shader_value(s))
                }
                ShaderPick::Slot(_) => Some(QuickValue::Off),
                ShaderPick::File(_) => None,
            },
            QuickRow::Scale => Some(match screen.picture.scale {
                Scale::SpFrame => QuickValue::Integer,
                Scale::Fit => QuickValue::Fit,
            }),
            QuickRow::Blending => Some(match screen.picture.blending {
                Blending::Off => QuickValue::Off,
                Blending::Mix => QuickValue::Mix,
                Blending::Ghosting => QuickValue::Ghosting,
            }),
            QuickRow::ColourCorrection => Some(QuickValue::flag(screen.colour_correction)),
            _ => None,
        }
    }

    /// The names the open page shows for a shader and a bezel from the card. A shader is only
    /// named here when it is from the card.
    pub fn screen_file_labels(&self) -> (Option<String>, String) {
        let row = match (self.in_game_menu, &self.phase) {
            (Some(row), _) => row,
            (None, Phase::QuickMenu { row }) => *row,
            _ => return (None, String::new()),
        };
        let (platform, screen) = self.screen_of(row);
        let shader = match screen.picture.shader {
            ShaderPick::File(name) => {
                let label = card_files::label(&name);
                Some(if let Some(why) = self.why_broken(&name) {
                    format!("{label} ({why})")
                } else if !self.card_files(platform).shaders.contains(&name) {
                    format!("{label} (not on the card)")
                } else {
                    label
                })
            }
            ShaderPick::Slot(_) => None,
        };
        let bezel = match screen.picture.bezel {
            BezelPick::None => "None".to_string(),
            BezelPick::Default => "Default".to_string(),
            BezelPick::File(name) => card_files::label(&name),
        };
        (shader, bezel)
    }

    pub fn set_screen_file_faces(&mut self, shader: Option<FacePair>, bezel: Option<FacePair>) {
        self.screens.shader_faces = shader;
        self.screens.bezel_faces = bezel;
    }

    pub(super) fn screen_file_faces(&self) -> (Option<FacePair>, Option<FacePair>) {
        (self.screens.shader_faces, self.screens.bezel_faces)
    }

    /// Changes a picture setting. Returns false for any other row.
    pub(super) fn change_screen(&mut self, row: QuickRow, right: bool) -> bool {
        match row {
            QuickRow::Saturation => {
                self.state.saturation = step_level(self.state.saturation, right, SATURATION_MAX);
                self.persist();
                return true;
            }
            QuickRow::Contrast => {
                self.state.contrast = step_level(self.state.contrast, right, CONTRAST_MAX);
                self.persist();
                return true;
            }
            _ => {}
        }
        let what = in_game(row);
        if !self.on_android || what.page() != QuickRow::PLAY_SCREEN {
            return false;
        }
        let (platform, mut screen) = self.screen_of(row);
        let picture = &mut screen.picture;
        match what {
            QuickRow::Shader => {
                let choices = self.shader_choices(platform);
                if let Some(to) = cycle(&choices, &picture.shader, right) {
                    if let ShaderPick::File(name) = &to {
                        self.screens.broken.retain(|(b, _)| b != name);
                    }
                    picture.shader = to;
                }
            }
            QuickRow::Bezel => {
                let choices = self.bezel_choices(platform);
                picture.bezel = cycle(&choices, &picture.bezel, right).unwrap_or_default();
            }
            QuickRow::Scale => {
                picture.scale = match picture.scale {
                    Scale::SpFrame => Scale::Fit,
                    Scale::Fit => Scale::SpFrame,
                }
            }
            QuickRow::Blending => picture.blending = picture.blending.step(right),
            QuickRow::ColourCorrection => screen.colour_correction = !screen.colour_correction,
            QuickRow::Palette => {
                screen.gb_colors = match right {
                    _ if self.armgba_palette() && row.page() != QuickRow::SCREEN_SYSTEM => {
                        screen.gb_colors.step_on_armgba(right)
                    }
                    true => screen.gb_colors.next(),
                    false => screen.gb_colors.prev(),
                }
            }
            _ => return false,
        }
        let on_system_page = row.page() == QuickRow::SCREEN_SYSTEM;
        match self.game_screen_on() && !on_system_page {
            true => {
                if let Some(own) = &mut self.screens.game {
                    own.screen = screen;
                }
                self.save_game_screen();
            }
            false => {
                *self.state.screens.change(platform) = screen.picture;
                match platform.hardware() {
                    Platform::Gba => self.state.colour_correction_gba = screen.colour_correction,
                    Platform::Gb => self.state.colour_correction_gb = screen.colour_correction,
                    Platform::Gbc => self.state.colour_correction_gbc = screen.colour_correction,
                    _ => {}
                }
                self.state.set_gb_colors(screen.gb_colors);
                self.persist();
            }
        }
        match what {
            QuickRow::ColourCorrection => self.colour_pending = Some(self.colour_correction()),
            QuickRow::Palette => self.recolour(),
            _ => {}
        }
        true
    }

    fn save_game_screen(&self) {
        let (Some(own), Some(root)) = (&self.screens.game, &self.root) else {
            return;
        };
        let written = own.screen.write(root, own.platform, &own.stem);
        if let Err(e) = &written {
            eprintln!("slot: game screen: {e}");
        }
        self.card_writes.wrote("game screen", &written);
    }

    /// From the whole system to this game only, starting from the system's settings, or back.
    fn toggle_game_screen(&mut self) {
        let Some((platform, stem)) = self.seated_cart().map(|c| (c.platform, c.stem.clone()))
        else {
            return;
        };
        if self.game_screen_on() {
            self.screens.game = None;
            if let Some(root) = &self.root {
                if let Err(e) = GameScreen::forget(root, platform, &stem) {
                    eprintln!("slot: game screen: {e}");
                    self.card_writes.failed("game screen", &e);
                }
            }
            // The core draws these itself.
            self.colour_pending = Some(self.colour_correction());
            if self.palette_live {
                self.recolour();
            }
            return;
        }
        let screen = self.system_screen(platform);
        self.screens.game = Some(OwnScreen {
            platform,
            stem,
            screen,
        });
        self.save_game_screen();
    }

    /// SELECT went down or came up, as the button itself reports it.
    pub fn select_raw(&mut self, down: bool) {
        self.screens.select_held = down.then(|| self.now());
    }

    /// How much of the 3-second hold is done, 0 to 1, on the in-game page.
    fn scope_hold(&self) -> f32 {
        let on_page = self.on_android
            && matches!(self.phase, Phase::Playing { .. })
            && self
                .in_game_menu_shown()
                .is_some_and(|r| r.page() == QuickRow::PLAY_SCREEN);
        match self.screens.select_held {
            Some(at) if on_page => {
                (self.now().saturating_sub(at) as f32 / SCOPE_HOLD_MS as f32).min(1.0)
            }
            _ => 0.0,
        }
    }

    pub(super) fn screens_tick(&mut self) {
        if self.scope_hold() >= 1.0 {
            self.screens.select_held = None;
            self.toggle_game_screen();
        }
    }

    pub fn set_scope_faces(&mut self, faces: [(TexId, u32, u32); 2]) {
        self.screens.scope_faces = Some(faces);
    }

    /// The note along the top of the in-game page: which games a change reaches and how to
    /// switch. A bar under it fills as SELECT is held.
    pub(super) fn draw_scope_note(&self, out: &mut Vec<Draw>) {
        let Some(faces) = self.screens.scope_faces.filter(|_| self.on_android) else {
            return;
        };
        let (tex, w, h) = faces[usize::from(self.game_screen_on())];
        let canvas = self.canvas();
        let (w, h) = (w as f32, h as f32);
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: h + 14.0,
            colour: [0.0, 0.0, 0.0, 0.72],
        });
        out.push(Draw::Tex {
            x: canvas.centred(w).round(),
            y: 6.0,
            w,
            h,
            tex,
            alpha: 1.0,
        });
        let held = self.scope_hold();
        if held > 0.0 {
            out.push(Draw::Rect {
                x: 0.0,
                y: h + 11.0,
                w: canvas.w * held,
                h: 3.0,
                colour: [0.18, 0.55, 1.0, 1.0],
            });
        }
    }
}
