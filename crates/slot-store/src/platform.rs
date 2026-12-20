use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

/// slotPlus: PokeDaisy's buffer, as width << 16 | height: 480x320 for the H700's 720x480 canvas;
/// the GKD sets its own canvas, 800x720, at start-up, as PokeDaisy draws for that.
static POKEDAISY_BUFFER: AtomicU32 = AtomicU32::new(480 << 16 | 320);

/// slotPlus: the buffer PokeDaisy's frames land in, for a canvas other than 720x480.
pub fn set_pokedaisy_buffer(w: u32, h: u32) {
    POKEDAISY_BUFFER.store(w << 16 | h, Ordering::Relaxed);
}

/// slotPlus (GKD): whether home consoles (the NES shelf) are offered. The H700's slotPlus is
/// handhelds only (the user, 2026-12-10), so this is off unless the GKD turns it on.
static HOME_CONSOLES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// slotPlus (GKD): offer the home consoles' shelves, set once at start-up.
pub fn set_home_consoles(on: bool) {
    HOME_CONSOLES.store(on, Ordering::Relaxed);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Platform {
    #[default]
    Gba,
    Gb,
    Gbc,
    Ws,
    Lynx,
    Gg,
    Ngp,
    Tg16,
    Gbav,
    /// The Pokémon mini: a 96x64 black-and-white screen, run by PokeMini.
    Pm,
    /// slotPlus: the PokeDaisy shelf, `Games/PokeDaisy/`. Its Game Boy Advance, Game Boy and
    /// Game Boy Color carts share one folder and one shelf, and play on PokeDaisy's cores; each
    /// is its own system's cart in every other way (`hardware`).
    PdGba,
    PdGb,
    PdGbc,
    Nds,
    /// slotPlus 3.3: PICO-8, Lexaloffle's fantasy console: a 128x128 screen, 16 colours, run by
    /// fake-08 (or the player's own PICO-8). Its carts are `.p8` text or `.p8.png` pictures.
    Pico8,
    /// slotPlus (GKD): the NES shelf, `Games/NES/`: NES and Famicom carts (`.nes`) and Famicom
    /// Disk System disks (`.fds`), run by FCEUmm.
    Nes,
    /// slotPlus (GKD): the SNES shelf, `Games/SNES/`: SNES and Super Famicom carts (`.sfc`,
    /// `.smc`) and Satellaview memory packs (`.bs`), run by snes9x or snes9x2010.
    Snes,
    /// slotPlus (GKD): the Nintendo 64 shelf, `Games/N64/`: carts in any byte order (`.z64`,
    /// `.n64`, `.v64`), run by arqN64.
    N64,
    /// slotPlus (GKD): the Master System shelf, `Games/SMS/`: Master System and Mark III carts
    /// (`.sms`), run by PicoDrive or Gearsystem.
    Sms,
    /// slotPlus (GKD): the Genesis shelf, `Games/Genesis/`: Genesis and Mega Drive carts (`.md`,
    /// `.gen`, `.bin`, `.smd`), run by PicoDrive.
    Md,
    /// slotPlus (GKD): the 32X shelf, `Games/32X/`: 32X carts (`.32x`), run by PicoDrive.
    Sega32x,
    /// slotPlus 3.4: a DS game on the PokeDaisy shelf, played on PokeDaisy's DS core.
    PdNds,
}

impl Platform {
    pub const ALL: [Platform; 22] = [
        Platform::Gba,
        Platform::Gbav,
        Platform::Gbc,
        Platform::Gb,
        Platform::Ws,
        Platform::Lynx,
        Platform::Gg,
        Platform::Ngp,
        Platform::Tg16,
        Platform::Nes,
        Platform::Snes,
        Platform::N64,
        Platform::Sms,
        Platform::Md,
        Platform::Sega32x,
        Platform::Nds,
        Platform::Pm,
        Platform::PdGba,
        Platform::PdGb,
        Platform::PdGbc,
        Platform::PdNds,
        Platform::Pico8,
    ];
    #[cfg(feature = "nds")]
    pub const ALL: [Platform; 7] = [
        Platform::Nds,
        Platform::Gba,
        Platform::Gbav,
        Platform::Gbc,
        Platform::Gb,
        Platform::Ws,
        Platform::Lynx,
    ];

    /// slotPlus (GKD): whether this handheld offers the platform at all: a home console only
    /// where `set_home_consoles` turned them on.
    pub fn offered(self) -> bool {
        !matches!(
            self,
            Platform::Nes
                | Platform::Snes
                | Platform::N64
                | Platform::Sms
                | Platform::Md
                | Platform::Sega32x
        ) || HOME_CONSOLES.load(Ordering::Relaxed)
    }

    pub fn name(self) -> &'static str {
        match self {
            Platform::Gba => "Game Boy Advance",
            Platform::Gb => "Game Boy",
            Platform::Gbc => "Game Boy Color",
            Platform::Ws => "WonderSwan",
            Platform::Lynx => "Atari Lynx",
            Platform::Gg => "Game Gear",
            Platform::Ngp => "NeoGeo Pocket",
            Platform::Tg16 => "TurboGrafx-16",
            Platform::Nes => "NES",
            Platform::Snes => "SNES",
            Platform::N64 => "Nintendo 64",
            Platform::Sms => "Master System",
            Platform::Md => "Genesis",
            Platform::Sega32x => "32X",
            Platform::Nds => "Nintendo DS",
            Platform::Gbav => "Game Boy Advance Video",
            Platform::Pm => "Pokémon mini",
            Platform::Pico8 => "PICO-8",
            Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => "PokeDaisy",
            #[cfg(feature = "nds")]
            Platform::Nds => "Nintendo DS",
        }
    }

    pub fn dir_name(self) -> &'static str {
        match self {
            Platform::Gba => "GBA",
            Platform::Gb => "GB",
            Platform::Gbc => "GBC",
            Platform::Ws => "WS",
            Platform::Lynx => "Lynx",
            Platform::Gg => "GG",
            Platform::Ngp => "NGP",
            Platform::Tg16 => "TG16",
            Platform::Nes => "NES",
            Platform::Snes => "SNES",
            Platform::N64 => "N64",
            Platform::Sms => "SMS",
            Platform::Md => "Genesis",
            Platform::Sega32x => "32X",
            Platform::Nds => "NDS",
            Platform::Gbav => "GBAV",
            Platform::Pm => "PokeMini",
            Platform::Pico8 => "PICO8",
            Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => "PokeDaisy",
            #[cfg(feature = "nds")]
            Platform::Nds => "NDS",
        }
    }

    pub fn hardware(self) -> Platform {
        match self {
            Platform::Gbav | Platform::PdGba => Platform::Gba,
            Platform::PdGb => Platform::Gb,
            Platform::PdGbc => Platform::Gbc,
            Platform::PdNds => Platform::Nds,
            p => p,
        }
    }

    /// What names the platform in Slot's own files (recents, favorites, the last cart): its
    /// folder, lowercased, except the PokeDaisy shelf's Game Boy and Game Boy Color games, which
    /// share `PokeDaisy` with its Game Boy Advance ones and so take a key of their own.
    pub fn key(self) -> String {
        match self {
            Platform::PdGb => "pokedaisy-gb".into(),
            Platform::PdGbc => "pokedaisy-gbc".into(),
            Platform::PdNds => "pokedaisy-nds".into(),
            p => p.dir_name().to_ascii_lowercase(),
        }
    }

    /// slotPlus: a PokeDaisy cart (`Games/PokeDaisy/`), of any of its three systems.
    pub fn is_pokedaisy(self) -> bool {
        matches!(
            self,
            Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds
        )
    }

    /// slotPlus: the platform whose shelf a cart sits on. The PokeDaisy shelf gathers its three
    /// systems' carts on one shelf, which goes by `PdGba`; 32X carts sit on the Genesis
    /// shelf (the user), as the 32X sat on the Genesis; every other platform is its own.
    pub fn shelf(self) -> Platform {
        if self.is_pokedaisy() {
            Platform::PdGba
        } else if self == Platform::Sega32x {
            Platform::Md
        } else {
            self
        }
    }

    /// slotPlus: the folder under `Saves/` that holds a game's battery save. A PokeDaisy game
    /// shares its system's (`Saves/GBA/` for a Game Boy Advance game), so a game moved between
    /// the PokeDaisy shelf and its own keeps its save. Save states stay apart, per core.
    pub fn save_dir_name(self) -> &'static str {
        if self.is_pokedaisy() {
            self.hardware().dir_name()
        } else {
            self.dir_name()
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Platform::Gba | Platform::Gbav | Platform::PdGba => &["gba"],
            Platform::Gb | Platform::Gbc => &["gb", "gbc"],
            // One folder: the extension says which system a PokeDaisy game is.
            Platform::PdGb => &["gb"],
            Platform::PdGbc => &["gbc"],
            Platform::PdNds => &["nds"],
            Platform::Ws => &["ws", "wsc"],
            Platform::Lynx => &["lnx", "lyx"],
            Platform::Gg => &["gg"],
            // NeoGeo Pocket and NeoGeo Pocket Color games share one shelf.
            Platform::Ngp => &["ngp", "ngc", "ngpc"],
            // TurboGrafx-16 and PC Engine HuCards, as the TurboExpress played.
            Platform::Tg16 => &["pce"],
            // NES and Famicom carts, and Famicom Disk System disks.
            Platform::Nes => &["nes", "fds", "unf", "unif"],
            // SNES and Super Famicom carts, and Satellaview memory packs.
            Platform::Snes => &["sfc", "smc", "bs"],
            // Nintendo 64 carts in each byte order dumpers left them in.
            Platform::N64 => &["z64", "n64", "v64"],
            // Master System and Mark III carts.
            Platform::Sms => &["sms"],
            // Genesis and Mega Drive carts, in each form dumpers left them in.
            Platform::Md => &["md", "gen", "bin", "smd"],
            Platform::Sega32x => &["32x"],
            Platform::Pm => &["min"],
            // A `.p8.png` reads as `png`: `accepts` asks for the `.p8` before it.
            Platform::Pico8 => &["p8", "png"],
            Platform::Nds => &["nds"],
        }
    }

    pub fn picture(self) -> (u32, u32) {
        match self {
            Platform::Gba | Platform::Gbav | Platform::PdGba => (240, 160),
            Platform::Gb | Platform::Gbc | Platform::Gg => (160, 144),
            Platform::PdGb | Platform::PdGbc => (160, 144),
            Platform::Ngp => (160, 152),
            // Most HuCard games draw 256x240; some switch to 320, 336 or 512
            // wide, and the frame's own size is used when it does.
            Platform::Tg16 => (256, 240),
            Platform::Nes => (256, 240),
            // 256x224 most of the time; 239 lines with overscan, and 512 wide (448 or 478 lines
            // interlaced) in high resolution, when the frame's own size is used.
            Platform::Snes => (256, 224),
            // 320x240 most of the time (arqN64 cuts a little overscan); 640x480 in high
            // resolution, when the frame's own size is used.
            Platform::N64 => (320, 240),
            // 256x192 most of the time; 224 or 240 lines in a few games.
            Platform::Sms => (256, 192),
            // 320x224 most of the time; 256 wide in some games, 240 lines on PAL.
            Platform::Md | Platform::Sega32x => (320, 224),
            // Both screens, stacked, as DSperate draws them.
            Platform::Nds => (256, 384),
            Platform::Ws => (224, 144),
            Platform::Lynx => (160, 102),
            Platform::Pm => (96, 64),
            Platform::Pico8 => (128, 128),
            // slotPlus 3.4: PokeDaisy's DS stage, both screens laid out as it chooses.
            Platform::PdNds => (512, 384),
        }
    }

    /// The part of the video buffer an "actual size" picture is drawn into,
    /// centred. Most platforms fill the whole 240x160 buffer, which the
    /// canvas shows at 3x. A Lynx picture is only 160x102, so it gets a
    /// 180x120 window and lands at 4x instead of floating in a 3x frame.
    pub fn actual_window(self) -> (u32, u32) {
        match self {
            Platform::Lynx => (180, 120),
            // The canvas at 2x: a 256 to 352 wide picture lands at 2x.
            Platform::Tg16
            | Platform::Nes
            | Platform::Snes
            | Platform::N64
            | Platform::Sms
            | Platform::Md
            | Platform::Sega32x => (360, 240),
            // 96x64 lands at 6x (576x384) in a 120x80 window.
            Platform::Pm => (120, 80),
            _ => (240, 160),
        }
    }

    /// Whether a game on this platform can turn its picture a quarter turn
    /// (a vertical WonderSwan game, or a Lynx game held on its side), which
    /// makes the frame taller than it is wide.
    pub fn turns(self) -> bool {
        matches!(self, Platform::Ws | Platform::Lynx)
    }

    /// Size of the video buffer the host keeps for this platform. GBA, Game
    /// Boy, Game Gear, NeoGeo Pocket and Lynx keep the 240x160 buffer (a
    /// turned Lynx frame is 102x160, which fits and lands at 3x, and the
    /// Pocket's 160x152 lands at 3x too); WonderSwan needs room for a
    /// 144x224 vertical frame, so it gets 360x240 (the canvas at 2x).
    pub fn source_size(self) -> (u32, u32) {
        match self {
            Platform::Gba
            | Platform::Gbav
            | Platform::Gb
            | Platform::Gbc
            | Platform::Lynx
            | Platform::Gg
            | Platform::Ngp
            | Platform::Pm
            // 128x128 fits, and lands at 3x (384x384) on a 640x480 panel.
            | Platform::Pico8 => (240, 160),
            // PokeDaisy draws its own canvas round the game: 240x160 while playing, 360x240 for its
            // companion and menus, 480x320 for its GBA quick menu (`pokedaisy_panel` is the
            // 720x480 canvas). Each frame is centred in this buffer and fills the screen.
            Platform::PdGba | Platform::PdGb | Platform::PdGbc => {
                let wh = POKEDAISY_BUFFER.load(Ordering::Relaxed);
                (wh >> 16, wh & 0xffff)
            }
            Platform::Ws => (360, 240),
            // Room for a 512-wide high resolution picture, and 240 lines.
            Platform::Tg16 => (720, 240),
            Platform::Nes => (360, 240),
            // Room for snes9x's largest frame: 512 wide, 478 lines interlaced.
            Platform::Snes => (512, 480),
            // Room for a 640x480 high resolution picture.
            Platform::N64 => (640, 480),
            // PicoDrive's frames: up to 320x240 (Gearsystem's Master System ones are smaller).
            Platform::Sms | Platform::Md | Platform::Sega32x => (360, 240),
            // The canvas at 1x: the two screens, 256x384 stacked, sit in the
            // middle, and each view of them is a window onto this buffer.
            Platform::Nds => (720, 480),
            // slotPlus 3.4: PokeDaisy's DS frames, its 512x384 stage and its companion's canvas,
            // centred in the canvas at 1x.
            Platform::PdNds => (720, 480),
        }
    }

    pub fn accepts(self, path: &Path) -> bool {
        // A PICO-8 picture cart is `<name>.p8.png`; any other `.png` (a label, a screenshot) is
        // not a cart.
        if self == Platform::Pico8 {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let name = name.to_ascii_lowercase();
            return name.ends_with(".p8") || (name.ends_with(".p8.png") && name.len() > 7);
        }
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| {
                self.extensions()
                    .iter()
                    .any(|k| ext.eq_ignore_ascii_case(k))
            })
    }
}
