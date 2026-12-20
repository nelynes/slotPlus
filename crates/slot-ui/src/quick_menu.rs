use crate::bitmaps::{button_legend, ButtonLegend};
use crate::draw::{Canvas, Draw, TexId, OUT_H, OUT_W};
use crate::icon::{Icon, WARNING_INK};
use crate::lang::{t, to_translate};
use crate::plate::{blit, word_face, word_ink, UndoFace, CAP_GAP, HINT_EDGE};
use crate::power_menu::{MENU_H, MENU_INK, MENU_PAD, MENU_PX};
use crate::slot_chrome::{opening, MOUTH_H};
use crate::text;
use slot_store::{CarouselAction, GameButton, Shortcut};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum QuickRow {
    FastForward,
    FastForwardSound,
    Screen,
    Rumble,
    /// slotPlus 3.4: run the panel at the game's own refresh rate (BaseOS 1.6).
    MatchRefresh,
    DateTime,
    About,
    GbaShader,
    GbShader,
    GbaColourCorrection,
    GbColourCorrection,
    Game,
    ResumePowerOn,
    Rewind,
    GbPalette,
    Theme,
    Wallpaper,
    Recents,
    ShelfMode,
    ShowTitles,
    CartSlot,
    KidMode,
    KidShelf,
    WallpaperTint,
    GbcShader,
    GbcColourCorrection,
    Resume,
    States,
    Screenshots,
    Settings,
    ExitGame,
    UndoReset,
    PlayScreen,
    PlayGameplay,
    Shader,
    ColourCorrection,
    Palette,
    ScreenGba,
    GbBezel,
    GbcBezel,
    Bezel,
    GbaBezel,
    ScreenGbc,
    ScreenGb,
    ScreenWs,
    ScreenLynx,
    WsShader,
    LynxShader,
    WsBezel,
    LynxBezel,
    ScreenGg,
    GgShader,
    GgBezel,
    ScreenNgp,
    NgpShader,
    NgpBezel,
    ScreenTg16,
    Tg16Shader,
    Tg16Bezel,
    ScreenNds,
    NdsShader,
    NdsBezel,
    ScreenPm,
    PmShader,
    PmBezel,
    PmFullScreen,
    /// slotPlus 3.3: PICO-8's page under Screen, its Shader alone.
    ScreenPico8,
    ScreenNes,
    /// slotPlus (GKD): the SNES shelf's page under Screen.
    ScreenSnes,
    /// slotPlus (GKD): the Nintendo 64 shelf's page under Screen.
    ScreenN64,
    ScreenSms,
    ScreenMd,
    ScreenSega32x,
    Pico8Shader,
    NesShader,
    SnesShader,
    N64Shader,
    SmsShader,
    MdShader,
    Sega32xShader,
    /// slotPlus 3.4: PICO-8's Fill: the screen's height, square, as L1 (R1 for 3x).
    Pico8Fill,
    General,
    ShelfPrev,
    ShelfNext,
    ShelfFavorite,
    ShelfForget,
    CollPrev,
    CollNext,
    PlayControls,
    Shortcuts,
    GameUp,
    GameDown,
    GameLeft,
    GameRight,
    GameA,
    GameB,
    GameSelect,
    GameStart,
    GameL,
    GameR,
    GameTurboA,
    GameTurboB,
    ScSave,
    ScLoad,
    ScScreenshot,
    ScBrightUp,
    ScBrightDown,
    ScBlueDown,
    ScBlueUp,
    ScColour,
    ScPaletteBack,
    ScPaletteNext,
    ScShaderNext,
    ScShaderBack,
    ScFastForward,
    ScFastForwardToggle,
    ScRewind,
    ScSunlightUp,
    ScSunlightDown,
    ScReset,
    LidOff,
    FetchArt,
    #[cfg(feature = "nds")]
    FetchBoxArt,
    Controls,
    ControlsShelf,
    ControlsCollections,
    ControlsInGame,
    LeftStick,
    ScreenGeneral,
    Brightness,
    BlueLight,
    Saturation,
    Contrast,
    PlayBrightness,
    PlayBlueLight,
    PlaySaturation,
    PlayContrast,
    ResumeInsert,
    UndoSave,
    UndoLoad,
    GbaScale,
    GbScale,
    GbStretch,
    GbcScale,
    GbcStretch,
    /// slotPlus (GKD): Integer, Integer+ or Full Screen for systems whose whole size leaves room.
    WsScale,
    LynxScale,
    NgpScale,
    NesScale,
    /// slotPlus (GKD): the NES picture's shape, Uncorrected or 4:3; `Aspect` is its in-game row.
    NesAspect,
    SnesScale,
    /// slotPlus (GKD): the SNES picture's shape, as the NES's.
    SnesAspect,
    N64Scale,
    SmsScale,
    MdScale,
    Sega32xScale,
    /// slotPlus (GKD): arqN64's Overclock, for less slowdown in the game itself.
    N64Overclock,
    /// slotPlus (GKD): arqN64's Frame Skip, Off or Auto (the N64's Play page).
    N64FrameSkip,
    Aspect,
    Tg16Scale,
    Scale,
    Stretch,
    GbaBlending,
    GbcBlending,
    GbBlending,
    Blending,
    Guide,
    /// slotPlus 3.3: the game's achievement set, as the printout, from the in-game menu.
    AchievementList,
    ScGuide,
    ScTurbo,
    Network,
    Wifi,
    WifiPower,
    Networks,
    CheckUpdates,
    Server,
    Achievements,
    RaUsername,
    RaPassword,
    RaMode,
    RaEncore,
    RaDownload,
    RaSetsStatus,
    RaSetsSystems,
    RaSetsFound,
    RaSetsNone,
    RaSetsBadges,
    Romm,
    Nickname,
    /// slotPlus 3.4: the language slot speaks (`crate::lang`).
    Language,
    RommProtocol,
    RommServer,
    RommPort,
    RommSelfSigned,
    RommPair,
    RommStatus,
    RommPairedServer,
    RommDisconnect,
    GbaOverlay,
    GbOverlay,
    GbcOverlay,
    Overlay,
    BatteryDisplay,
    System,
    ShelfLife,
    ShrinkWrap,
    Dust,
    Wear,
    /// slotPlus Shelf Life: the BEATEN / MASTERED stamp on the front of carts.
    Stamps,
    /// slotPlus Shelf Life: print last month's play at the start of each month.
    MonthlySummary,
    /// slotPlus: a wired controller's A/B and X/Y the other way round, for one labelled
    /// that way. Shown only while one is plugged in.
    PadSwap,
    /// slotPlus Shelf Life: print last month's summary now.
    PrintMonth,
    /// slotPlus Shelf Life: what holding B to wipe a cart takes off it.
    CleanResets,
    /// slotPlus Shelf Life: wipe and unwrap every cart at once, after a held confirmation.
    CleanAllCarts,
    KidAllowance,
    /// slotPlus 3.1: everything that needs the network: Wi-Fi, RetroAchievements, updates.
    Online,
    /// slotPlus 3.1: Kid Mode's own page, under System.
    Kid,
    /// slotPlus Core: one switch for all of Shelf Life (shrink wrap, dust and wear), in place
    /// of its page.
    ShelfLifeSwitch,
    /// slotPlus 3.3: Play → Default Cores: one core for a whole system, a row for each system
    /// with games and a choice of cores.
    DefaultCores,
    DefaultCoreGba,
    DefaultCoreGbav,
    DefaultCoreGb,
    DefaultCoreGbc,
    DefaultCorePico8,
    /// slotPlus (GKD): Settings → Play lists the systems with games; each opens its page.
    PlaySysGba,
    PlaySysGbav,
    PlaySysGbc,
    PlaySysGb,
    PlaySysWs,
    PlaySysLynx,
    PlaySysGg,
    PlaySysNgp,
    PlaySysTg16,
    PlaySysNes,
    PlaySysSnes,
    PlaySysN64,
    PlaySysSms,
    PlaySysMd,
    PlaySysSega32x,
    PlaySysNds,
    PlaySysPm,
    PlaySysPdGba,
    PlaySysPdGb,
    PlaySysPdGbc,
    PlaySysPico8,
    /// slotPlus (GKD): a system's Play page: these rows act on the system it was opened for.
    SysFastForward,
    SysRewind,
    SysRumble,
    SysLeftStick,
    SysResume,
    SysDefaultCore,
    /// slotPlus 3.4: Kid Mode's volume limit, bedtime and wake-up.
    KidVolumeCap,
    KidBedtime,
    KidWake,
    /// slotPlus 3.4: System → Mono Sound.
    Mono,
    /// slotPlus 3.4: Online → RetroShelf, and its page.
    RetroShelf,
    ShelfLink,
    ShelfSend,
    ShelfStatus,
    ShelfUnlink,
    /// slotPlus 3.4: Library → Rename & Delete.
    EditCarts,
    /// slotPlus 3.4: the in-game menu's Swap Cart (the cart switcher), and what a double tap
    /// of MENU opens in a game (Controls → Shortcuts).
    SwapCart,
    ScDoubleTap,
}

impl QuickRow {
    pub const ALL: [QuickRow; 262 + cfg!(feature = "nds") as usize] = [
        QuickRow::FastForward,
        QuickRow::FastForwardSound,
        QuickRow::Screen,
        QuickRow::Rumble,
        QuickRow::MatchRefresh,
        QuickRow::DateTime,
        QuickRow::About,
        QuickRow::GbaShader,
        QuickRow::GbShader,
        QuickRow::GbaColourCorrection,
        QuickRow::GbColourCorrection,
        QuickRow::Game,
        QuickRow::ResumePowerOn,
        QuickRow::Rewind,
        QuickRow::GbPalette,
        QuickRow::Theme,
        QuickRow::Wallpaper,
        QuickRow::Recents,
        QuickRow::ShelfMode,
        QuickRow::ShowTitles,
        QuickRow::CartSlot,
        QuickRow::KidMode,
        QuickRow::KidShelf,
        QuickRow::WallpaperTint,
        QuickRow::GbcShader,
        QuickRow::GbcColourCorrection,
        QuickRow::Resume,
        QuickRow::States,
        QuickRow::Screenshots,
        QuickRow::Settings,
        QuickRow::ExitGame,
        QuickRow::UndoReset,
        QuickRow::PlayScreen,
        QuickRow::PlayGameplay,
        QuickRow::Shader,
        QuickRow::ColourCorrection,
        QuickRow::Palette,
        QuickRow::ScreenGba,
        QuickRow::GbBezel,
        QuickRow::GbcBezel,
        QuickRow::Bezel,
        QuickRow::GbaBezel,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
        QuickRow::ScreenWs,
        QuickRow::ScreenLynx,
        QuickRow::WsShader,
        QuickRow::LynxShader,
        QuickRow::WsBezel,
        QuickRow::LynxBezel,
        QuickRow::ScreenGg,
        QuickRow::GgShader,
        QuickRow::GgBezel,
        QuickRow::ScreenNgp,
        QuickRow::NgpShader,
        QuickRow::NgpBezel,
        QuickRow::ScreenTg16,
        QuickRow::Tg16Shader,
        QuickRow::Tg16Bezel,
        QuickRow::ScreenNds,
        QuickRow::NdsShader,
        QuickRow::NdsBezel,
        QuickRow::ScreenPm,
        QuickRow::PmShader,
        QuickRow::PmBezel,
        QuickRow::PmFullScreen,
        QuickRow::ScreenPico8,
        QuickRow::ScreenNes,
        QuickRow::ScreenSnes,
        QuickRow::ScreenN64,
        QuickRow::ScreenSms,
        QuickRow::ScreenMd,
        QuickRow::ScreenSega32x,
        QuickRow::Pico8Shader,
        QuickRow::NesShader,
        QuickRow::SnesShader,
        QuickRow::N64Shader,
        QuickRow::SmsShader,
        QuickRow::MdShader,
        QuickRow::Sega32xShader,
        QuickRow::Pico8Fill,
        QuickRow::General,
        QuickRow::ShelfPrev,
        QuickRow::ShelfNext,
        QuickRow::ShelfFavorite,
        QuickRow::ShelfForget,
        QuickRow::CollPrev,
        QuickRow::CollNext,
        QuickRow::PlayControls,
        QuickRow::Shortcuts,
        QuickRow::GameUp,
        QuickRow::GameDown,
        QuickRow::GameLeft,
        QuickRow::GameRight,
        QuickRow::GameA,
        QuickRow::GameB,
        QuickRow::GameSelect,
        QuickRow::GameStart,
        QuickRow::GameL,
        QuickRow::GameR,
        QuickRow::GameTurboA,
        QuickRow::GameTurboB,
        QuickRow::ScSave,
        QuickRow::ScLoad,
        QuickRow::ScScreenshot,
        QuickRow::ScBrightUp,
        QuickRow::ScBrightDown,
        QuickRow::ScBlueDown,
        QuickRow::ScBlueUp,
        QuickRow::ScColour,
        QuickRow::ScPaletteBack,
        QuickRow::ScPaletteNext,
        QuickRow::ScShaderNext,
        QuickRow::ScShaderBack,
        QuickRow::ScFastForward,
        QuickRow::ScFastForwardToggle,
        QuickRow::ScRewind,
        QuickRow::ScSunlightUp,
        QuickRow::ScSunlightDown,
        QuickRow::ScReset,
        QuickRow::LidOff,
        QuickRow::FetchArt,
        #[cfg(feature = "nds")]
        QuickRow::FetchBoxArt,
        QuickRow::Controls,
        QuickRow::ControlsShelf,
        QuickRow::ControlsCollections,
        QuickRow::ControlsInGame,
        QuickRow::LeftStick,
        QuickRow::ScreenGeneral,
        QuickRow::Brightness,
        QuickRow::BlueLight,
        QuickRow::Saturation,
        QuickRow::Contrast,
        QuickRow::PlayBrightness,
        QuickRow::PlayBlueLight,
        QuickRow::PlaySaturation,
        QuickRow::PlayContrast,
        QuickRow::ResumeInsert,
        QuickRow::UndoSave,
        QuickRow::UndoLoad,
        QuickRow::GbaScale,
        QuickRow::GbScale,
        QuickRow::GbStretch,
        QuickRow::GbcScale,
        QuickRow::GbcStretch,
        QuickRow::WsScale,
        QuickRow::LynxScale,
        QuickRow::NgpScale,
        QuickRow::NesScale,
        QuickRow::NesAspect,
        QuickRow::SnesScale,
        QuickRow::SnesAspect,
        QuickRow::N64Scale,
        QuickRow::SmsScale,
        QuickRow::MdScale,
        QuickRow::Sega32xScale,
        QuickRow::N64Overclock,
        QuickRow::N64FrameSkip,
        QuickRow::Aspect,
        QuickRow::Tg16Scale,
        QuickRow::Scale,
        QuickRow::Stretch,
        QuickRow::GbaBlending,
        QuickRow::GbcBlending,
        QuickRow::GbBlending,
        QuickRow::Blending,
        QuickRow::Guide,
        QuickRow::AchievementList,
        QuickRow::ScGuide,
        QuickRow::ScTurbo,
        QuickRow::Network,
        QuickRow::Wifi,
        QuickRow::WifiPower,
        QuickRow::Networks,
        QuickRow::CheckUpdates,
        QuickRow::Server,
        QuickRow::Achievements,
        QuickRow::RaUsername,
        QuickRow::RaPassword,
        QuickRow::RaMode,
        QuickRow::RaEncore,
        QuickRow::RaDownload,
        QuickRow::RaSetsStatus,
        QuickRow::RaSetsSystems,
        QuickRow::RaSetsFound,
        QuickRow::RaSetsNone,
        QuickRow::RaSetsBadges,
        QuickRow::Romm,
        QuickRow::Nickname,
        QuickRow::Language,
        QuickRow::RommProtocol,
        QuickRow::RommServer,
        QuickRow::RommPort,
        QuickRow::RommSelfSigned,
        QuickRow::RommPair,
        QuickRow::RommStatus,
        QuickRow::RommPairedServer,
        QuickRow::RommDisconnect,
        QuickRow::GbaOverlay,
        QuickRow::GbOverlay,
        QuickRow::GbcOverlay,
        QuickRow::Overlay,
        QuickRow::BatteryDisplay,
        QuickRow::System,
        QuickRow::ShelfLife,
        QuickRow::ShrinkWrap,
        QuickRow::Dust,
        QuickRow::Wear,
        QuickRow::Stamps,
        QuickRow::MonthlySummary,
        QuickRow::PadSwap,
        QuickRow::PrintMonth,
        QuickRow::CleanResets,
        QuickRow::CleanAllCarts,
        QuickRow::KidAllowance,
        QuickRow::Online,
        QuickRow::Kid,
        QuickRow::ShelfLifeSwitch,
        QuickRow::DefaultCores,
        QuickRow::DefaultCoreGba,
        QuickRow::DefaultCoreGbav,
        QuickRow::DefaultCoreGb,
        QuickRow::DefaultCoreGbc,
        QuickRow::DefaultCorePico8,
        QuickRow::PlaySysGba,
        QuickRow::PlaySysGbav,
        QuickRow::PlaySysGbc,
        QuickRow::PlaySysGb,
        QuickRow::PlaySysWs,
        QuickRow::PlaySysLynx,
        QuickRow::PlaySysGg,
        QuickRow::PlaySysNgp,
        QuickRow::PlaySysTg16,
        QuickRow::PlaySysNes,
        QuickRow::PlaySysSnes,
        QuickRow::PlaySysN64,
        QuickRow::PlaySysSms,
        QuickRow::PlaySysMd,
        QuickRow::PlaySysSega32x,
        QuickRow::PlaySysNds,
        QuickRow::PlaySysPm,
        QuickRow::PlaySysPdGba,
        QuickRow::PlaySysPdGb,
        QuickRow::PlaySysPdGbc,
        QuickRow::PlaySysPico8,
        QuickRow::SysFastForward,
        QuickRow::SysRewind,
        QuickRow::SysRumble,
        QuickRow::SysLeftStick,
        QuickRow::SysResume,
        QuickRow::SysDefaultCore,
        QuickRow::KidVolumeCap,
        QuickRow::KidBedtime,
        QuickRow::KidWake,
        QuickRow::Mono,
        QuickRow::RetroShelf,
        QuickRow::ShelfLink,
        QuickRow::ShelfSend,
        QuickRow::ShelfStatus,
        QuickRow::ShelfUnlink,
        QuickRow::EditCarts,
        QuickRow::SwapCart,
        QuickRow::ScDoubleTap,
    ];

    /// slotPlus 3.1: grouped by what someone is trying to do. Look is how the shelf looks
    /// (`General`), Library how games arrive and are arranged (`Network`), Play how they play
    /// (`Game`), Online whatever needs the network, and System the handheld itself.
    pub const MAIN: [QuickRow; 7] = [
        QuickRow::General,
        QuickRow::Network,
        QuickRow::Game,
        QuickRow::Screen,
        QuickRow::Controls,
        QuickRow::Online,
        QuickRow::System,
    ];

    pub const ONLINE: [QuickRow; 4] = [
        QuickRow::Wifi,
        QuickRow::Achievements,
        QuickRow::RetroShelf,
        QuickRow::CheckUpdates,
    ];

    /// slotPlus 3.4: the RetroShelf page. Not linked: Link Account; linked, the rest.
    pub const RETROSHELF: [QuickRow; 4] = [
        QuickRow::ShelfLink,
        QuickRow::ShelfSend,
        QuickRow::ShelfStatus,
        QuickRow::ShelfUnlink,
    ];

    pub const KID: [QuickRow; 6] = [
        QuickRow::KidMode,
        QuickRow::KidShelf,
        QuickRow::KidAllowance,
        QuickRow::KidVolumeCap,
        QuickRow::KidBedtime,
        QuickRow::KidWake,
    ];

    /// slotPlus: the RetroAchievements page. Hardcore needs a live connection and no save
    /// states, so Cheevo Mode is fixed at Casual.
    pub const ACHIEVEMENTS: [QuickRow; 5] = [
        QuickRow::RaUsername,
        QuickRow::RaPassword,
        QuickRow::RaMode,
        QuickRow::RaEncore,
        QuickRow::RaDownload,
    ];

    /// slotPlus: Download Achievement Sets, as it runs. Read-only: no pointer, every row
    /// lit, and B stops it.
    pub const ACHIEVEMENT_SETS: [QuickRow; 5] = [
        QuickRow::RaSetsStatus,
        QuickRow::RaSetsSystems,
        QuickRow::RaSetsFound,
        QuickRow::RaSetsNone,
        QuickRow::RaSetsBadges,
    ];

    /// slotPlus Shelf Life: how the carts on the shelf show the way they've been kept.
    pub const SHELF_LIFE: [QuickRow; 8] = [
        QuickRow::ShrinkWrap,
        QuickRow::Dust,
        QuickRow::Wear,
        QuickRow::Stamps,
        QuickRow::MonthlySummary,
        QuickRow::PrintMonth,
        QuickRow::CleanResets,
        QuickRow::CleanAllCarts,
    ];

    /// Look. Wallpaper Tint shows only once a picture is the wallpaper.
    pub const GENERAL: [QuickRow; 7] = [
        QuickRow::Theme,
        QuickRow::Wallpaper,
        QuickRow::WallpaperTint,
        QuickRow::CartSlot,
        QuickRow::ShowTitles,
        QuickRow::ShelfLifeSwitch,
        QuickRow::ShelfLife,
    ];

    pub const SYSTEM: [QuickRow; 8] = [
        QuickRow::Kid,
        QuickRow::DateTime,
        QuickRow::Nickname,
        QuickRow::Language,
        QuickRow::LidOff,
        QuickRow::Mono,
        QuickRow::BatteryDisplay,
        QuickRow::About,
    ];

    pub const WIFI: [QuickRow; 2] = [QuickRow::WifiPower, QuickRow::Networks];

    /// Library: how games are arranged, and how they and their art reach the card.
    pub const NETWORK: [QuickRow; 6 + cfg!(feature = "nds") as usize] = [
        QuickRow::ShelfMode,
        QuickRow::Recents,
        QuickRow::EditCarts,
        QuickRow::FetchArt,
        QuickRow::Server,
        QuickRow::Romm,
        #[cfg(feature = "nds")]
        QuickRow::FetchBoxArt,
    ];

    pub const ROMM: [QuickRow; 8] = [
        QuickRow::RommProtocol,
        QuickRow::RommServer,
        QuickRow::RommPort,
        QuickRow::RommSelfSigned,
        QuickRow::RommPair,
        QuickRow::RommStatus,
        QuickRow::RommPairedServer,
        QuickRow::RommDisconnect,
    ];

    pub const ROMM_SETUP: [QuickRow; 5] = [
        QuickRow::RommProtocol,
        QuickRow::RommServer,
        QuickRow::RommPort,
        QuickRow::RommSelfSigned,
        QuickRow::RommPair,
    ];

    pub const ROMM_PAIRED: [QuickRow; 3] = [
        QuickRow::RommStatus,
        QuickRow::RommPairedServer,
        QuickRow::RommDisconnect,
    ];

    pub const CONTROL_PAGES: [QuickRow; 5] = [
        QuickRow::ControlsShelf,
        QuickRow::ControlsCollections,
        QuickRow::Shortcuts,
        QuickRow::ControlsInGame,
        QuickRow::PadSwap,
    ];

    pub const SHELF_KEYS: [QuickRow; 4] = [
        QuickRow::ShelfPrev,
        QuickRow::ShelfNext,
        QuickRow::ShelfFavorite,
        QuickRow::ShelfForget,
    ];

    pub const COLLECTION_KEYS: [QuickRow; 2] = [QuickRow::CollPrev, QuickRow::CollNext];

    pub const CONTROLS: [QuickRow; 12] = [
        QuickRow::GameUp,
        QuickRow::GameDown,
        QuickRow::GameLeft,
        QuickRow::GameRight,
        QuickRow::GameA,
        QuickRow::GameB,
        QuickRow::GameSelect,
        QuickRow::GameStart,
        QuickRow::GameL,
        QuickRow::GameR,
        QuickRow::GameTurboA,
        QuickRow::GameTurboB,
    ];

    pub const SHORTCUTS: [QuickRow; 21] = [
        QuickRow::ScDoubleTap,
        QuickRow::ScSave,
        QuickRow::ScLoad,
        QuickRow::ScReset,
        QuickRow::ScRewind,
        QuickRow::ScFastForward,
        QuickRow::ScFastForwardToggle,
        QuickRow::ScScreenshot,
        QuickRow::ScGuide,
        QuickRow::ScTurbo,
        QuickRow::ScBrightDown,
        QuickRow::ScBrightUp,
        QuickRow::ScBlueDown,
        QuickRow::ScBlueUp,
        QuickRow::ScColour,
        QuickRow::ScPaletteBack,
        QuickRow::ScPaletteNext,
        QuickRow::ScShaderBack,
        QuickRow::ScShaderNext,
        QuickRow::ScSunlightDown,
        QuickRow::ScSunlightUp,
    ];

    pub const SCREEN: [QuickRow; 18] = [
        QuickRow::ScreenGeneral,
        QuickRow::ScreenGba,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
        QuickRow::ScreenWs,
        QuickRow::ScreenLynx,
        QuickRow::ScreenGg,
        QuickRow::ScreenNgp,
        QuickRow::ScreenTg16,
        QuickRow::ScreenNds,
        QuickRow::ScreenPm,
        QuickRow::ScreenPico8,
        QuickRow::ScreenNes,
        QuickRow::ScreenSnes,
        QuickRow::ScreenN64,
        QuickRow::ScreenSms,
        QuickRow::ScreenMd,
        QuickRow::ScreenSega32x,
    ];

    pub const SCREEN_GENERAL: [QuickRow; 5] = [
        QuickRow::Brightness,
        QuickRow::BlueLight,
        QuickRow::Saturation,
        QuickRow::Contrast,
        QuickRow::MatchRefresh,
    ];

    /// The WonderSwan, Lynx, Game Gear, NeoGeo Pocket and TurboGrafx-16 cores
    /// have no colour
    /// correction to set, so their pages hold a shader and a bezel.
    pub const SCREEN_WS: [QuickRow; 3] = [QuickRow::WsShader, QuickRow::WsBezel, QuickRow::WsScale];

    pub const SCREEN_LYNX: [QuickRow; 3] = [
        QuickRow::LynxShader,
        QuickRow::LynxBezel,
        QuickRow::LynxScale,
    ];

    pub const SCREEN_GG: [QuickRow; 2] = [QuickRow::GgShader, QuickRow::GgBezel];

    pub const SCREEN_NGP: [QuickRow; 3] =
        [QuickRow::NgpShader, QuickRow::NgpBezel, QuickRow::NgpScale];

    pub const SCREEN_TG16: [QuickRow; 3] = [
        QuickRow::Tg16Shader,
        QuickRow::Tg16Bezel,
        QuickRow::Tg16Scale,
    ];
    pub const SCREEN_NDS: [QuickRow; 2] = [QuickRow::NdsShader, QuickRow::NdsBezel];

    pub const SCREEN_PM: [QuickRow; 3] = [
        QuickRow::PmShader,
        QuickRow::PmBezel,
        QuickRow::PmFullScreen,
    ];

    /// slotPlus 3.3: PICO-8 has no LCD to imitate and no bezel: only Shimmerless, for the
    /// screen-high Fill.
    pub const SCREEN_PICO8: [QuickRow; 2] = [QuickRow::Pico8Shader, QuickRow::Pico8Fill];
    /// slotPlus (GKD): the NES shelf's page.
    pub const SCREEN_NES: [QuickRow; 3] =
        [QuickRow::NesShader, QuickRow::NesScale, QuickRow::NesAspect];
    /// slotPlus (GKD): the SNES shelf's page.
    pub const SCREEN_SNES: [QuickRow; 3] = [
        QuickRow::SnesShader,
        QuickRow::SnesScale,
        QuickRow::SnesAspect,
    ];
    /// slotPlus (GKD): the Nintendo 64 shelf's page. Its 320x240 is already a TV's shape.
    pub const SCREEN_N64: [QuickRow; 2] = [QuickRow::N64Shader, QuickRow::N64Scale];
    pub const SCREEN_SMS: [QuickRow; 2] = [QuickRow::SmsShader, QuickRow::SmsScale];
    pub const SCREEN_MD: [QuickRow; 2] = [QuickRow::MdShader, QuickRow::MdScale];
    pub const SCREEN_32X: [QuickRow; 2] = [QuickRow::Sega32xShader, QuickRow::Sega32xScale];

    pub const SCREEN_GBA: [QuickRow; 6] = [
        QuickRow::GbaShader,
        QuickRow::GbaOverlay,
        QuickRow::GbaColourCorrection,
        QuickRow::GbaBlending,
        QuickRow::GbaBezel,
        QuickRow::GbaScale,
    ];

    pub const SCREEN_GBC: [QuickRow; 7] = [
        QuickRow::GbcShader,
        QuickRow::GbcOverlay,
        QuickRow::GbcColourCorrection,
        QuickRow::GbcBlending,
        QuickRow::GbcBezel,
        QuickRow::GbcScale,
        QuickRow::GbcStretch,
    ];

    pub const SCREEN_GB: [QuickRow; 8] = [
        QuickRow::GbShader,
        QuickRow::GbOverlay,
        QuickRow::GbColourCorrection,
        QuickRow::GbBlending,
        QuickRow::GbPalette,
        QuickRow::GbBezel,
        QuickRow::GbScale,
        QuickRow::GbStretch,
    ];

    /// Play. Fast Forward's speed carries its sound, and one Resume row covers a cart going
    /// in and the handheld starting up.
    /// Settings → Play. slotPlus (GKD): the systems with games instead, each opening its own
    /// page (`PLAY_SYSTEM`); the first six rows are hidden there, the systems elsewhere.
    pub const GAME: [QuickRow; 27] = [
        QuickRow::FastForward,
        QuickRow::Rewind,
        QuickRow::Rumble,
        QuickRow::LeftStick,
        QuickRow::ResumeInsert,
        QuickRow::DefaultCores,
        QuickRow::PlaySysGba,
        QuickRow::PlaySysGbav,
        QuickRow::PlaySysGbc,
        QuickRow::PlaySysGb,
        QuickRow::PlaySysWs,
        QuickRow::PlaySysLynx,
        QuickRow::PlaySysGg,
        QuickRow::PlaySysNgp,
        QuickRow::PlaySysTg16,
        QuickRow::PlaySysNes,
        QuickRow::PlaySysSnes,
        QuickRow::PlaySysN64,
        QuickRow::PlaySysSms,
        QuickRow::PlaySysMd,
        QuickRow::PlaySysSega32x,
        QuickRow::PlaySysNds,
        QuickRow::PlaySysPm,
        QuickRow::PlaySysPdGba,
        QuickRow::PlaySysPdGb,
        QuickRow::PlaySysPdGbc,
        QuickRow::PlaySysPico8,
    ];

    /// slotPlus (GKD): a system's Play page, the rows that apply to it shown.
    pub const PLAY_SYSTEM: [QuickRow; 8] = [
        QuickRow::SysFastForward,
        QuickRow::SysRewind,
        QuickRow::SysRumble,
        QuickRow::SysLeftStick,
        QuickRow::SysResume,
        QuickRow::SysDefaultCore,
        QuickRow::N64Overclock,
        QuickRow::N64FrameSkip,
    ];

    /// slotPlus (GKD): the system a Play list row opens.
    pub fn play_system(self) -> Option<slot_store::Platform> {
        use slot_store::Platform;
        Some(match self {
            QuickRow::PlaySysGba => Platform::Gba,
            QuickRow::PlaySysGbav => Platform::Gbav,
            QuickRow::PlaySysGbc => Platform::Gbc,
            QuickRow::PlaySysGb => Platform::Gb,
            QuickRow::PlaySysWs => Platform::Ws,
            QuickRow::PlaySysLynx => Platform::Lynx,
            QuickRow::PlaySysGg => Platform::Gg,
            QuickRow::PlaySysNgp => Platform::Ngp,
            QuickRow::PlaySysTg16 => Platform::Tg16,
            QuickRow::PlaySysNes => Platform::Nes,
            QuickRow::PlaySysSnes => Platform::Snes,
            QuickRow::PlaySysN64 => Platform::N64,
            QuickRow::PlaySysSms => Platform::Sms,
            QuickRow::PlaySysMd => Platform::Md,
            QuickRow::PlaySysSega32x => Platform::Sega32x,
            QuickRow::PlaySysNds => Platform::Nds,
            QuickRow::PlaySysPm => Platform::Pm,
            QuickRow::PlaySysPdGba => Platform::PdGba,
            QuickRow::PlaySysPdGb => Platform::PdGb,
            QuickRow::PlaySysPdGbc => Platform::PdGbc,
            QuickRow::PlaySysPico8 => Platform::Pico8,
            _ => return None,
        })
    }

    /// slotPlus (GKD): the Play list row for a system.
    pub fn play_row(system: slot_store::Platform) -> QuickRow {
        QuickRow::GAME[6..]
            .iter()
            .copied()
            .find(|r| r.play_system() == Some(system))
            .unwrap_or(QuickRow::GAME[6])
    }

    /// slotPlus 3.3: Play → Default Cores, each system's row shown when it has games.
    pub const DEFAULT_CORES: [QuickRow; 5] = [
        QuickRow::DefaultCoreGba,
        QuickRow::DefaultCoreGbav,
        QuickRow::DefaultCoreGb,
        QuickRow::DefaultCoreGbc,
        QuickRow::DefaultCorePico8,
    ];

    /// slotPlus 3.3: the system a Default Cores row sets.
    pub fn default_core_system(self) -> Option<slot_store::Platform> {
        use slot_store::Platform;
        Some(match self {
            QuickRow::DefaultCoreGba => Platform::Gba,
            QuickRow::DefaultCoreGbav => Platform::Gbav,
            QuickRow::DefaultCoreGb => Platform::Gb,
            QuickRow::DefaultCoreGbc => Platform::Gbc,
            QuickRow::DefaultCorePico8 => Platform::Pico8,
            _ => return None,
        })
    }

    pub const PLAY: [QuickRow; 11] = [
        QuickRow::Resume,
        QuickRow::UndoSave,
        QuickRow::UndoLoad,
        QuickRow::UndoReset,
        QuickRow::States,
        QuickRow::SwapCart,
        QuickRow::Screenshots,
        QuickRow::Guide,
        QuickRow::AchievementList,
        QuickRow::Settings,
        QuickRow::ExitGame,
    ];

    pub const SETTINGS: [QuickRow; 3] = [
        QuickRow::PlayScreen,
        QuickRow::PlayGameplay,
        QuickRow::PlayControls,
    ];

    pub const PLAY_SCREEN: [QuickRow; 13] = [
        QuickRow::Shader,
        QuickRow::Overlay,
        QuickRow::Bezel,
        QuickRow::Scale,
        QuickRow::Aspect,
        QuickRow::Stretch,
        QuickRow::Palette,
        QuickRow::ColourCorrection,
        QuickRow::Blending,
        QuickRow::PlayBrightness,
        QuickRow::PlayBlueLight,
        QuickRow::PlaySaturation,
        QuickRow::PlayContrast,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn page(self) -> &'static [QuickRow] {
        match self {
            QuickRow::ScreenGeneral
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb
            | QuickRow::ScreenWs
            | QuickRow::ScreenLynx
            | QuickRow::ScreenGg
            | QuickRow::ScreenNgp
            | QuickRow::ScreenTg16
            | QuickRow::ScreenNds
            | QuickRow::ScreenPm
            | QuickRow::ScreenPico8 => &QuickRow::SCREEN,
            QuickRow::ScreenNes
            | QuickRow::ScreenSnes
            | QuickRow::ScreenN64
            | QuickRow::ScreenSms
            | QuickRow::ScreenMd
            | QuickRow::ScreenSega32x => &QuickRow::SCREEN,
            QuickRow::Brightness
            | QuickRow::BlueLight
            | QuickRow::Saturation
            | QuickRow::Contrast
            | QuickRow::MatchRefresh => &QuickRow::SCREEN_GENERAL,
            QuickRow::PlayBrightness
            | QuickRow::PlayBlueLight
            | QuickRow::PlaySaturation
            | QuickRow::PlayContrast => &QuickRow::PLAY_SCREEN,
            QuickRow::WsShader | QuickRow::WsBezel | QuickRow::WsScale => &QuickRow::SCREEN_WS,
            QuickRow::LynxShader | QuickRow::LynxBezel | QuickRow::LynxScale => {
                &QuickRow::SCREEN_LYNX
            }
            QuickRow::GgShader | QuickRow::GgBezel => &QuickRow::SCREEN_GG,
            QuickRow::NgpShader | QuickRow::NgpBezel | QuickRow::NgpScale => &QuickRow::SCREEN_NGP,
            QuickRow::Tg16Shader | QuickRow::Tg16Bezel | QuickRow::Tg16Scale => {
                &QuickRow::SCREEN_TG16
            }
            QuickRow::NdsShader | QuickRow::NdsBezel => &QuickRow::SCREEN_NDS,
            QuickRow::PmShader | QuickRow::PmBezel | QuickRow::PmFullScreen => &QuickRow::SCREEN_PM,
            QuickRow::Pico8Shader | QuickRow::Pico8Fill => &QuickRow::SCREEN_PICO8,
            QuickRow::NesShader | QuickRow::NesScale | QuickRow::NesAspect => &QuickRow::SCREEN_NES,
            QuickRow::SnesShader | QuickRow::SnesScale | QuickRow::SnesAspect => {
                &QuickRow::SCREEN_SNES
            }
            QuickRow::N64Shader | QuickRow::N64Scale => &QuickRow::SCREEN_N64,
            QuickRow::SmsShader | QuickRow::SmsScale => &QuickRow::SCREEN_SMS,
            QuickRow::MdShader | QuickRow::MdScale => &QuickRow::SCREEN_MD,
            QuickRow::Sega32xShader | QuickRow::Sega32xScale => &QuickRow::SCREEN_32X,
            QuickRow::GbaShader
            | QuickRow::GbaOverlay
            | QuickRow::GbaColourCorrection
            | QuickRow::GbaBlending
            | QuickRow::GbaBezel
            | QuickRow::GbaScale => &QuickRow::SCREEN_GBA,
            QuickRow::GbcShader
            | QuickRow::GbcOverlay
            | QuickRow::GbcColourCorrection
            | QuickRow::GbcBlending
            | QuickRow::GbcBezel
            | QuickRow::GbcScale
            | QuickRow::GbcStretch => &QuickRow::SCREEN_GBC,
            QuickRow::GbShader
            | QuickRow::GbOverlay
            | QuickRow::GbColourCorrection
            | QuickRow::GbBlending
            | QuickRow::GbPalette
            | QuickRow::GbBezel
            | QuickRow::GbScale
            | QuickRow::GbStretch => &QuickRow::SCREEN_GB,
            QuickRow::FastForward
            | QuickRow::FastForwardSound
            | QuickRow::Rewind
            | QuickRow::Rumble
            | QuickRow::LeftStick
            | QuickRow::ResumeInsert
            | QuickRow::DefaultCores
            | QuickRow::ResumePowerOn => &QuickRow::GAME,
            QuickRow::PlaySysGba
            | QuickRow::PlaySysGbav
            | QuickRow::PlaySysGbc
            | QuickRow::PlaySysGb
            | QuickRow::PlaySysWs
            | QuickRow::PlaySysLynx
            | QuickRow::PlaySysGg
            | QuickRow::PlaySysNgp
            | QuickRow::PlaySysTg16
            | QuickRow::PlaySysNes
            | QuickRow::PlaySysSnes
            | QuickRow::PlaySysN64
            | QuickRow::PlaySysSms
            | QuickRow::PlaySysMd
            | QuickRow::PlaySysSega32x
            | QuickRow::PlaySysNds
            | QuickRow::PlaySysPm
            | QuickRow::PlaySysPdGba
            | QuickRow::PlaySysPdGb
            | QuickRow::PlaySysPdGbc
            | QuickRow::PlaySysPico8 => &QuickRow::GAME,
            QuickRow::SysFastForward
            | QuickRow::SysRewind
            | QuickRow::SysRumble
            | QuickRow::SysLeftStick
            | QuickRow::SysResume
            | QuickRow::SysDefaultCore
            | QuickRow::N64Overclock
            | QuickRow::N64FrameSkip => &QuickRow::PLAY_SYSTEM,
            QuickRow::DefaultCoreGba
            | QuickRow::DefaultCoreGbav
            | QuickRow::DefaultCoreGb
            | QuickRow::DefaultCoreGbc
            | QuickRow::DefaultCorePico8 => &QuickRow::DEFAULT_CORES,
            QuickRow::Wallpaper
            | QuickRow::WallpaperTint
            | QuickRow::Theme
            | QuickRow::ShowTitles
            | QuickRow::CartSlot
            | QuickRow::ShelfLife
            | QuickRow::ShelfLifeSwitch => &QuickRow::GENERAL,
            QuickRow::KidMode
            | QuickRow::KidShelf
            | QuickRow::KidAllowance
            | QuickRow::KidVolumeCap
            | QuickRow::KidBedtime
            | QuickRow::KidWake => &QuickRow::KID,
            QuickRow::ShrinkWrap
            | QuickRow::Dust
            | QuickRow::Wear
            | QuickRow::Stamps
            | QuickRow::MonthlySummary
            | QuickRow::PrintMonth
            | QuickRow::CleanResets
            | QuickRow::CleanAllCarts => &QuickRow::SHELF_LIFE,
            QuickRow::Kid
            | QuickRow::DateTime
            | QuickRow::LidOff
            | QuickRow::BatteryDisplay
            | QuickRow::About
            | QuickRow::Mono
            | QuickRow::Nickname
            | QuickRow::Language => &QuickRow::SYSTEM,
            QuickRow::Wifi
            | QuickRow::Achievements
            | QuickRow::RetroShelf
            | QuickRow::CheckUpdates => &QuickRow::ONLINE,
            QuickRow::ShelfLink
            | QuickRow::ShelfSend
            | QuickRow::ShelfStatus
            | QuickRow::ShelfUnlink => &QuickRow::RETROSHELF,
            QuickRow::WifiPower | QuickRow::Networks => &QuickRow::WIFI,
            QuickRow::ShelfMode
            | QuickRow::Recents
            | QuickRow::EditCarts
            | QuickRow::FetchArt
            | QuickRow::Romm
            | QuickRow::Server => &QuickRow::NETWORK,
            QuickRow::RaUsername
            | QuickRow::RaPassword
            | QuickRow::RaMode
            | QuickRow::RaEncore
            | QuickRow::RaDownload => &QuickRow::ACHIEVEMENTS,
            QuickRow::RaSetsStatus
            | QuickRow::RaSetsSystems
            | QuickRow::RaSetsFound
            | QuickRow::RaSetsNone
            | QuickRow::RaSetsBadges => &QuickRow::ACHIEVEMENT_SETS,
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt => &QuickRow::NETWORK,
            QuickRow::RommProtocol
            | QuickRow::RommServer
            | QuickRow::RommPort
            | QuickRow::RommSelfSigned
            | QuickRow::RommPair
            | QuickRow::RommStatus
            | QuickRow::RommPairedServer
            | QuickRow::RommDisconnect => &QuickRow::ROMM,
            QuickRow::ControlsShelf
            | QuickRow::ControlsCollections
            | QuickRow::Shortcuts
            | QuickRow::ControlsInGame
            | QuickRow::PadSwap => &QuickRow::CONTROL_PAGES,
            QuickRow::Resume
            | QuickRow::UndoSave
            | QuickRow::UndoLoad
            | QuickRow::UndoReset
            | QuickRow::States
            | QuickRow::Screenshots
            | QuickRow::Guide
            | QuickRow::AchievementList
            | QuickRow::Settings
            | QuickRow::SwapCart
            | QuickRow::ExitGame => &QuickRow::PLAY,
            QuickRow::ScDoubleTap => &QuickRow::SHORTCUTS,
            QuickRow::PlayScreen | QuickRow::PlayGameplay | QuickRow::PlayControls => {
                &QuickRow::SETTINGS
            }
            r if r.game_button().is_some() => &QuickRow::CONTROLS,
            r if r.shortcut().is_some() => &QuickRow::SHORTCUTS,
            QuickRow::CollPrev | QuickRow::CollNext => &QuickRow::COLLECTION_KEYS,
            r if r.carousel_action().is_some() => &QuickRow::SHELF_KEYS,
            QuickRow::Shader
            | QuickRow::ColourCorrection
            | QuickRow::Palette
            | QuickRow::Bezel
            | QuickRow::Overlay
            | QuickRow::Scale
            | QuickRow::Aspect
            | QuickRow::Stretch
            | QuickRow::Blending => &QuickRow::PLAY_SCREEN,
            _ => &QuickRow::MAIN,
        }
    }

    pub fn parent(self) -> Option<QuickRow> {
        match self.page()[0] {
            QuickRow::ScreenGeneral => Some(QuickRow::Screen),
            QuickRow::Brightness => Some(QuickRow::ScreenGeneral),
            QuickRow::GbaShader => Some(QuickRow::ScreenGba),
            QuickRow::GbcShader => Some(QuickRow::ScreenGbc),
            QuickRow::GbShader => Some(QuickRow::ScreenGb),
            QuickRow::WsShader => Some(QuickRow::ScreenWs),
            QuickRow::LynxShader => Some(QuickRow::ScreenLynx),
            QuickRow::GgShader => Some(QuickRow::ScreenGg),
            QuickRow::NgpShader => Some(QuickRow::ScreenNgp),
            QuickRow::Tg16Shader => Some(QuickRow::ScreenTg16),
            QuickRow::NdsShader => Some(QuickRow::ScreenNds),
            QuickRow::PmShader => Some(QuickRow::ScreenPm),
            QuickRow::Pico8Shader | QuickRow::Pico8Fill => Some(QuickRow::ScreenPico8),
            QuickRow::NesShader => Some(QuickRow::ScreenNes),
            QuickRow::SnesShader => Some(QuickRow::ScreenSnes),
            QuickRow::N64Shader => Some(QuickRow::ScreenN64),
            QuickRow::SmsShader => Some(QuickRow::ScreenSms),
            QuickRow::MdShader => Some(QuickRow::ScreenMd),
            QuickRow::Sega32xShader => Some(QuickRow::ScreenSega32x),
            QuickRow::FastForward => Some(QuickRow::Game),
            // slotPlus (GKD): a system's Play page goes back to its row (see App).
            QuickRow::SysFastForward => Some(QuickRow::Game),
            QuickRow::PlayScreen => Some(QuickRow::Settings),
            QuickRow::Shader => Some(QuickRow::PlayScreen),
            QuickRow::GameUp => Some(QuickRow::ControlsInGame),
            QuickRow::ScDoubleTap => Some(QuickRow::Shortcuts),
            QuickRow::Theme => Some(QuickRow::General),
            QuickRow::Kid => Some(QuickRow::System),
            QuickRow::KidMode => Some(QuickRow::Kid),
            QuickRow::Wifi => Some(QuickRow::Online),
            QuickRow::ShelfMode => Some(QuickRow::Network),
            QuickRow::RommProtocol => Some(QuickRow::Romm),
            QuickRow::WifiPower => Some(QuickRow::Wifi),
            QuickRow::RaUsername => Some(QuickRow::Achievements),
            QuickRow::ShelfLink => Some(QuickRow::RetroShelf),
            QuickRow::ShrinkWrap => Some(QuickRow::ShelfLife),
            QuickRow::DefaultCoreGba => Some(QuickRow::DefaultCores),
            QuickRow::RaSetsStatus => Some(QuickRow::RaDownload),
            QuickRow::ControlsShelf => Some(QuickRow::Controls),
            QuickRow::ShelfPrev => Some(QuickRow::ControlsShelf),
            QuickRow::CollPrev => Some(QuickRow::ControlsCollections),
            QuickRow::ControlsCollections => Some(QuickRow::Controls),
            _ => None,
        }
    }

    pub fn parent_in_game(self) -> Option<QuickRow> {
        match self.parent() {
            Some(QuickRow::Game) => Some(QuickRow::PlayGameplay),
            Some(QuickRow::ControlsInGame) => Some(QuickRow::PlayControls),
            parent => parent,
        }
    }

    pub fn centred(self) -> bool {
        [
            &QuickRow::MAIN[..],
            &QuickRow::PLAY,
            &QuickRow::SETTINGS,
            &QuickRow::SCREEN,
            &QuickRow::ONLINE,
            &QuickRow::CONTROL_PAGES,
        ]
        .contains(&self.page())
    }

    pub fn child(self) -> Option<QuickRow> {
        match self {
            QuickRow::Screen => Some(QuickRow::SCREEN[0]),
            QuickRow::Game => Some(QuickRow::GAME[0]),
            QuickRow::Settings => Some(QuickRow::SETTINGS[0]),
            QuickRow::PlayScreen => Some(QuickRow::PLAY_SCREEN[0]),
            QuickRow::PlayGameplay => Some(QuickRow::GAME[0]),
            QuickRow::PlayControls => Some(QuickRow::CONTROLS[0]),
            QuickRow::Shortcuts => Some(QuickRow::SHORTCUTS[0]),
            QuickRow::General => Some(QuickRow::GENERAL[0]),
            QuickRow::ShelfLife => Some(QuickRow::SHELF_LIFE[0]),
            QuickRow::DefaultCores => Some(QuickRow::DEFAULT_CORES[0]),
            QuickRow::PlaySysGba
            | QuickRow::PlaySysGbav
            | QuickRow::PlaySysGbc
            | QuickRow::PlaySysGb
            | QuickRow::PlaySysWs
            | QuickRow::PlaySysLynx
            | QuickRow::PlaySysGg
            | QuickRow::PlaySysNgp
            | QuickRow::PlaySysTg16
            | QuickRow::PlaySysNes
            | QuickRow::PlaySysSnes
            | QuickRow::PlaySysN64
            | QuickRow::PlaySysSms
            | QuickRow::PlaySysMd
            | QuickRow::PlaySysSega32x
            | QuickRow::PlaySysNds
            | QuickRow::PlaySysPm
            | QuickRow::PlaySysPdGba
            | QuickRow::PlaySysPdGb
            | QuickRow::PlaySysPdGbc
            | QuickRow::PlaySysPico8 => Some(QuickRow::PLAY_SYSTEM[0]),
            QuickRow::System => Some(QuickRow::SYSTEM[0]),
            QuickRow::Online => Some(QuickRow::ONLINE[0]),
            QuickRow::Kid => Some(QuickRow::KID[0]),
            QuickRow::Network => Some(QuickRow::NETWORK[0]),
            QuickRow::Achievements => Some(QuickRow::ACHIEVEMENTS[0]),
            QuickRow::RaDownload => Some(QuickRow::ACHIEVEMENT_SETS[0]),
            QuickRow::Romm => Some(QuickRow::ROMM[0]),
            QuickRow::RetroShelf => Some(QuickRow::RETROSHELF[0]),
            QuickRow::Wifi => Some(QuickRow::WIFI[0]),
            QuickRow::Controls => Some(QuickRow::CONTROL_PAGES[0]),
            QuickRow::ControlsShelf => Some(QuickRow::SHELF_KEYS[0]),
            QuickRow::ControlsCollections => Some(QuickRow::COLLECTION_KEYS[0]),
            QuickRow::ControlsInGame => Some(QuickRow::CONTROLS[0]),
            QuickRow::ScreenGeneral => Some(QuickRow::SCREEN_GENERAL[0]),
            QuickRow::ScreenGba => Some(QuickRow::SCREEN_GBA[0]),
            QuickRow::ScreenGbc => Some(QuickRow::SCREEN_GBC[0]),
            QuickRow::ScreenGb => Some(QuickRow::SCREEN_GB[0]),
            QuickRow::ScreenWs => Some(QuickRow::SCREEN_WS[0]),
            QuickRow::ScreenLynx => Some(QuickRow::SCREEN_LYNX[0]),
            QuickRow::ScreenGg => Some(QuickRow::SCREEN_GG[0]),
            QuickRow::ScreenNgp => Some(QuickRow::SCREEN_NGP[0]),
            QuickRow::ScreenTg16 => Some(QuickRow::SCREEN_TG16[0]),
            QuickRow::ScreenNds => Some(QuickRow::SCREEN_NDS[0]),
            QuickRow::ScreenPm => Some(QuickRow::SCREEN_PM[0]),
            QuickRow::ScreenPico8 => Some(QuickRow::SCREEN_PICO8[0]),
            QuickRow::ScreenNes => Some(QuickRow::SCREEN_NES[0]),
            QuickRow::ScreenSnes => Some(QuickRow::SCREEN_SNES[0]),
            QuickRow::ScreenN64 => Some(QuickRow::SCREEN_N64[0]),
            QuickRow::ScreenSms => Some(QuickRow::SCREEN_SMS[0]),
            QuickRow::ScreenMd => Some(QuickRow::SCREEN_MD[0]),
            QuickRow::ScreenSega32x => Some(QuickRow::SCREEN_32X[0]),
            _ => None,
        }
    }

    /// slotPlus: the rows added in this version. Each gets a blue dot beside it, and so does
    /// every row on the way to one, so someone who has just updated can find what's new.
    /// Start the list again for each new version, and change `NEW_FOR` with it so the dots
    /// already cleared come back for the new list.
    pub const NEW: [QuickRow; 14] = [
        QuickRow::EditCarts,
        // 3.4: Kid Mode's volume limit and bedtime, mono sound, the cart switcher (in a
        // game, and its double tap of MENU), RetroShelf and Language.
        QuickRow::RetroShelf,
        QuickRow::Language,
        QuickRow::KidVolumeCap,
        QuickRow::KidBedtime,
        QuickRow::KidWake,
        QuickRow::Mono,
        QuickRow::SwapCart,
        QuickRow::ScDoubleTap,
        // 3.4: PICO-8's Fill, on its Screen page and in game.
        QuickRow::Pico8Fill,
        // 3.4: Match Refresh Rate (BaseOS 1.6).
        QuickRow::MatchRefresh,
        // slotPlus (GKD): the NES and SNES pages' Shader, and the Turbo shortcut.
        QuickRow::NesShader,
        QuickRow::SnesShader,
        QuickRow::ScTurbo,
    ];

    /// slotPlus: which version `NEW` is the list for. The rows whose dots have been cleared
    /// are kept on the card against it.
    pub const NEW_FOR: &'static str = "3.4";

    /// slotPlus: whether this row wears the blue dot: it's new, or it opens a page with a new
    /// row on it, and it isn't hidden or `seen` (pressed, or pointed at for a while).
    pub fn marked_new(self, hidden: &[QuickRow], seen: &[QuickRow]) -> bool {
        if hidden.contains(&self) || seen.contains(&self) {
            return false;
        }
        QuickRow::NEW.contains(&self)
            || self
                .child()
                .is_some_and(|c| c.page().iter().any(|r| r.marked_new(hidden, seen)))
    }

    /// slotPlus 3.4: whether this row is one of `alert`, or opens a page with one on it.
    pub fn alerted(self, hidden: &[QuickRow], alert: &[QuickRow]) -> bool {
        if hidden.contains(&self) {
            return false;
        }
        alert.contains(&self)
            || self
                .child()
                .is_some_and(|c| c.page().iter().any(|r| r.alerted(hidden, alert)))
    }

    pub fn shown(self, hidden: &[QuickRow]) -> Vec<QuickRow> {
        self.page()
            .iter()
            .copied()
            .filter(|r| !hidden.contains(r))
            .collect()
    }

    pub fn position(self, hidden: &[QuickRow]) -> usize {
        self.shown(hidden)
            .iter()
            .position(|r| *r == self)
            .unwrap_or(0)
    }

    /// The row's name, in the chosen language (`crate::lang`).
    pub fn label(self) -> &'static str {
        crate::lang::t(self.english())
    }

    /// The row's name in English.
    pub fn english(self) -> &'static str {
        match self {
            QuickRow::FastForward | QuickRow::SysFastForward => "Fast Forward",
            QuickRow::PlaySysGba => "Game Boy Advance",
            QuickRow::PlaySysGbav => "Game Boy Advance Video",
            QuickRow::PlaySysGbc => "Game Boy Color",
            QuickRow::PlaySysGb => "Game Boy",
            QuickRow::PlaySysWs => "WonderSwan",
            QuickRow::PlaySysLynx => "Atari Lynx",
            QuickRow::PlaySysGg => "Game Gear",
            QuickRow::PlaySysNgp => "NeoGeo Pocket",
            QuickRow::PlaySysTg16 => "TurboGrafx-16",
            QuickRow::PlaySysNes => "NES",
            QuickRow::PlaySysSnes => "SNES",
            QuickRow::PlaySysN64 => "Nintendo 64",
            QuickRow::PlaySysSms => "Master System",
            QuickRow::PlaySysMd => "Genesis",
            QuickRow::PlaySysSega32x => "32X",
            QuickRow::PlaySysNds => "Nintendo DS",
            QuickRow::PlaySysPm => "Pokémon mini",
            QuickRow::PlaySysPdGba => "PokeDaisy (GBA)",
            QuickRow::PlaySysPdGb => "PokeDaisy (GB)",
            QuickRow::PlaySysPdGbc => "PokeDaisy (GBC)",
            QuickRow::PlaySysPico8 => "PICO-8",
            QuickRow::SysRewind => "Rewind",
            QuickRow::SysRumble => "Rumble",
            QuickRow::SysLeftStick => "Left Stick as D-Pad",
            QuickRow::SysResume => "Resume",
            QuickRow::SysDefaultCore => "Default Core",
            QuickRow::FastForwardSound => "Fast Forward Sound",
            QuickRow::Screen => "Screen",
            QuickRow::Rumble => "Rumble",
            QuickRow::MatchRefresh => "Match Refresh Rate",
            QuickRow::LeftStick => "Left Stick as D-Pad",
            QuickRow::ScreenGeneral => "General",
            QuickRow::Brightness | QuickRow::PlayBrightness => "Brightness",
            QuickRow::BlueLight | QuickRow::PlayBlueLight => "Blue Light",
            QuickRow::Saturation | QuickRow::PlaySaturation => "Saturation",
            QuickRow::Contrast | QuickRow::PlayContrast => "Contrast",
            QuickRow::DateTime => "Date & Time",
            QuickRow::About => "About",
            QuickRow::GbaShader => "Shader",
            QuickRow::GbShader => "Shader",
            QuickRow::GbcShader => "Shader",
            QuickRow::GbaColourCorrection => "Color Correction",
            QuickRow::GbColourCorrection => "Color Correction",
            QuickRow::GbcColourCorrection => "Color Correction",
            QuickRow::Game => "Play",
            QuickRow::ResumeInsert => "Resume",
            QuickRow::ResumePowerOn => "Resume on Power On",
            QuickRow::Rewind => "Rewind",
            QuickRow::GbPalette => "Palette",
            QuickRow::Theme => "Theme",
            QuickRow::Wallpaper => "Wallpaper",
            QuickRow::Recents => "Recents",
            QuickRow::EditCarts => "Rename & Delete",
            QuickRow::ShelfMode => "Shelf Mode",
            QuickRow::ShowTitles => "Game Titles",
            QuickRow::CartSlot => "Cart Slot",
            QuickRow::WallpaperTint => "Wallpaper Tint",
            QuickRow::Resume => "Resume",
            QuickRow::UndoSave => "Undo Save",
            QuickRow::UndoLoad => "Undo Load",
            QuickRow::UndoReset => "Undo Reset",
            QuickRow::States => "States",
            QuickRow::Screenshots => "Screenshots",
            QuickRow::Guide => "Guide",
            QuickRow::AchievementList => "Achievements",
            QuickRow::Settings => "Settings",
            QuickRow::ExitGame => "Exit Game",
            QuickRow::General => "Look",
            QuickRow::System => "System",
            QuickRow::BatteryDisplay => "Battery Display",
            QuickRow::LidOff => "Lid Power Off",
            QuickRow::KidMode => "Mode",
            QuickRow::KidShelf => "Kid Shelf",
            QuickRow::KidAllowance => "Play Time",
            QuickRow::KidVolumeCap => "Volume Limit",
            QuickRow::KidBedtime => "Bedtime",
            QuickRow::KidWake => "Wake-Up",
            QuickRow::Mono => "Mono Sound",
            QuickRow::RetroShelf => "RetroShelf",
            QuickRow::ShelfLink => "Link Account",
            QuickRow::ShelfSend => "Send Play",
            QuickRow::ShelfStatus => "Status",
            QuickRow::ShelfUnlink => "Unlink",
            QuickRow::SwapCart => "Swap Cart",
            QuickRow::ScDoubleTap => "Double-Tap MENU",
            QuickRow::Kid => "Kid Mode",
            QuickRow::Online => "Online",
            QuickRow::ShelfLife | QuickRow::ShelfLifeSwitch => "Shelf Life",
            QuickRow::DefaultCores => "Default Cores",
            QuickRow::DefaultCoreGba => "Game Boy Advance",
            QuickRow::DefaultCoreGbav => "GBA Video",
            QuickRow::DefaultCoreGb => "Game Boy",
            QuickRow::DefaultCoreGbc => "Game Boy Color",
            QuickRow::DefaultCorePico8 => "PICO-8",
            QuickRow::ShrinkWrap => "Shrink Wrap",
            QuickRow::Dust => "Dust",
            QuickRow::Wear => "Wear",
            QuickRow::Stamps => "Beaten Stamps",
            QuickRow::MonthlySummary => "Monthly Summary",
            QuickRow::PrintMonth => "Print Last Month",
            QuickRow::CleanResets => "Clean Button Resets",
            QuickRow::CleanAllCarts => "Clean All Carts",
            QuickRow::FetchArt => "Fetch Missing Art",
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt => "Fetch Box Art",
            QuickRow::Network => "Library",
            QuickRow::Wifi | QuickRow::WifiPower => "Wi-Fi",
            QuickRow::Networks => "Network",
            QuickRow::Achievements => "RetroAchievements",
            QuickRow::RaUsername => "Username",
            QuickRow::RaPassword => "Password",
            QuickRow::RaMode => "Cheevo Mode",
            QuickRow::RaEncore => "Encore",
            QuickRow::RaDownload => "Download Achievement Sets",
            QuickRow::RaSetsStatus => "Status",
            QuickRow::RaSetsSystems => "Systems",
            QuickRow::RaSetsFound => "Sets",
            QuickRow::RaSetsNone => "No Achievements",
            QuickRow::RaSetsBadges => "Badges",
            QuickRow::CheckUpdates => "Check for Updates",
            QuickRow::Server => "Gamebit",
            QuickRow::Nickname => "Nickname",
            QuickRow::Language => "Language",
            QuickRow::Romm => "RomM",
            QuickRow::RommProtocol => "Protocol",
            QuickRow::RommServer | QuickRow::RommPairedServer => "Server",
            QuickRow::RommPort => "Port",
            QuickRow::RommSelfSigned => "Accept Self-Signed",
            QuickRow::RommPair => "Pair",
            QuickRow::RommStatus => "Status",
            QuickRow::RommDisconnect => "Disconnect",
            QuickRow::Controls => "Controls",
            QuickRow::ControlsShelf => "Shelf",
            QuickRow::ControlsCollections => "Collections",
            QuickRow::ControlsInGame => "In-Game",
            QuickRow::PadSwap => "Swap A/B and X/Y",
            QuickRow::PlayControls => "Controls",
            QuickRow::Shortcuts => "Shortcuts",
            QuickRow::GameUp
            | QuickRow::GameDown
            | QuickRow::GameLeft
            | QuickRow::GameRight
            | QuickRow::GameA
            | QuickRow::GameB
            | QuickRow::GameSelect
            | QuickRow::GameStart
            | QuickRow::GameL
            | QuickRow::GameR
            | QuickRow::GameTurboA
            | QuickRow::GameTurboB => self.game_button().map_or("", GameButton::label),
            QuickRow::ScSave
            | QuickRow::ScLoad
            | QuickRow::ScScreenshot
            | QuickRow::ScBrightUp
            | QuickRow::ScBrightDown
            | QuickRow::ScBlueDown
            | QuickRow::ScBlueUp
            | QuickRow::ScColour
            | QuickRow::ScPaletteBack
            | QuickRow::ScPaletteNext
            | QuickRow::ScShaderNext
            | QuickRow::ScShaderBack
            | QuickRow::ScFastForward
            | QuickRow::ScFastForwardToggle
            | QuickRow::ScRewind
            | QuickRow::ScSunlightUp
            | QuickRow::ScSunlightDown
            | QuickRow::ScReset
            | QuickRow::ScGuide
            | QuickRow::ScTurbo => self.shortcut().map_or("", Shortcut::label),
            QuickRow::ShelfPrev
            | QuickRow::ShelfNext
            | QuickRow::ShelfFavorite
            | QuickRow::ShelfForget
            | QuickRow::CollPrev
            | QuickRow::CollNext => self.carousel_action().map_or("", CarouselAction::label),
            QuickRow::PlayScreen => "Screen",
            QuickRow::PlayGameplay => "Gameplay",
            QuickRow::Shader => "Shader",
            QuickRow::ColourCorrection => "Color Correction",
            QuickRow::Palette => "Palette",
            QuickRow::ScreenGba => "Game Boy Advance",
            QuickRow::ScreenGbc => "Game Boy Color",
            QuickRow::ScreenGb => "Game Boy",
            QuickRow::GbBezel => "Bezel",
            QuickRow::GbcBezel => "Bezel",
            QuickRow::GbaScale
            | QuickRow::GbScale
            | QuickRow::GbcScale
            | QuickRow::WsScale
            | QuickRow::LynxScale
            | QuickRow::NgpScale
            | QuickRow::NesScale
            | QuickRow::SnesScale
            | QuickRow::N64Scale
            | QuickRow::SmsScale
            | QuickRow::MdScale
            | QuickRow::Sega32xScale
            | QuickRow::Tg16Scale
            | QuickRow::Scale => "Scale",
            QuickRow::NesAspect | QuickRow::SnesAspect | QuickRow::Aspect => "Aspect",
            QuickRow::N64Overclock => "Overclock",
            QuickRow::N64FrameSkip => "Frame Skip",
            QuickRow::GbStretch | QuickRow::GbcStretch | QuickRow::Stretch => "Stretch",
            QuickRow::GbaBlending
            | QuickRow::GbcBlending
            | QuickRow::GbBlending
            | QuickRow::Blending => "Frame Blending",
            QuickRow::GbaBezel => "Bezel",
            QuickRow::Bezel => "Bezel",
            QuickRow::ScreenWs => "WonderSwan",
            QuickRow::ScreenLynx => "Atari Lynx",
            QuickRow::WsShader => "Shader",
            QuickRow::LynxShader => "Shader",
            QuickRow::WsBezel => "Bezel",
            QuickRow::LynxBezel => "Bezel",
            QuickRow::ScreenGg => "Game Gear",
            QuickRow::GgShader => "Shader",
            QuickRow::GgBezel => "Bezel",
            QuickRow::ScreenNgp => "NeoGeo Pocket",
            QuickRow::NgpShader => "Shader",
            QuickRow::NgpBezel => "Bezel",
            QuickRow::ScreenTg16 => "TurboGrafx-16",
            QuickRow::Tg16Shader => "Shader",
            QuickRow::Tg16Bezel => "Bezel",
            QuickRow::ScreenNds => "Nintendo DS",
            QuickRow::NdsShader => "Shader",
            QuickRow::NdsBezel => "Bezel",
            QuickRow::ScreenPm => "Pokémon mini",
            QuickRow::PmShader => "Shader",
            QuickRow::PmBezel => "Bezel",
            QuickRow::PmFullScreen => "Full Screen",
            QuickRow::ScreenPico8 => "PICO-8",
            QuickRow::ScreenNes => "NES",
            QuickRow::ScreenSnes => "SNES",
            QuickRow::ScreenN64 => "Nintendo 64",
            QuickRow::ScreenSms => "Master System",
            QuickRow::ScreenMd => "Genesis",
            QuickRow::ScreenSega32x => "32X",
            QuickRow::Pico8Shader => "Shader",
            QuickRow::NesShader
            | QuickRow::SnesShader
            | QuickRow::N64Shader
            | QuickRow::SmsShader
            | QuickRow::MdShader
            | QuickRow::Sega32xShader => "Shader",
            QuickRow::Pico8Fill => "Fill",
            QuickRow::GbaOverlay
            | QuickRow::GbOverlay
            | QuickRow::GbcOverlay
            | QuickRow::Overlay => "Overlay",
        }
    }

    pub fn opens(self) -> bool {
        #[cfg(feature = "nds")]
        if self == QuickRow::FetchBoxArt {
            return true;
        }
        matches!(
            self,
            QuickRow::DateTime
                | QuickRow::FetchArt
                | QuickRow::About
                | QuickRow::Screen
                | QuickRow::Game
                | QuickRow::Resume
                | QuickRow::UndoSave
                | QuickRow::UndoLoad
                | QuickRow::UndoReset
                | QuickRow::States
                | QuickRow::Screenshots
                | QuickRow::Guide
                | QuickRow::AchievementList
                | QuickRow::Settings
                | QuickRow::ExitGame
                | QuickRow::PlayScreen
                | QuickRow::PlayGameplay
                | QuickRow::General
                | QuickRow::ShelfLife
                | QuickRow::DefaultCores
                | QuickRow::PlaySysGba
                | QuickRow::PlaySysGbav
                | QuickRow::PlaySysGbc
                | QuickRow::PlaySysGb
                | QuickRow::PlaySysWs
                | QuickRow::PlaySysLynx
                | QuickRow::PlaySysGg
                | QuickRow::PlaySysNgp
                | QuickRow::PlaySysTg16
                | QuickRow::PlaySysNes
                | QuickRow::PlaySysSnes
                | QuickRow::PlaySysN64
                | QuickRow::PlaySysSms
                | QuickRow::PlaySysMd
                | QuickRow::PlaySysSega32x
                | QuickRow::PlaySysNds
                | QuickRow::PlaySysPm
                | QuickRow::PlaySysPdGba
                | QuickRow::PlaySysPdGb
                | QuickRow::PlaySysPdGbc
                | QuickRow::PlaySysPico8
                | QuickRow::CleanAllCarts
                | QuickRow::System
                | QuickRow::Online
                | QuickRow::Kid
                | QuickRow::Controls
                | QuickRow::ControlsShelf
                | QuickRow::ControlsCollections
                | QuickRow::ControlsInGame
                | QuickRow::PlayControls
                | QuickRow::Shortcuts
                | QuickRow::ScreenGba
                | QuickRow::ScreenGbc
                | QuickRow::ScreenGb
                | QuickRow::ScreenWs
                | QuickRow::ScreenLynx
                | QuickRow::ScreenGg
                | QuickRow::ScreenNgp
                | QuickRow::ScreenTg16
                | QuickRow::ScreenNds
                | QuickRow::ScreenPm
                | QuickRow::ScreenPico8
                | QuickRow::ScreenNes
                | QuickRow::ScreenSnes
                | QuickRow::ScreenN64
                | QuickRow::ScreenSms
                | QuickRow::ScreenMd
                | QuickRow::ScreenSega32x
                | QuickRow::ScreenGeneral
                | QuickRow::Network
                | QuickRow::Wifi
                | QuickRow::Networks
                | QuickRow::CheckUpdates
                | QuickRow::Server
                | QuickRow::Achievements
                | QuickRow::RaUsername
                | QuickRow::RaPassword
                | QuickRow::RaDownload
                | QuickRow::Romm
                | QuickRow::Nickname
                | QuickRow::RommServer
                | QuickRow::RommPort
                | QuickRow::RommPair
                | QuickRow::RommDisconnect
                | QuickRow::RetroShelf
                | QuickRow::ShelfLink
                | QuickRow::ShelfUnlink
        )
    }

    pub fn game_button(self) -> Option<GameButton> {
        Some(match self {
            QuickRow::GameUp => GameButton::Up,
            QuickRow::GameDown => GameButton::Down,
            QuickRow::GameLeft => GameButton::Left,
            QuickRow::GameRight => GameButton::Right,
            QuickRow::GameA => GameButton::A,
            QuickRow::GameB => GameButton::B,
            QuickRow::GameSelect => GameButton::Select,
            QuickRow::GameStart => GameButton::Start,
            QuickRow::GameL => GameButton::L,
            QuickRow::GameR => GameButton::R,
            QuickRow::GameTurboA => GameButton::TurboA,
            QuickRow::GameTurboB => GameButton::TurboB,
            _ => return None,
        })
    }

    pub fn shortcut(self) -> Option<Shortcut> {
        Some(match self {
            QuickRow::ScSave => Shortcut::SaveState,
            QuickRow::ScLoad => Shortcut::LoadState,
            QuickRow::ScScreenshot => Shortcut::Screenshot,
            QuickRow::ScBrightUp => Shortcut::BrightnessUp,
            QuickRow::ScBrightDown => Shortcut::BrightnessDown,
            QuickRow::ScBlueDown => Shortcut::BlueLightDown,
            QuickRow::ScBlueUp => Shortcut::BlueLightUp,
            QuickRow::ScColour => Shortcut::ColorCorrection,
            QuickRow::ScPaletteBack => Shortcut::PaletteBack,
            QuickRow::ScPaletteNext => Shortcut::PaletteNext,
            QuickRow::ScShaderNext => Shortcut::ShaderNext,
            QuickRow::ScShaderBack => Shortcut::ShaderBack,
            QuickRow::ScFastForward => Shortcut::FastForward,
            QuickRow::ScFastForwardToggle => Shortcut::FastForwardToggle,
            QuickRow::ScRewind => Shortcut::Rewind,
            QuickRow::ScSunlightUp => Shortcut::SunlightUp,
            QuickRow::ScSunlightDown => Shortcut::SunlightDown,
            QuickRow::ScReset => Shortcut::Reset,
            QuickRow::ScGuide => Shortcut::Guide,
            QuickRow::ScTurbo => Shortcut::Turbo,
            _ => return None,
        })
    }

    pub fn carousel_action(self) -> Option<CarouselAction> {
        Some(match self {
            QuickRow::ShelfPrev => CarouselAction::PreviousShelf,
            QuickRow::ShelfNext => CarouselAction::NextShelf,
            QuickRow::ShelfFavorite => CarouselAction::Favorite,
            QuickRow::ShelfForget => CarouselAction::ForgetRecent,
            QuickRow::CollPrev => CarouselAction::PreviousCollection,
            QuickRow::CollNext => CarouselAction::NextCollection,
            _ => return None,
        })
    }

    pub fn binds(self) -> bool {
        self.game_button().is_some()
            || self.shortcut().is_some()
            || self.carousel_action().is_some()
    }

    pub fn up(self, hidden: &[QuickRow]) -> QuickRow {
        let rows = self.shown(hidden);
        rows[(self.position(hidden) + rows.len() - 1) % rows.len()]
    }

    pub fn down(self, hidden: &[QuickRow]) -> QuickRow {
        let rows = self.shown(hidden);
        rows[(self.position(hidden) + 1) % rows.len()]
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum QuickValue {
    /// slotPlus 3.4: Rumble's strengths (BaseOS 1.6's pulsed motor).
    RumbleLow,
    RumbleMedium,
    RumbleHigh,
    Speed1_5,
    Speed2,
    Speed3,
    Speed4,
    Speed6,
    On,
    Off,
    Lcd3x,
    Grid,
    Dot,
    Simpletex,
    Shimmerless,
    Dark,
    Light,
    Show,
    Hide,
    Low,
    Medium,
    High,
    Transparent,
    /// slotPlus (GKD): the NES and SNES TV looks.
    Scanlines,
    Crt,
    CurvedCrt,
    Min1,
    Min3,
    Min5,
    Min10,
    Min15,
    Min30,
    Level0,
    Level1,
    Level2,
    Level3,
    Level4,
    Level5,
    Level6,
    Level7,
    Level8,
    Level9,
    SlotDefault,
    SlotBespoke,
    Level10,
    Level11,
    Level12,
    Level13,
    Level14,
    Level15,
    SpFrame,
    Integer,
    /// The GKD's GBA: Integer one whole size larger. Its "+" is drawn cyan.
    IntegerPlus,
    Fit,
    Classic,
    FullScreen,
    /// slotPlus (GKD): the NES Aspect row's two choices.
    Uncorrected,
    FourByThree,
    Mix,
    Ghosting,
    Https,
    Http,
    All,
    Collections,
    OneShelf,
    Shelves,
    Both,
    Icon,
    Percentage,
    Min45,
    Min60,
    Min90,
    Min120,
    /// slotPlus: what the clean button takes off a cart.
    WearOnly,
    DustOnly,
    Disabled,
    /// slotPlus 3.1: Fast Forward with its sound on.
    Speed1_5Sound,
    Speed2Sound,
    Speed3Sound,
    Speed4Sound,
    Speed6Sound,
    /// slotPlus 3.1: when Resume picks up a game: a cart going in, the handheld starting up.
    Insert,
    PowerOn,
    /// slotPlus Core: a system's two looks, sharp pixels or its original screen's.
    Clean,
    Retro,
    /// slotPlus 3.3: a system's default core (Play → Default Cores).
    CoreMgba,
    CoreArmgba,
    CoreGpsp,
    CoreGambatte,
    CoreFake08,
    CorePico8,
    /// slotPlus (GKD): the SNES's two cores, for its Default Core.
    CoreSnes9x,
    CoreSnes9x2010,
    /// slotPlus (GKD): arqSNES, and the Master System's two.
    CoreArqSnes,
    CorePicoDrive,
    CoreGearsystem,
    /// slotPlus (GKD): N64 Frame Skip's Auto.
    Auto,
    /// slotPlus 3.4: the loudest a locked Kid Mode lets the volume go.
    Cap80,
    Cap70,
    Cap60,
    Cap50,
    /// slotPlus 3.4: what a double tap of MENU opens in a game.
    TapSwitcher,
    TapStates,
    /// slotPlus 3.4: Kid Mode's bedtime and wake-up, in 15-minute steps, on a 12- and a
    /// 24-hour clock (`QuickValue::clock`).
    Clock12At1800,
    Clock24At1800,
    Clock12At1815,
    Clock24At1815,
    Clock12At1830,
    Clock24At1830,
    Clock12At1845,
    Clock24At1845,
    Clock12At1900,
    Clock24At1900,
    Clock12At1915,
    Clock24At1915,
    Clock12At1930,
    Clock24At1930,
    Clock12At1945,
    Clock24At1945,
    Clock12At2000,
    Clock24At2000,
    Clock12At2015,
    Clock24At2015,
    Clock12At2030,
    Clock24At2030,
    Clock12At2045,
    Clock24At2045,
    Clock12At2100,
    Clock24At2100,
    Clock12At2115,
    Clock24At2115,
    Clock12At2130,
    Clock24At2130,
    Clock12At2145,
    Clock24At2145,
    Clock12At2200,
    Clock24At2200,
    Clock12At2215,
    Clock24At2215,
    Clock12At2230,
    Clock24At2230,
    Clock12At2245,
    Clock24At2245,
    Clock12At2300,
    Clock24At2300,
    Clock12At0500,
    Clock24At0500,
    Clock12At0515,
    Clock24At0515,
    Clock12At0530,
    Clock24At0530,
    Clock12At0545,
    Clock24At0545,
    Clock12At0600,
    Clock24At0600,
    Clock12At0615,
    Clock24At0615,
    Clock12At0630,
    Clock24At0630,
    Clock12At0645,
    Clock24At0645,
    Clock12At0700,
    Clock24At0700,
    Clock12At0715,
    Clock24At0715,
    Clock12At0730,
    Clock24At0730,
    Clock12At0745,
    Clock24At0745,
    Clock12At0800,
    Clock24At0800,
    Clock12At0815,
    Clock24At0815,
    Clock12At0830,
    Clock24At0830,
    Clock12At0845,
    Clock24At0845,
    Clock12At0900,
    Clock24At0900,
    Clock12At0915,
    Clock24At0915,
    Clock12At0930,
    Clock24At0930,
    Clock12At0945,
    Clock24At0945,
    Clock12At1000,
    Clock24At1000,
}

impl QuickValue {
    pub const ALL: [QuickValue; 187] = [
        QuickValue::RumbleLow,
        QuickValue::RumbleMedium,
        QuickValue::RumbleHigh,
        QuickValue::Speed1_5,
        QuickValue::Speed2,
        QuickValue::Speed3,
        QuickValue::Speed4,
        QuickValue::Speed6,
        QuickValue::On,
        QuickValue::Off,
        QuickValue::Lcd3x,
        QuickValue::Grid,
        QuickValue::Dot,
        QuickValue::Simpletex,
        QuickValue::Shimmerless,
        QuickValue::Dark,
        QuickValue::Light,
        QuickValue::Show,
        QuickValue::Hide,
        QuickValue::Low,
        QuickValue::Medium,
        QuickValue::High,
        QuickValue::Transparent,
        QuickValue::Scanlines,
        QuickValue::Crt,
        QuickValue::CurvedCrt,
        QuickValue::Min1,
        QuickValue::Min3,
        QuickValue::Min5,
        QuickValue::Min10,
        QuickValue::Min15,
        QuickValue::Min30,
        QuickValue::Level0,
        QuickValue::Level1,
        QuickValue::Level2,
        QuickValue::Level3,
        QuickValue::Level4,
        QuickValue::Level5,
        QuickValue::Level6,
        QuickValue::Level7,
        QuickValue::Level8,
        QuickValue::Level9,
        QuickValue::SlotDefault,
        QuickValue::SlotBespoke,
        QuickValue::Level10,
        QuickValue::Level11,
        QuickValue::Level12,
        QuickValue::Level13,
        QuickValue::Level14,
        QuickValue::Level15,
        QuickValue::SpFrame,
        QuickValue::Integer,
        QuickValue::IntegerPlus,
        QuickValue::Fit,
        QuickValue::Classic,
        QuickValue::FullScreen,
        QuickValue::Uncorrected,
        QuickValue::FourByThree,
        QuickValue::Mix,
        QuickValue::Ghosting,
        QuickValue::Https,
        QuickValue::Http,
        QuickValue::All,
        QuickValue::Collections,
        QuickValue::OneShelf,
        QuickValue::Shelves,
        QuickValue::Both,
        QuickValue::Icon,
        QuickValue::Percentage,
        QuickValue::Min45,
        QuickValue::Min60,
        QuickValue::Min90,
        QuickValue::Min120,
        QuickValue::WearOnly,
        QuickValue::DustOnly,
        QuickValue::Disabled,
        QuickValue::Speed1_5Sound,
        QuickValue::Speed2Sound,
        QuickValue::Speed3Sound,
        QuickValue::Speed4Sound,
        QuickValue::Speed6Sound,
        QuickValue::Insert,
        QuickValue::PowerOn,
        QuickValue::Clean,
        QuickValue::Retro,
        QuickValue::CoreMgba,
        QuickValue::CoreArmgba,
        QuickValue::CoreGpsp,
        QuickValue::CoreGambatte,
        QuickValue::CoreFake08,
        QuickValue::CorePico8,
        QuickValue::CoreSnes9x,
        QuickValue::CoreSnes9x2010,
        QuickValue::CoreArqSnes,
        QuickValue::CorePicoDrive,
        QuickValue::CoreGearsystem,
        QuickValue::Auto,
        QuickValue::Cap80,
        QuickValue::Cap70,
        QuickValue::Cap60,
        QuickValue::Cap50,
        QuickValue::TapSwitcher,
        QuickValue::TapStates,
        QuickValue::Clock12At1800,
        QuickValue::Clock24At1800,
        QuickValue::Clock12At1815,
        QuickValue::Clock24At1815,
        QuickValue::Clock12At1830,
        QuickValue::Clock24At1830,
        QuickValue::Clock12At1845,
        QuickValue::Clock24At1845,
        QuickValue::Clock12At1900,
        QuickValue::Clock24At1900,
        QuickValue::Clock12At1915,
        QuickValue::Clock24At1915,
        QuickValue::Clock12At1930,
        QuickValue::Clock24At1930,
        QuickValue::Clock12At1945,
        QuickValue::Clock24At1945,
        QuickValue::Clock12At2000,
        QuickValue::Clock24At2000,
        QuickValue::Clock12At2015,
        QuickValue::Clock24At2015,
        QuickValue::Clock12At2030,
        QuickValue::Clock24At2030,
        QuickValue::Clock12At2045,
        QuickValue::Clock24At2045,
        QuickValue::Clock12At2100,
        QuickValue::Clock24At2100,
        QuickValue::Clock12At2115,
        QuickValue::Clock24At2115,
        QuickValue::Clock12At2130,
        QuickValue::Clock24At2130,
        QuickValue::Clock12At2145,
        QuickValue::Clock24At2145,
        QuickValue::Clock12At2200,
        QuickValue::Clock24At2200,
        QuickValue::Clock12At2215,
        QuickValue::Clock24At2215,
        QuickValue::Clock12At2230,
        QuickValue::Clock24At2230,
        QuickValue::Clock12At2245,
        QuickValue::Clock24At2245,
        QuickValue::Clock12At2300,
        QuickValue::Clock24At2300,
        QuickValue::Clock12At0500,
        QuickValue::Clock24At0500,
        QuickValue::Clock12At0515,
        QuickValue::Clock24At0515,
        QuickValue::Clock12At0530,
        QuickValue::Clock24At0530,
        QuickValue::Clock12At0545,
        QuickValue::Clock24At0545,
        QuickValue::Clock12At0600,
        QuickValue::Clock24At0600,
        QuickValue::Clock12At0615,
        QuickValue::Clock24At0615,
        QuickValue::Clock12At0630,
        QuickValue::Clock24At0630,
        QuickValue::Clock12At0645,
        QuickValue::Clock24At0645,
        QuickValue::Clock12At0700,
        QuickValue::Clock24At0700,
        QuickValue::Clock12At0715,
        QuickValue::Clock24At0715,
        QuickValue::Clock12At0730,
        QuickValue::Clock24At0730,
        QuickValue::Clock12At0745,
        QuickValue::Clock24At0745,
        QuickValue::Clock12At0800,
        QuickValue::Clock24At0800,
        QuickValue::Clock12At0815,
        QuickValue::Clock24At0815,
        QuickValue::Clock12At0830,
        QuickValue::Clock24At0830,
        QuickValue::Clock12At0845,
        QuickValue::Clock24At0845,
        QuickValue::Clock12At0900,
        QuickValue::Clock24At0900,
        QuickValue::Clock12At0915,
        QuickValue::Clock24At0915,
        QuickValue::Clock12At0930,
        QuickValue::Clock24At0930,
        QuickValue::Clock12At0945,
        QuickValue::Clock24At0945,
        QuickValue::Clock12At1000,
        QuickValue::Clock24At1000,
    ];

    /// slotPlus 3.4: Kid Mode's volume limit.
    pub const VOLUME_CAP: [QuickValue; 5] = [
        QuickValue::Off,
        QuickValue::Cap80,
        QuickValue::Cap70,
        QuickValue::Cap60,
        QuickValue::Cap50,
    ];

    /// slotPlus 3.4: the bedtimes Kid Mode offers (after Off), and the wake-up times, in
    /// minutes after midnight.
    pub const BEDTIMES: [u16; 21] = [
        1080, 1095, 1110, 1125, 1140, 1155, 1170, 1185, 1200, 1215, 1230, 1245, 1260, 1275, 1290,
        1305, 1320, 1335, 1350, 1365, 1380,
    ];
    pub const WAKE_TIMES: [u16; 21] = [
        300, 315, 330, 345, 360, 375, 390, 405, 420, 435, 450, 465, 480, 495, 510, 525, 540, 555,
        570, 585, 600,
    ];

    /// slotPlus 3.4: a time of day as a value, on the clock the handheld shows.
    pub fn clock(minutes: u16, h24: bool) -> Option<QuickValue> {
        Some(match (minutes, h24) {
            (1080, false) => QuickValue::Clock12At1800,
            (1080, true) => QuickValue::Clock24At1800,
            (1095, false) => QuickValue::Clock12At1815,
            (1095, true) => QuickValue::Clock24At1815,
            (1110, false) => QuickValue::Clock12At1830,
            (1110, true) => QuickValue::Clock24At1830,
            (1125, false) => QuickValue::Clock12At1845,
            (1125, true) => QuickValue::Clock24At1845,
            (1140, false) => QuickValue::Clock12At1900,
            (1140, true) => QuickValue::Clock24At1900,
            (1155, false) => QuickValue::Clock12At1915,
            (1155, true) => QuickValue::Clock24At1915,
            (1170, false) => QuickValue::Clock12At1930,
            (1170, true) => QuickValue::Clock24At1930,
            (1185, false) => QuickValue::Clock12At1945,
            (1185, true) => QuickValue::Clock24At1945,
            (1200, false) => QuickValue::Clock12At2000,
            (1200, true) => QuickValue::Clock24At2000,
            (1215, false) => QuickValue::Clock12At2015,
            (1215, true) => QuickValue::Clock24At2015,
            (1230, false) => QuickValue::Clock12At2030,
            (1230, true) => QuickValue::Clock24At2030,
            (1245, false) => QuickValue::Clock12At2045,
            (1245, true) => QuickValue::Clock24At2045,
            (1260, false) => QuickValue::Clock12At2100,
            (1260, true) => QuickValue::Clock24At2100,
            (1275, false) => QuickValue::Clock12At2115,
            (1275, true) => QuickValue::Clock24At2115,
            (1290, false) => QuickValue::Clock12At2130,
            (1290, true) => QuickValue::Clock24At2130,
            (1305, false) => QuickValue::Clock12At2145,
            (1305, true) => QuickValue::Clock24At2145,
            (1320, false) => QuickValue::Clock12At2200,
            (1320, true) => QuickValue::Clock24At2200,
            (1335, false) => QuickValue::Clock12At2215,
            (1335, true) => QuickValue::Clock24At2215,
            (1350, false) => QuickValue::Clock12At2230,
            (1350, true) => QuickValue::Clock24At2230,
            (1365, false) => QuickValue::Clock12At2245,
            (1365, true) => QuickValue::Clock24At2245,
            (1380, false) => QuickValue::Clock12At2300,
            (1380, true) => QuickValue::Clock24At2300,
            (300, false) => QuickValue::Clock12At0500,
            (300, true) => QuickValue::Clock24At0500,
            (315, false) => QuickValue::Clock12At0515,
            (315, true) => QuickValue::Clock24At0515,
            (330, false) => QuickValue::Clock12At0530,
            (330, true) => QuickValue::Clock24At0530,
            (345, false) => QuickValue::Clock12At0545,
            (345, true) => QuickValue::Clock24At0545,
            (360, false) => QuickValue::Clock12At0600,
            (360, true) => QuickValue::Clock24At0600,
            (375, false) => QuickValue::Clock12At0615,
            (375, true) => QuickValue::Clock24At0615,
            (390, false) => QuickValue::Clock12At0630,
            (390, true) => QuickValue::Clock24At0630,
            (405, false) => QuickValue::Clock12At0645,
            (405, true) => QuickValue::Clock24At0645,
            (420, false) => QuickValue::Clock12At0700,
            (420, true) => QuickValue::Clock24At0700,
            (435, false) => QuickValue::Clock12At0715,
            (435, true) => QuickValue::Clock24At0715,
            (450, false) => QuickValue::Clock12At0730,
            (450, true) => QuickValue::Clock24At0730,
            (465, false) => QuickValue::Clock12At0745,
            (465, true) => QuickValue::Clock24At0745,
            (480, false) => QuickValue::Clock12At0800,
            (480, true) => QuickValue::Clock24At0800,
            (495, false) => QuickValue::Clock12At0815,
            (495, true) => QuickValue::Clock24At0815,
            (510, false) => QuickValue::Clock12At0830,
            (510, true) => QuickValue::Clock24At0830,
            (525, false) => QuickValue::Clock12At0845,
            (525, true) => QuickValue::Clock24At0845,
            (540, false) => QuickValue::Clock12At0900,
            (540, true) => QuickValue::Clock24At0900,
            (555, false) => QuickValue::Clock12At0915,
            (555, true) => QuickValue::Clock24At0915,
            (570, false) => QuickValue::Clock12At0930,
            (570, true) => QuickValue::Clock24At0930,
            (585, false) => QuickValue::Clock12At0945,
            (585, true) => QuickValue::Clock24At0945,
            (600, false) => QuickValue::Clock12At1000,
            (600, true) => QuickValue::Clock24At1000,
            _ => return None,
        })
    }

    /// slotPlus 3.4: a volume limit's percent.
    pub fn cap(self) -> Option<u8> {
        Some(match self {
            QuickValue::Cap80 => 80,
            QuickValue::Cap70 => 70,
            QuickValue::Cap60 => 60,
            QuickValue::Cap50 => 50,
            _ => return None,
        })
    }

    /// slotPlus: a day's play in a locked Kid Mode.
    pub const ALLOWANCE: [QuickValue; 7] = [
        QuickValue::Off,
        QuickValue::Min15,
        QuickValue::Min30,
        QuickValue::Min45,
        QuickValue::Min60,
        QuickValue::Min90,
        QuickValue::Min120,
    ];

    pub const LEVELS: [QuickValue; 16] = [
        QuickValue::Level0,
        QuickValue::Level1,
        QuickValue::Level2,
        QuickValue::Level3,
        QuickValue::Level4,
        QuickValue::Level5,
        QuickValue::Level6,
        QuickValue::Level7,
        QuickValue::Level8,
        QuickValue::Level9,
        QuickValue::Level10,
        QuickValue::Level11,
        QuickValue::Level12,
        QuickValue::Level13,
        QuickValue::Level14,
        QuickValue::Level15,
    ];

    pub const LID_OFF: [QuickValue; 6] = [
        QuickValue::Min1,
        QuickValue::Min3,
        QuickValue::Min5,
        QuickValue::Min10,
        QuickValue::Min15,
        QuickValue::Min30,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// slotPlus 3.3: a core as a Default Cores value.
    pub fn core(core: slot_store::Core) -> Option<QuickValue> {
        use slot_store::Core;
        Some(match core {
            Core::Mgba => QuickValue::CoreMgba,
            Core::Armgba => QuickValue::CoreArmgba,
            Core::Gpsp => QuickValue::CoreGpsp,
            Core::Gambatte => QuickValue::CoreGambatte,
            Core::Fake08 => QuickValue::CoreFake08,
            Core::Pico8 => QuickValue::CorePico8,
            Core::Snes9x => QuickValue::CoreSnes9x,
            Core::Snes9x2010 => QuickValue::CoreSnes9x2010,
            Core::ArqSnes => QuickValue::CoreArqSnes,
            Core::PicoDrive => QuickValue::CorePicoDrive,
            Core::Gearsystem => QuickValue::CoreGearsystem,
            _ => return None,
        })
    }

    /// The value, in the chosen language (`crate::lang`).
    pub fn text(self) -> &'static str {
        crate::lang::t(self.english())
    }

    /// The value in English.
    pub fn english(self) -> &'static str {
        match self {
            QuickValue::Speed1_5 => "1.5×",
            QuickValue::Speed2 => "2×",
            QuickValue::Speed3 => "3×",
            QuickValue::Speed4 => "4×",
            QuickValue::Speed6 => "6×",
            QuickValue::On => "On",
            QuickValue::Auto => "Auto",
            QuickValue::RumbleLow => "Low",
            QuickValue::RumbleMedium => "Medium",
            QuickValue::RumbleHigh => "High",
            QuickValue::Off => "Off",
            QuickValue::Speed1_5Sound => "1.5× Sound",
            QuickValue::Speed2Sound => "2× Sound",
            QuickValue::Speed3Sound => "3× Sound",
            QuickValue::Speed4Sound => "4× Sound",
            QuickValue::Speed6Sound => "6× Sound",
            QuickValue::Insert => "Insert",
            QuickValue::PowerOn => "Power On",
            QuickValue::Clean => "Clean",
            QuickValue::Retro => "Retro",
            QuickValue::CoreMgba => "mGBA",
            QuickValue::CoreArmgba => "armGBA",
            QuickValue::CoreGpsp => "gpSP",
            QuickValue::CoreGambatte => "Gambatte",
            QuickValue::CoreFake08 => "fake-08",
            QuickValue::CorePico8 => "PICO-8",
            QuickValue::CoreSnes9x => "Snes9x",
            QuickValue::CoreSnes9x2010 => "Snes9x 2010",
            QuickValue::CoreArqSnes => "arqSNES",
            QuickValue::CorePicoDrive => "PicoDrive",
            QuickValue::CoreGearsystem => "Gearsystem",
            QuickValue::Cap80 => "80%",
            QuickValue::Cap70 => "70%",
            QuickValue::Cap60 => "60%",
            QuickValue::Cap50 => "50%",
            QuickValue::TapSwitcher => "Cart Switcher",
            QuickValue::TapStates => "States",
            QuickValue::Clock12At1800 => "6:00 PM",
            QuickValue::Clock24At1800 => "18:00",
            QuickValue::Clock12At1815 => "6:15 PM",
            QuickValue::Clock24At1815 => "18:15",
            QuickValue::Clock12At1830 => "6:30 PM",
            QuickValue::Clock24At1830 => "18:30",
            QuickValue::Clock12At1845 => "6:45 PM",
            QuickValue::Clock24At1845 => "18:45",
            QuickValue::Clock12At1900 => "7:00 PM",
            QuickValue::Clock24At1900 => "19:00",
            QuickValue::Clock12At1915 => "7:15 PM",
            QuickValue::Clock24At1915 => "19:15",
            QuickValue::Clock12At1930 => "7:30 PM",
            QuickValue::Clock24At1930 => "19:30",
            QuickValue::Clock12At1945 => "7:45 PM",
            QuickValue::Clock24At1945 => "19:45",
            QuickValue::Clock12At2000 => "8:00 PM",
            QuickValue::Clock24At2000 => "20:00",
            QuickValue::Clock12At2015 => "8:15 PM",
            QuickValue::Clock24At2015 => "20:15",
            QuickValue::Clock12At2030 => "8:30 PM",
            QuickValue::Clock24At2030 => "20:30",
            QuickValue::Clock12At2045 => "8:45 PM",
            QuickValue::Clock24At2045 => "20:45",
            QuickValue::Clock12At2100 => "9:00 PM",
            QuickValue::Clock24At2100 => "21:00",
            QuickValue::Clock12At2115 => "9:15 PM",
            QuickValue::Clock24At2115 => "21:15",
            QuickValue::Clock12At2130 => "9:30 PM",
            QuickValue::Clock24At2130 => "21:30",
            QuickValue::Clock12At2145 => "9:45 PM",
            QuickValue::Clock24At2145 => "21:45",
            QuickValue::Clock12At2200 => "10:00 PM",
            QuickValue::Clock24At2200 => "22:00",
            QuickValue::Clock12At2215 => "10:15 PM",
            QuickValue::Clock24At2215 => "22:15",
            QuickValue::Clock12At2230 => "10:30 PM",
            QuickValue::Clock24At2230 => "22:30",
            QuickValue::Clock12At2245 => "10:45 PM",
            QuickValue::Clock24At2245 => "22:45",
            QuickValue::Clock12At2300 => "11:00 PM",
            QuickValue::Clock24At2300 => "23:00",
            QuickValue::Clock12At0500 => "5:00 AM",
            QuickValue::Clock24At0500 => "05:00",
            QuickValue::Clock12At0515 => "5:15 AM",
            QuickValue::Clock24At0515 => "05:15",
            QuickValue::Clock12At0530 => "5:30 AM",
            QuickValue::Clock24At0530 => "05:30",
            QuickValue::Clock12At0545 => "5:45 AM",
            QuickValue::Clock24At0545 => "05:45",
            QuickValue::Clock12At0600 => "6:00 AM",
            QuickValue::Clock24At0600 => "06:00",
            QuickValue::Clock12At0615 => "6:15 AM",
            QuickValue::Clock24At0615 => "06:15",
            QuickValue::Clock12At0630 => "6:30 AM",
            QuickValue::Clock24At0630 => "06:30",
            QuickValue::Clock12At0645 => "6:45 AM",
            QuickValue::Clock24At0645 => "06:45",
            QuickValue::Clock12At0700 => "7:00 AM",
            QuickValue::Clock24At0700 => "07:00",
            QuickValue::Clock12At0715 => "7:15 AM",
            QuickValue::Clock24At0715 => "07:15",
            QuickValue::Clock12At0730 => "7:30 AM",
            QuickValue::Clock24At0730 => "07:30",
            QuickValue::Clock12At0745 => "7:45 AM",
            QuickValue::Clock24At0745 => "07:45",
            QuickValue::Clock12At0800 => "8:00 AM",
            QuickValue::Clock24At0800 => "08:00",
            QuickValue::Clock12At0815 => "8:15 AM",
            QuickValue::Clock24At0815 => "08:15",
            QuickValue::Clock12At0830 => "8:30 AM",
            QuickValue::Clock24At0830 => "08:30",
            QuickValue::Clock12At0845 => "8:45 AM",
            QuickValue::Clock24At0845 => "08:45",
            QuickValue::Clock12At0900 => "9:00 AM",
            QuickValue::Clock24At0900 => "09:00",
            QuickValue::Clock12At0915 => "9:15 AM",
            QuickValue::Clock24At0915 => "09:15",
            QuickValue::Clock12At0930 => "9:30 AM",
            QuickValue::Clock24At0930 => "09:30",
            QuickValue::Clock12At0945 => "9:45 AM",
            QuickValue::Clock24At0945 => "09:45",
            QuickValue::Clock12At1000 => "10:00 AM",
            QuickValue::Clock24At1000 => "10:00",
            QuickValue::Lcd3x => "LCD",
            QuickValue::Grid => "Grid",
            QuickValue::Dot => "Dot",
            QuickValue::Simpletex => "Simpletex",
            QuickValue::Shimmerless => "Shimmerless",
            QuickValue::Transparent => "Transparent",
            QuickValue::Scanlines => "Scanlines",
            QuickValue::Crt => "CRT",
            QuickValue::CurvedCrt => "Curved CRT",
            QuickValue::Dark => "Dark",
            QuickValue::Light => "Light",
            QuickValue::Show => "Show",
            QuickValue::Hide => "Hide",
            QuickValue::All => "All",
            QuickValue::Collections => "Collections",
            QuickValue::OneShelf => "One Shelf",
            QuickValue::Shelves => "Shelves",
            QuickValue::Both => "Both",
            QuickValue::Icon => "Icon",
            QuickValue::Percentage => "Percentage",
            QuickValue::Low => "25%",
            QuickValue::Medium => "45%",
            QuickValue::High => "65%",
            QuickValue::Min1 => "1 min",
            QuickValue::Min3 => "3 min",
            QuickValue::Min5 => "5 min",
            QuickValue::Min10 => "10 min",
            QuickValue::Min15 => "15 min",
            QuickValue::Min30 => "30 min",
            QuickValue::Min45 => "45 min",
            QuickValue::Min60 => "1 hour",
            QuickValue::Min90 => "1.5 hours",
            QuickValue::Min120 => "2 hours",
            QuickValue::WearOnly => "Wear",
            QuickValue::DustOnly => "Dust",
            QuickValue::Disabled => "Disabled",
            QuickValue::Level0 => "0",
            QuickValue::Level1 => "1",
            QuickValue::Level2 => "2",
            QuickValue::Level3 => "3",
            QuickValue::Level4 => "4",
            QuickValue::Level5 => "5",
            QuickValue::Level6 => "6",
            QuickValue::Level7 => "7",
            QuickValue::Level8 => "8",
            QuickValue::Level9 => "9",
            QuickValue::SlotDefault => "Default",
            QuickValue::SlotBespoke => "Bespoke",
            QuickValue::Level10 => "10",
            QuickValue::Level11 => "11",
            QuickValue::Level12 => "12",
            QuickValue::Level13 => "13",
            QuickValue::Level14 => "14",
            QuickValue::Level15 => "15",
            QuickValue::SpFrame => "SP Screen",
            QuickValue::Integer => "Integer",
            QuickValue::IntegerPlus => "Integer+",
            QuickValue::Fit => "Fit",
            QuickValue::Classic => "Classic",
            QuickValue::FullScreen => "Full Screen",
            QuickValue::Uncorrected => "Uncorrected",
            QuickValue::FourByThree => "4:3",
            QuickValue::Mix => "Mix",
            QuickValue::Ghosting => "Ghosting",
            QuickValue::Https => "HTTPS",
            QuickValue::Http => "HTTP",
        }
    }

    pub fn level(n: u8) -> QuickValue {
        QuickValue::LEVELS[usize::from(n).min(QuickValue::LEVELS.len() - 1)]
    }

    /// Fast Forward's speed, with its sound.
    pub fn speed_with(quarters: u8, sound: bool) -> Option<QuickValue> {
        Some(match (QuickValue::speed(quarters)?, sound) {
            (QuickValue::Speed1_5, true) => QuickValue::Speed1_5Sound,
            (QuickValue::Speed2, true) => QuickValue::Speed2Sound,
            (QuickValue::Speed3, true) => QuickValue::Speed3Sound,
            (QuickValue::Speed4, true) => QuickValue::Speed4Sound,
            (QuickValue::Speed6, true) => QuickValue::Speed6Sound,
            (value, _) => value,
        })
    }

    /// Resume's one row: on a cart going in, on the handheld starting up, both or neither.
    pub fn resume(insert: bool, power_on: bool) -> QuickValue {
        match (insert, power_on) {
            (false, false) => QuickValue::Off,
            (true, false) => QuickValue::Insert,
            (false, true) => QuickValue::PowerOn,
            (true, true) => QuickValue::Both,
        }
    }

    pub fn speed(quarters: u8) -> Option<QuickValue> {
        match quarters {
            0 => Some(QuickValue::Off),
            6 => Some(QuickValue::Speed1_5),
            8 => Some(QuickValue::Speed2),
            12 => Some(QuickValue::Speed3),
            16 => Some(QuickValue::Speed4),
            24 => Some(QuickValue::Speed6),
            _ => None,
        }
    }

    pub fn minutes(self) -> Option<u8> {
        Some(match self {
            QuickValue::Min1 => 1,
            QuickValue::Min3 => 3,
            QuickValue::Min5 => 5,
            QuickValue::Min10 => 10,
            QuickValue::Min15 => 15,
            QuickValue::Min30 => 30,
            QuickValue::Min45 => 45,
            QuickValue::Min60 => 60,
            QuickValue::Min90 => 90,
            QuickValue::Min120 => 120,
            _ => return None,
        })
    }

    pub fn flag(on: bool) -> QuickValue {
        if on {
            QuickValue::On
        } else {
            QuickValue::Off
        }
    }
}

pub const QUICK_PITCH: f32 = 52.0;
pub const QUICK_EDGE: f32 = 32.0;
pub const QUICK_LABEL_X: f32 = 53.0;
pub const QUICK_VALUE_GAP: f32 = 24.0;
pub(crate) const VALUE_MIN_SCALE: f32 = 0.6;
pub(crate) const POINTER_GAP: f32 = 17.0;
const POINTER_SCALE: usize = 3;
const POINTER: [&str; 11] = [
    "X.....", "XX....", "XoX...", "XooX..", "XoooX.", "XooooX", "XoooX.", "XooX..", "XoX...",
    "XX....", "X.....",
];
pub(crate) const POINTER_BLEED: u32 = 4;
const GROUND_SCRIM: f32 = 0.65;
const GAME_SCRIM: f32 = 0.8;
pub(crate) const TYPE_DROP: f32 = 4.0;
pub(crate) const LEGEND_Y: f32 = 427.0;
pub(crate) const DIM_INK: [u8; 3] = [0x9a, 0x9a, 0xa4];
const DESCRIPTION_PX: f32 = 16.0;
const DESCRIPTION_GAP: f32 = 8.0;
/// slotPlus: the room the help line takes above the slot, its gap included.
const HELP_H: f32 = 23.0 + DESCRIPTION_GAP; // a line of DESCRIPTION_PX * 1.4, rounded up
const PANEL_GAP: f32 = 12.0;
const WARNING_PX: f32 = 22.0;
const WARNING_GAP: u32 = 10;

pub fn quick_label_face(row: QuickRow, lit: bool) -> UndoFace {
    quick_text_face(row.label(), if lit { MENU_INK } else { DIM_INK })
}

/// What the Turbo A and Turbo B rows are called while a WonderSwan game is
/// playing. Its X and Y are also the Y pad with R1 held and the X pad in
/// vertical games, so they are named as buttons, not as turbo.
pub const WS_TURBO_LABELS: [&str; 2] = [to_translate("X Button"), to_translate("Y Button")];

pub fn ws_turbo_label_faces() -> [[UndoFace; 2]; 2] {
    WS_TURBO_LABELS.map(|l| [DIM_INK, MENU_INK].map(|ink| quick_text_face(t(l), ink)))
}

/// The Pokémon mini's own names for the L, R and Select rows on the In-Game controls page.
pub const PM_BUTTON_LABELS: [&str; 3] = [
    to_translate("Shake"),
    to_translate("C Button"),
    to_translate("Power"),
];

pub fn pm_button_label_faces() -> [[UndoFace; 2]; 3] {
    PM_BUTTON_LABELS.map(|l| [DIM_INK, MENU_INK].map(|ink| quick_text_face(t(l), ink)))
}

fn cap_centre(label: &fontdue::Font, h: u32) -> f32 {
    match label.horizontal_line_metrics(MENU_PX) {
        Some(v) => {
            (h as f32 - v.new_line_size) / 2.0 + v.ascent
                - label.metrics('H', MENU_PX).height as f32 / 2.0
        }
        None => h as f32 / 2.0,
    }
}

/// slotPlus: the new-row dot sits this far left of the label, in the space between the label and
/// the pointer.
pub const NEW_DOT_GAP: f32 = 3.5;
const NEW_DOT_D: f32 = 8.0;
/// A clear blue, the colour other apps use to mark what's new.
pub const NEW_DOT_INK: [u8; 3] = [0x2f, 0x8c, 0xff];

/// slotPlus: a small blue dot, as tall as the pointer's face and centred on the label's
/// capitals the same way, so it lines up with the row like the pointer does.
pub fn quick_new_dot_face() -> UndoFace {
    let h = (MENU_H + 2 * POINTER_BLEED) as usize;
    let w = NEW_DOT_D.ceil() as usize + 2;
    let cy = match text::label_font() {
        Some(label) => cap_centre(label, MENU_H),
        None => MENU_H as f32 / 2.0,
    } + POINTER_BLEED as f32;
    let (cx, r) = (w as f32 / 2.0, NEW_DOT_D / 2.0);
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
            let cover = (r + 0.5 - d).clamp(0.0, 1.0);
            if cover > 0.0 {
                let at = (y * w + x) * 4;
                rgba[at..at + 3].copy_from_slice(&NEW_DOT_INK);
                rgba[at + 3] = (cover * 255.0).round() as u8;
            }
        }
    }
    UndoFace {
        rgba,
        w: w as u32,
        h: h as u32,
    }
}

pub fn quick_pointer_face() -> UndoFace {
    let s = POINTER_SCALE;
    let w = POINTER[0].len() * s;
    let h = (MENU_H + 2 * POINTER_BLEED) as usize;
    let centre = match text::label_font() {
        Some(label) => cap_centre(label, MENU_H),
        None => MENU_H as f32 / 2.0,
    } + POINTER_BLEED as f32;
    let tip = POINTER.len() / 2 * s + s / 2;
    let top = (centre - tip as f32).round() as usize;
    let mut rgba = vec![0u8; w * h * 4];
    for (y, row) in POINTER.iter().enumerate() {
        for (x, _) in row.chars().enumerate().filter(|(_, ch)| *ch != '.') {
            for py in top + y * s..top + (y + 1) * s {
                for px in x * s..(x + 1) * s {
                    let at = (py * w + px) * 4;
                    rgba[at..at + 4].copy_from_slice(&[
                        MENU_INK[0],
                        MENU_INK[1],
                        MENU_INK[2],
                        0xff,
                    ]);
                }
            }
        }
    }
    UndoFace {
        rgba,
        w: w as u32,
        h: h as u32,
    }
}

pub fn quick_value_face(text: &str, lit: bool) -> UndoFace {
    quick_text_face(text, if lit { MENU_INK } else { DIM_INK })
}

const FAINT_INK: [u8; 3] = [0x6c, 0x6c, 0x76];
/// slotPlus's "+", as on the wordmark, and dimmed as DIM_INK dims the rest of an unlit value.
pub const PLUS_INK: [u8; 3] = [0x00, 0xff, 0xff];
const DIM_PLUS_INK: [u8; 3] = [0x00, 0x9e, 0xa4];

/// A menu value's picture: its words, with a trailing "+" in slotPlus's cyan where the value
/// is one of slotPlus's own (Integer+).
pub fn quick_value_face_of(value: QuickValue, lit: bool) -> UndoFace {
    match value {
        QuickValue::IntegerPlus => quick_plus_value_face(value.text(), lit),
        _ => quick_value_face(value.text(), lit),
    }
}

/// `text`, drawn as a value, with its last character (a "+") recoloured cyan.
pub fn quick_plus_value_face(text: &str, lit: bool) -> UndoFace {
    let mut face = quick_value_face(text, lit);
    let Some(font) = text::label_font() else {
        return face;
    };
    let layout = text::fit(font, text, OUT_W as f32, 1, MENU_PX, MENU_PX);
    let Some(line) = layout.lines.first() else {
        return face;
    };
    let Some((cut, _)) = line.char_indices().last() else {
        return face;
    };
    let whole = text::line_width(font, line, layout.px, layout.tracking);
    let before = text::line_width(font, &line[..cut], layout.px, layout.tracking);
    let start = (face.w as f32 - whole) / 2.0;
    let split = (start + before + layout.tracking / 2.0).round().max(0.0) as u32;
    let ink = if lit { PLUS_INK } else { DIM_PLUS_INK };
    for y in 0..face.h {
        for x in split..face.w {
            let at = ((y * face.w + x) * 4) as usize;
            if face.rgba[at + 3] > 0 {
                face.rgba[at..at + 3].copy_from_slice(&ink);
            }
        }
    }
    face
}

pub fn quick_placeholder_face(text: &str, lit: bool) -> UndoFace {
    quick_text_face(text, if lit { DIM_INK } else { FAINT_INK })
}

pub fn quick_warning_value_face(text: &str, lit: bool) -> UndoFace {
    let words = quick_value_face(text, lit);
    let (Some((cov, iw, ih)), Some(label)) = (
        crate::icon::icon_coverage(Icon::Alert, WARNING_PX),
        text::label_font(),
    ) else {
        return words;
    };
    let (w, h) = (iw + WARNING_GAP + words.w, words.h);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let top = (cap_centre(label, h) - ih as f32 / 2.0).round().max(0.0) as u32;
    blit(
        &mut rgba,
        w,
        &words.rgba,
        words.w,
        words.h,
        iw + WARNING_GAP,
        0,
    );
    for gy in 0..ih.min(h.saturating_sub(top)) {
        for gx in 0..iw {
            let a = cov[(gy * iw + gx) as usize];
            if a == 0 {
                continue;
            }
            let at = (((top + gy) * w + MENU_PAD + gx) * 4) as usize;
            rgba[at..at + 4].copy_from_slice(&[WARNING_INK[0], WARNING_INK[1], WARNING_INK[2], a]);
        }
    }
    UndoFace { rgba, w, h }
}

pub(crate) fn quick_text_face(label: &str, colour: [u8; 3]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let layout = text::fit(font, label, OUT_W as f32, 1, MENU_PX, MENU_PX);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = set.ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, colour);
    UndoFace { rgba, w, h: MENU_H }
}

pub fn quick_legend_faces(ink: [u8; 3]) -> [UndoFace; 8] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), t("Back"), hint, true),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            t("Change"),
            hint,
            false,
        ),
        with_hint(button_face(ButtonLegend::A), t("Open"), hint, false),
        with_hint(button_face(ButtonLegend::B), t("Resume"), hint, true),
        with_hint(button_face(ButtonLegend::X), t("Restart"), hint, false),
        with_hint(button_face(ButtonLegend::A), t("Set"), hint, false),
        with_hint(button_face(ButtonLegend::X), t("Clear"), hint, false),
        with_hint(button_face(ButtonLegend::Y), t("Reset All"), hint, true),
    ]
}

pub fn picking_legend_faces(ink: [u8; 3]) -> [UndoFace; 8] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), t("Cancel"), hint, true),
        with_hint(button_face(ButtonLegend::A), t("Select"), hint, false),
        with_hint(button_face(ButtonLegend::A), t("Unselect"), hint, false),
        with_hint(button_face(ButtonLegend::B), t("Back"), hint, true),
        with_hint(button_face(ButtonLegend::A), t("Add"), hint, false),
        with_hint(button_face(ButtonLegend::B), t("Keep"), hint, true),
        with_hint(button_face(ButtonLegend::A), t("Remove"), hint, false),
        with_hint(button_face(ButtonLegend::A), t("Drop"), hint, false),
    ]
}

/// slotPlus 3.4: B Back and A Swap, under the cart switcher.
pub fn swap_legend_faces(ink: [u8; 3]) -> [UndoFace; 2] {
    pick_legend_faces(ink, t("Back"), t("Swap"))
}

/// slotPlus 3.4: B and A, each with its word, for a choice made at the foot of the screen.
pub fn pick_legend_faces(ink: [u8; 3], back: &str, go: &str) -> [UndoFace; 2] {
    [
        with_hint(button_face(ButtonLegend::B), back, Some(ink), true),
        with_hint(button_face(ButtonLegend::A), go, Some(ink), false),
    ]
}

/// slotPlus 3.4: Add Game to PokeDaisy's legends: B Back and A Add on its reel, then B
/// Cancel, X Copy and A Move under its question.
pub fn daisy_legend_faces(ink: [u8; 3]) -> [UndoFace; 5] {
    [
        with_hint(button_face(ButtonLegend::B), t("Back"), Some(ink), true),
        with_hint(button_face(ButtonLegend::A), t("Add"), Some(ink), false),
        with_hint(button_face(ButtonLegend::B), t("Cancel"), Some(ink), true),
        with_hint(button_face(ButtonLegend::X), t("Copy"), Some(ink), false),
        with_hint(button_face(ButtonLegend::A), t("Move"), Some(ink), false),
    ]
}

fn t_add(n: usize) -> String {
    crate::lang::tf("Add {n}", &[("n", &n.to_string())])
}

pub fn add_legend(ink: [u8; 3], n: usize) -> UndoFace {
    with_hint(
        button_face(ButtonLegend::Start),
        &t_add(n),
        Some(ink),
        false,
    )
}

pub fn quick_description_face(lines: &[&str]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let line_h = (DESCRIPTION_PX * 1.4).ceil() as u32;
    let faces: Vec<(Vec<u8>, u32)> = lines
        .iter()
        .map(|line| {
            let layout = text::fit(font, line, OUT_W as f32, 1, DESCRIPTION_PX, DESCRIPTION_PX);
            let w = text::line_width(font, &layout.lines[0], layout.px, layout.tracking).ceil()
                as u32
                + 2;
            let mut rgba = vec![0u8; (w * line_h * 4) as usize];
            text::draw_centred(&mut rgba, w, line_h, &layout, DIM_INK);
            (rgba, w)
        })
        .collect();
    let w = faces.iter().map(|(_, w)| *w).max().unwrap_or(0);
    let h = line_h * faces.len() as u32;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for (i, (face, fw)) in faces.iter().enumerate() {
        crate::plate::blit(
            &mut rgba,
            w,
            face,
            *fw,
            line_h,
            (w - fw) / 2,
            i as u32 * line_h,
        );
    }
    UndoFace { rgba, w, h }
}

/// Cancel, Swap, Choose. Swap keeps the button before the word, the way the old arrows did.
pub fn core_button_legends(ink: [u8; 3]) -> Vec<UndoFace> {
    let hint = Some(ink);
    vec![
        with_hint(button_face(ButtonLegend::B), t("Cancel"), hint, true),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            t("Swap"),
            hint,
            true,
        ),
        with_hint(button_face(ButtonLegend::A), t("Choose"), hint, false),
        // The Lynx rotation picker's chip goes any of four ways.
        with_hint(four_way(), t("Swap"), hint, true),
        // slotPlus: SELECT prints the game's achievement set.
        with_hint(button_face(ButtonLegend::Select), t("Print"), hint, false),
    ]
}

/// Cancel, Mode, Swap, Link, OK, Back, End Link.
pub fn link_button_legends(ink: [u8; 3]) -> Vec<UndoFace> {
    let hint = Some(ink);
    vec![
        with_hint(button_face(ButtonLegend::B), t("Cancel"), hint, true),
        with_hint(button_face(ButtonLegend::Select), t("Mode"), hint, true),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            t("Swap"),
            hint,
            false,
        ),
        with_hint(button_face(ButtonLegend::A), t("Link"), hint, false),
        with_hint(button_face(ButtonLegend::A), t("OK"), hint, false),
        with_hint(button_face(ButtonLegend::B), t("Back"), hint, true),
        with_hint(button_face(ButtonLegend::A), t("End Link"), hint, false),
    ]
}

pub fn clock_legend_faces(ink: [u8; 3]) -> [UndoFace; 6] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::A), t("Done"), hint, false),
        with_hint(up_down_pair(), t("Change"), hint, false),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            t("Page"),
            hint,
            false,
        ),
        with_hint(button_face(ButtonLegend::A), t("Change"), hint, false),
        with_hint(button_face(ButtonLegend::A), t("Select"), hint, false),
        with_hint(button_face(ButtonLegend::B), t("Done"), hint, true),
    ]
}

pub fn repair_legends(ink: [u8; 3]) -> [UndoFace; 2] {
    prompt_legends(ink, t("Not now"), t("Repair"))
}

pub fn update_legends(ink: [u8; 3]) -> [UndoFace; 3] {
    let [cancel, install] = prompt_legends(ink, t("Cancel"), t("Install"));
    [
        cancel,
        install,
        with_hint(button_face(ButtonLegend::B), t("Back"), Some(ink), true),
    ]
}

pub fn delete_legends(ink: [u8; 3]) -> [UndoFace; 2] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), t("Keep"), hint, true),
        with_hint(button_face(ButtonLegend::X), t("Delete"), hint, false),
    ]
}

pub fn fetch_choice_legends(ink: [u8; 3]) -> [UndoFace; 2] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), t("Cancel"), hint, true),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            t("Pick"),
            hint,
            false,
        ),
    ]
}

pub fn fetch_legends(ink: [u8; 3]) -> UndoFace {
    with_hint(button_face(ButtonLegend::B), t("Stop"), Some(ink), true)
}

fn small_button(which: ButtonLegend) -> UndoFace {
    let (src, w, h) = button_legend(which);
    let side = PRINT_STOP_BUTTON;
    let rgba = crate::art::cover_rgba(src, w, h, side, side).unwrap_or_default();
    UndoFace {
        rgba,
        w: side,
        h: side,
    }
}

pub fn print_stop_legend(ink: [u8; 3]) -> UndoFace {
    with_hint(small_button(ButtonLegend::B), t("Stop"), Some(ink), true)
}

/// slotPlus: the achievement printout's own legends, printed on the paper: Up/Down to
/// scroll a long list, and B to put it away.
pub fn print_list_legends(ink: [u8; 3]) -> [UndoFace; 2] {
    let pair = up_down_pair();
    let h = PRINT_STOP_BUTTON;
    let w = (pair.w as f32 * h as f32 / pair.h as f32).round() as u32;
    let rgba = crate::art::cover_rgba(&pair.rgba, pair.w, pair.h, w, h).unwrap_or_default();
    let small = UndoFace { rgba, w, h };
    [
        with_hint(small, t("Scroll"), Some(ink), true),
        with_hint(small_button(ButtonLegend::B), t("Done"), Some(ink), true),
    ]
}

/// slotPlus 3.4: Y Easy Read, on an achievement list's sheet.
pub fn print_easy_legend(ink: [u8; 3]) -> UndoFace {
    with_hint(
        small_button(ButtonLegend::Y),
        t("Easy Read"),
        Some(ink),
        true,
    )
}

/// slotPlus 3.4: the readable list's legends: Scroll, Y Paper, B Done.
pub fn print_easy_back_legends(ink: [u8; 3]) -> Vec<UndoFace> {
    let [scroll, done] = print_list_legends(ink);
    vec![
        scroll,
        with_hint(small_button(ButtonLegend::Y), t("Paper"), Some(ink), true),
        done,
    ]
}

pub fn small_prompt_legends(ink: [u8; 3], no: &str, yes: &str) -> [UndoFace; 2] {
    [
        with_hint(small_button(ButtonLegend::B), no, Some(ink), true),
        with_hint(small_button(ButtonLegend::A), yes, Some(ink), true),
    ]
}

pub fn fetch_skip_legend(ink: [u8; 3]) -> UndoFace {
    with_hint(button_face(ButtonLegend::X), t("Skip"), Some(ink), false)
}

/// slotPlus: Download Achievement Sets' X, which downloads every set again.
pub fn ra_refresh_legend(ink: [u8; 3]) -> UndoFace {
    with_hint(
        button_face(ButtonLegend::X),
        t("Refresh All"),
        Some(ink),
        false,
    )
}

const PRINT_STOP_BUTTON: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioGlyph {
    A,
    B,
    X,
    Y,
    LeftRight,
    UpDown,
}

pub fn studio_legend(
    glyph: StudioGlyph,
    word: &str,
    ink: [u8; 3],
    hint_on_right: bool,
) -> UndoFace {
    let button = match glyph {
        StudioGlyph::A => button_face(ButtonLegend::A),
        StudioGlyph::B => button_face(ButtonLegend::B),
        StudioGlyph::X => button_face(ButtonLegend::X),
        StudioGlyph::Y => button_face(ButtonLegend::Y),
        StudioGlyph::LeftRight => button_pair(ButtonLegend::Left, ButtonLegend::Right),
        StudioGlyph::UpDown => up_down_pair(),
    };
    with_hint(button, word, Some(ink), hint_on_right)
}

pub fn prompt_legends(ink: [u8; 3], no: &str, yes: &str) -> [UndoFace; 2] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), no, hint, true),
        with_hint(button_face(ButtonLegend::A), yes, hint, false),
    ]
}

/// `hint_on_right` puts the word after the button, for a legend parked on the left of the footer.
fn with_hint(button: UndoFace, label: &str, ink: Option<[u8; 3]>, hint_on_right: bool) -> UndoFace {
    let word = match ink {
        Some(ink) => word_ink(label, ink),
        None => word_face(label),
    };
    let w = button.w + CAP_GAP + word.w + HINT_EDGE;
    let h = button.h;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let text_y = h.saturating_sub(word.h) / 2;
    let (button_x, text_x) = match hint_on_right {
        true => (0, button.w + CAP_GAP),
        false => (word.w + CAP_GAP, 0),
    };
    blit(&mut rgba, w, &button.rgba, button.w, button.h, button_x, 0);
    blit(&mut rgba, w, &word.rgba, word.w, word.h, text_x, text_y);
    UndoFace { rgba, w, h }
}

pub(crate) fn button_face(which: ButtonLegend) -> UndoFace {
    let (rgba, w, h) = button_legend(which);
    UndoFace {
        rgba: rgba.to_vec(),
        w,
        h,
    }
}

/// All four directions as one cross-shaped D-pad, drawn in the style of
/// Slot's button art: a black outline, a light grey face lit from above with
/// a darker bevel, dark arrows, a soft shadow above and a pale rim below.
fn four_way() -> UndoFace {
    let (_, _, h) = button_legend(ButtonLegend::Left);
    let w = h;
    let c = w as f32 / 2.0;
    // Half the length of an arm, half its width, and the corner rounding.
    let (reach, half, round) = (24.5, 10.5, 3.0);
    let sd = |x: f32, y: f32| {
        let rect = |hx: f32, hy: f32| {
            let (qx, qy) = ((x - c).abs() - hx + round, (y - c).abs() - hy + round);
            let out = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
            out + qx.max(qy).min(0.0) - round
        };
        rect(reach, half).min(rect(half, reach))
    };
    // An arrow in each arm, pointing out from the middle.
    let arrow = |x: f32, y: f32| {
        let (dx, dy) = (x - c, y - c);
        let along_across = [(-dy, dx), (dy, -dx), (-dx, dy), (dx, -dy)];
        along_across.iter().any(|&(along, across)| {
            let t = along - 10.5;
            (0.0..8.5).contains(&t) && across.abs() <= (8.5 - t) * 0.62
        })
    };
    const SS: u32 = 4;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for py in 0..h {
        for px in 0..w {
            let mut acc = [0f32; 4];
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    let d = sd(x, y);
                    let (rgb, a) = if d <= -2.5 {
                        let shade = if arrow(x, y) {
                            60.0
                        } else {
                            // Lit from above: a bright line along the top
                            // edge, darker towards the bevel at the sides.
                            let lit = if sd(x, y - 2.0) > -2.5 { 227.0 } else { 177.0 };
                            let bevel = (1.0 - ((-d - 2.5) / 3.0).min(1.0)) * 50.0;
                            lit - bevel
                        };
                        ([shade; 3], 1.0)
                    } else if d <= 0.0 {
                        ([0.0; 3], 1.0)
                    } else if sd(x, y - 3.0) <= 0.0 {
                        // A pale rim below the key.
                        ([246.0; 3], 0.3)
                    } else if d <= 2.5 {
                        // A soft shadow round it.
                        ([0.0; 3], 0.27 * (1.0 - d / 2.5))
                    } else {
                        ([0.0; 3], 0.0)
                    };
                    for k in 0..3 {
                        acc[k] += rgb[k] * a;
                    }
                    acc[3] += a;
                }
            }
            let n = (SS * SS) as f32;
            let at = ((py * w + px) * 4) as usize;
            let a = acc[3] / n;
            for k in 0..3 {
                rgba[at + k] = if acc[3] > 0.0 {
                    (acc[k] / acc[3]).round() as u8
                } else {
                    0
                };
            }
            rgba[at + 3] = (a * 255.0).round() as u8;
        }
    }
    UndoFace { rgba, w, h }
}

const ARROW_EDGE: u32 = 480;

pub(crate) fn up_down_pair() -> UndoFace {
    let (left, lw, lh) = button_legend(ButtonLegend::Left);
    let (right, rw, rh) = button_legend(ButtonLegend::Right);
    join(
        (&arrow_turned(left, lw, lh), lw, lh),
        (&arrow_turned(right, rw, rh), rw, rh),
    )
}

fn arrow_turned(px: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let margin = h / 5;
    let ink = |x: usize, y: usize| {
        let at = (y * w + x) * 4;
        match px[at + 3] {
            255 => px[at..at + 3].iter().map(|&c| c as u32).sum::<u32>(),
            _ => u32::MAX,
        }
    };
    let seed = (margin..h - margin)
        .flat_map(|y| (margin..w - margin).map(move |x| (x, y)))
        .min_by_key(|&(x, y)| ink(x, y));
    let mut arrow = Vec::new();
    let mut seen = vec![false; w * h];
    let mut todo: Vec<(usize, usize)> = seed.into_iter().collect();
    while let Some((x, y)) = todo.pop() {
        if x >= w || y >= h || seen[y * w + x] || ink(x, y) > ARROW_EDGE {
            continue;
        }
        seen[y * w + x] = true;
        arrow.push((x, y));
        todo.extend([
            (x + 1, y),
            (x.wrapping_sub(1), y),
            (x, y + 1),
            (x, y.wrapping_sub(1)),
        ]);
    }
    let mut out = px.to_vec();
    let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
        arrow.iter().map(|p| p.0).min(),
        arrow.iter().map(|p| p.0).max(),
        arrow.iter().map(|p| p.1).min(),
        arrow.iter().map(|p| p.1).max(),
    ) else {
        return out;
    };
    let side = (x1 - x0).max(y1 - y0) + 3;
    let (left, top) = ((x0 + x1 - side) / 2, (y0 + y1 - side) / 2);
    for y in 0..side {
        for x in 0..side {
            let from = ((top + side - 1 - x) * w + left + y) * 4;
            let to = ((top + y) * w + left + x) * 4;
            out[to..to + 4].copy_from_slice(&px[from..from + 4]);
        }
    }
    out
}

pub(crate) fn button_pair(left: ButtonLegend, right: ButtonLegend) -> UndoFace {
    let (a, aw, ah) = button_legend(left);
    let (b, bw, bh) = button_legend(right);
    join((a, aw, ah), (b, bw, bh))
}

fn join((a, aw, ah): (&[u8], u32, u32), (b, bw, bh): (&[u8], u32, u32)) -> UndoFace {
    let opaque =
        |px: &[u8], w: u32, h: u32, x: u32| px[(((h / 2) * w + x) * 4 + 3) as usize] == 255;
    let keep_a = (0..aw)
        .rev()
        .find(|&x| opaque(a, aw, ah, x))
        .map_or(aw, |x| x + 1);
    let skip_b = (0..bw).find(|&x| opaque(b, bw, bh, x)).unwrap_or(0);
    let (w, h) = (keep_a + bw - skip_b, ah.max(bh));
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let row = (y * w * 4) as usize;
        if y < ah {
            let from = (y * aw * 4) as usize;
            rgba[row..row + (keep_a * 4) as usize]
                .copy_from_slice(&a[from..from + (keep_a * 4) as usize]);
        }
        if y < bh {
            let from = ((y * bw + skip_b) * 4) as usize;
            let to = row + (keep_a * 4) as usize;
            let n = ((bw - skip_b) * 4) as usize;
            rgba[to..to + n].copy_from_slice(&b[from..from + n]);
        }
    }
    UndoFace { rgba, w, h }
}

pub type FacePair = [(TexId, u32, u32); 2];

pub struct QuickMenuFaces {
    pub labels: Vec<[(TexId, u32, u32); 2]>,
    /// The Turbo A and Turbo B labels for a WonderSwan game, see `WS_TURBO_LABELS`.
    pub ws_turbo_labels: [FacePair; 2],
    /// The L, R and Select labels for a Pokémon mini game, see `PM_BUTTON_LABELS`.
    pub pm_labels: [FacePair; 3],
    pub pointer: (TexId, u32, u32),
    /// slotPlus: the blue dot beside a row that's new in this version, see `quick_new_dot_face`.
    pub new_dot: (TexId, u32, u32),
    pub values: Vec<[(TexId, u32, u32); 2]>,
    pub legend: [(TexId, u32); 8],
    pub legend_light: [(TexId, u32); 8],
    pub descriptions: [(TexId, u32, u32); 2],
    /// slotPlus: each row's help line (`QuickRow::help`), by `QuickRow::index`.
    pub help: Vec<(TexId, u32, u32)>,
}

pub struct QuickMenu<'a> {
    pub row: QuickRow,
    pub hidden: &'a [QuickRow],
    /// slotPlus: rows whose new-in-this-version dot has been cleared.
    pub seen: &'a [QuickRow],
    /// slotPlus 3.4: rows that wear the blue dot for something waiting (Check for Updates, when
    /// a newer version is out), with every row on the way to them.
    pub alert: &'a [QuickRow],
    /// slotPlus: rows shown greyed out, which can be reached but not opened.
    pub disabled: &'a [QuickRow],
    /// A WonderSwan game is playing, so the turbo rows are named X and Y.
    pub ws_buttons: bool,
    /// A Pokémon mini game is in the slot: L, R and Select take its own names.
    pub pm_buttons: bool,
    pub values: [Option<QuickValue>; QuickRow::ALL.len()],
    pub clock: Option<[(TexId, u32, u32); 2]>,
    pub wallpaper: Option<[(TexId, u32, u32); 2]>,
    pub networks: Option<[(TexId, u32, u32); 2]>,
    /// slotPlus: the RetroAchievements page's Username, Password and Cheevo Mode values, then
    /// Download Achievement Sets' five.
    pub achievements: [Option<[(TexId, u32, u32); 2]>; 8],
    /// RomM's four values, then (slotPlus 3.4) RetroShelf's own row and its Status.
    pub romm: [Option<[(TexId, u32, u32); 2]>; 6],
    pub kid_shelf: Option<[(TexId, u32, u32); 2]>,
    pub nickname: Option<[(TexId, u32, u32); 2]>,
    /// slotPlus 3.4: the Language row's value, the language's own name.
    pub language: Option<[(TexId, u32, u32); 2]>,
    pub faces: Option<&'a QuickMenuFaces>,
    pub ground: Option<MenuGround>,
    pub palette: Option<[(TexId, u32, u32); 2]>,
    pub gba_bezel: Option<[(TexId, u32, u32); 2]>,
    pub gb_bezel: Option<[(TexId, u32, u32); 2]>,
    pub gbc_bezel: Option<[(TexId, u32, u32); 2]>,
    /// The WonderSwan, Lynx, Game Gear, NeoGeo Pocket and TurboGrafx-16 Bezel
    /// rows' values, in that order.
    pub extra_bezels: [Option<[(TexId, u32, u32); 2]>; 6],
    pub bezel: Option<[(TexId, u32, u32); 2]>,
    pub gba_overlay: Option<[(TexId, u32, u32); 2]>,
    pub gb_overlay: Option<[(TexId, u32, u32); 2]>,
    pub gbc_overlay: Option<[(TexId, u32, u32); 2]>,
    pub overlay: Option<[(TexId, u32, u32); 2]>,
    pub bound: Option<&'a [Option<FacePair>]>,
    pub description: Option<(TexId, u32, u32)>,
    pub over_game: bool,
    /// Where the sliding footer starts. The scrim stops there so it does not darken the strip.
    pub footer_top: f32,
    pub canvas: Canvas,
}

impl QuickMenu<'_> {
    pub fn draw(&self, out: &mut Vec<Draw>) {
        match (self.over_game, self.row.page() == QuickRow::PLAY_SCREEN) {
            (false, _) => draw_menu_ground(self.canvas, self.ground, out),
            (true, panel) => {
                let y = match panel {
                    true => quick_row_top(self.canvas, self.row.page()[0], self.hidden) - PANEL_GAP,
                    false => 0.0,
                };
                let bottom = self.footer_top.max(y);
                out.push(Draw::Rect {
                    x: 0.0,
                    y,
                    w: self.canvas.w,
                    h: bottom - y,
                    colour: [0.0, 0.0, 0.0, GAME_SCRIM],
                });
            }
        }
        let Some(faces) = self.faces else {
            return;
        };
        let label = |row: QuickRow| match (self.ws_buttons, self.pm_buttons, row) {
            (true, _, QuickRow::GameTurboA) => Some(&faces.ws_turbo_labels[0]),
            (true, _, QuickRow::GameTurboB) => Some(&faces.ws_turbo_labels[1]),
            (_, true, QuickRow::GameL) => Some(&faces.pm_labels[0]),
            (_, true, QuickRow::GameR) => Some(&faces.pm_labels[1]),
            (_, true, QuickRow::GameSelect) => Some(&faces.pm_labels[2]),
            _ => faces.labels.get(row.index()),
        };
        let (right, pad) = (self.canvas.w - QUICK_EDGE, MENU_PAD as f32);
        let main_w = self
            .row
            .page()
            .iter()
            .filter_map(|r| label(*r))
            .map(|l| l[1].1)
            .max()
            .unwrap_or(0);
        let shown = self.row.shown(self.hidden);
        let (start, len) = quick_window(self.canvas, self.row, self.hidden);
        for row in shown.into_iter().skip(start).take(len) {
            let y = quick_row_top_at(self.canvas, row, self.row, self.hidden) + TYPE_DROP;
            // slotPlus: Download Achievement Sets is read out, not chosen from: all lit, no
            // pointer.
            let report = row.page() == QuickRow::ACHIEVEMENT_SETS;
            let lit = row == self.row || report;
            // slotPlus: a greyed-out row keeps its dim face, faded, even under the pointer.
            let greyed = self.disabled.contains(&row);
            let mut label_end = QUICK_LABEL_X;
            if let Some(&(tex, w, h)) = label(row).map(|l| &l[(lit && !greyed) as usize]) {
                let x = match row.centred() {
                    true => self.canvas.centred(main_w as f32),
                    false => QUICK_LABEL_X - pad,
                };
                label_end = x + w as f32 - pad;
                out.push(Draw::Tex {
                    x: x.round(),
                    y: y.round(),
                    w: w as f32,
                    h: h as f32,
                    tex,
                    alpha: if greyed { GREYED_ALPHA } else { 1.0 },
                });
                // slotPlus: new in this version: a blue dot between the pointer and the label.
                if row.marked_new(self.hidden, self.seen) || row.alerted(self.hidden, self.alert) {
                    let (tex, dw, dh) = faces.new_dot;
                    let dx = x + pad - NEW_DOT_GAP - dw as f32;
                    out.push(Draw::Tex {
                        x: dx.round(),
                        y: (y - POINTER_BLEED as f32).round(),
                        w: dw as f32,
                        h: dh as f32,
                        tex,
                        alpha: if greyed { GREYED_ALPHA } else { 1.0 },
                    });
                }
                if lit && !report {
                    let (tex, pw, ph) = faces.pointer;
                    let px = x + pad - POINTER_GAP - pw as f32;
                    push(out, tex, px, y - POINTER_BLEED as f32, pw, ph);
                }
            }
            let value = match row {
                QuickRow::DateTime => self.clock.map(|c| c[lit as usize]),
                QuickRow::Wallpaper => self.wallpaper.map(|c| c[lit as usize]),
                QuickRow::Wifi | QuickRow::Networks => self.networks.map(|c| c[lit as usize]),
                QuickRow::Romm => self.romm[0].map(|c| c[lit as usize]),
                QuickRow::RommServer | QuickRow::RommPairedServer => {
                    self.romm[1].map(|c| c[lit as usize])
                }
                QuickRow::RommPort => self.romm[2].map(|c| c[lit as usize]),
                QuickRow::RommStatus => self.romm[3].map(|c| c[lit as usize]),
                QuickRow::RetroShelf => self.romm[4].map(|c| c[lit as usize]),
                QuickRow::ShelfStatus => self.romm[5].map(|c| c[lit as usize]),
                QuickRow::RaUsername => self.achievements[0].map(|c| c[lit as usize]),
                QuickRow::RaPassword => self.achievements[1].map(|c| c[lit as usize]),
                // Casual is the only mode, so its value stays dim even when lit.
                QuickRow::RaMode => self.achievements[2].map(|c| c[0]),
                QuickRow::RaSetsStatus => self.achievements[3].map(|c| c[1]),
                QuickRow::RaSetsSystems => self.achievements[4].map(|c| c[1]),
                QuickRow::RaSetsFound => self.achievements[5].map(|c| c[1]),
                QuickRow::RaSetsNone => self.achievements[6].map(|c| c[1]),
                QuickRow::RaSetsBadges => self.achievements[7].map(|c| c[1]),
                QuickRow::KidShelf => self.kid_shelf.map(|c| c[lit as usize]),
                QuickRow::Nickname => self.nickname.map(|c| c[lit as usize]),
                QuickRow::Language => self.language.map(|c| c[lit as usize]),
                QuickRow::Palette | QuickRow::GbPalette => self.palette.map(|c| c[lit as usize]),
                QuickRow::GbaBezel => self.gba_bezel.map(|c| c[lit as usize]),
                QuickRow::GbBezel => self.gb_bezel.map(|c| c[lit as usize]),
                QuickRow::GbcBezel => self.gbc_bezel.map(|c| c[lit as usize]),
                QuickRow::WsBezel => self.extra_bezels[0].map(|c| c[lit as usize]),
                QuickRow::LynxBezel => self.extra_bezels[1].map(|c| c[lit as usize]),
                QuickRow::GgBezel => self.extra_bezels[2].map(|c| c[lit as usize]),
                QuickRow::NgpBezel => self.extra_bezels[3].map(|c| c[lit as usize]),
                QuickRow::Tg16Bezel => self.extra_bezels[4].map(|c| c[lit as usize]),
                QuickRow::NdsBezel => self.extra_bezels[5].map(|c| c[lit as usize]),
                QuickRow::Bezel => self.bezel.map(|c| c[lit as usize]),
                QuickRow::GbaOverlay => self.gba_overlay.map(|c| c[lit as usize]),
                QuickRow::GbOverlay => self.gb_overlay.map(|c| c[lit as usize]),
                QuickRow::GbcOverlay => self.gbc_overlay.map(|c| c[lit as usize]),
                QuickRow::Overlay => self.overlay.map(|c| c[lit as usize]),
                _ if row.binds() => self
                    .bound
                    .and_then(|b| b.get(row.index()).copied().flatten())
                    .map(|c| c[lit as usize]),
                _ => self.values[row.index()]
                    .and_then(|v| faces.values.get(v.index()))
                    .map(|v| v[lit as usize]),
            };
            let Some((tex, w, h)) = value else {
                continue;
            };
            let room = right - label_end - QUICK_VALUE_GAP;
            let s = (room / (w as f32 - 2.0 * pad)).clamp(VALUE_MIN_SCALE, 1.0);
            let (sw, sh) = (w as f32 * s, h as f32 * s);
            out.push(Draw::Tex {
                x: (right - (w as f32 - pad) * s).round(),
                y: (y + (h as f32 - sh) / 2.0).round(),
                w: sw,
                h: sh,
                tex,
                alpha: 1.0,
            });
        }
        if let Some(bar) = quick_scroll(self.canvas, self.row, self.hidden) {
            let x = self.canvas.w - SCROLL_INSET - SCROLL_W;
            let ink = DIM_INK.map(|c| f32::from(c) / 255.0);
            out.push(Draw::Rect {
                x,
                y: bar.y,
                w: SCROLL_W,
                h: bar.h,
                colour: [ink[0], ink[1], ink[2], 0.3],
            });
            let lit = crate::hud::HUD_INK.map(|c| f32::from(c) / 255.0);
            out.push(Draw::Rect {
                x,
                y: bar.thumb_y,
                w: SCROLL_W,
                h: bar.thumb_h,
                colour: [lit[0], lit[1], lit[2], 1.0],
            });
        }
        if let Some((tex, w, h)) = self.description {
            let y = self.canvas.h - MOUTH_H - h as f32 - DESCRIPTION_GAP;
            push(out, tex, self.canvas.centred(w as f32), y, w, h);
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MenuGround {
    pub tex: TexId,
    pub w: u32,
    pub tint: f32,
}

pub fn draw_menu_ground(canvas: Canvas, ground: Option<MenuGround>, out: &mut Vec<Draw>) {
    let (w, h) = (canvas.w, canvas.h);
    match ground {
        Some(ground) => {
            out.push(Draw::Part {
                x: 0.0,
                y: 0.0,
                w,
                h,
                tex: ground.tex,
                alpha: 1.0,
                uv: canvas.cover(ground.w as f32),
            });
            if ground.tint > 0.0 {
                out.push(Draw::Rect {
                    x: 0.0,
                    y: 0.0,
                    w,
                    h,
                    colour: [0.0, 0.0, 0.0, ground.tint],
                });
            }
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w,
                h,
                colour: [0.0, 0.0, 0.0, GROUND_SCRIM],
            });
        }
        None => out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
            colour: opening(),
        }),
    }
}

/// slotPlus: how faint a greyed-out row is drawn.
const GREYED_ALPHA: f32 = 0.4;

pub const QUICK_VISIBLE: usize = 6;

const PANEL_VISIBLE: usize = 3;

pub(crate) const SCROLL_INSET: f32 = 12.0;

pub(crate) const SCROLL_W: f32 = 4.0;

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct QuickScroll {
    pub y: f32,
    pub h: f32,
    pub thumb_y: f32,
    pub thumb_h: f32,
}

fn scrolls(page: &[QuickRow]) -> bool {
    [
        &QuickRow::CONTROLS[..],
        &QuickRow::SHORTCUTS,
        &QuickRow::GENERAL,
        &QuickRow::PLAY_SCREEN,
        // General and eight consoles are more rows than fit above the legend.
        &QuickRow::SCREEN,
        &QuickRow::SYSTEM,
    ]
    .contains(&page)
}

/// slotPlus: the most rows any other page shows unscrolled. One more than the window still
/// clears the clock and the help line (the main menu's seven); past that a page scrolls,
/// as 3.2's eight-row Shelf Life ran its first row under the clock and its last under the
/// help line. Wi-Fi's page lays out its own list.
fn overflows(page: &[QuickRow], count: usize, fits: usize) -> bool {
    page != QuickRow::WIFI && count > fits + 1
}

pub fn visible_rows(canvas: Canvas) -> usize {
    QUICK_VISIBLE + (canvas.spare_y() / QUICK_PITCH).max(0.0) as usize
}

pub fn legend_y(canvas: Canvas) -> f32 {
    LEGEND_Y + canvas.h - OUT_H as f32
}

fn visible(canvas: Canvas, page: &[QuickRow]) -> usize {
    match page == QuickRow::PLAY_SCREEN {
        true => PANEL_VISIBLE,
        false => visible_rows(canvas),
    }
}

pub fn quick_window(canvas: Canvas, selected: QuickRow, hidden: &[QuickRow]) -> (usize, usize) {
    let count = selected.shown(hidden).len();
    let fits = visible(canvas, selected.page());
    let page = selected.page();
    if !(scrolls(page) && count > fits || overflows(page, count, fits)) {
        return (0, count);
    }
    let at = selected.position(hidden);
    let start = at.saturating_sub(fits / 2).min(count - fits);
    (start, fits)
}

pub fn quick_scroll(
    canvas: Canvas,
    selected: QuickRow,
    hidden: &[QuickRow],
) -> Option<QuickScroll> {
    let shown = selected.shown(hidden);
    let (start, len) = quick_window(canvas, selected, hidden);
    if len >= shown.len() {
        return None;
    }
    let y = quick_row_top_at(canvas, shown[start], selected, hidden);
    let h = QUICK_PITCH * len as f32;
    let thumb_h = h / shown.len() as f32;
    let along = selected.position(hidden) as f32 / (shown.len() - 1) as f32;
    Some(QuickScroll {
        y,
        h,
        thumb_y: y + (h - thumb_h) * along,
        thumb_h,
    })
}

pub fn quick_row_top_at(
    canvas: Canvas,
    row: QuickRow,
    selected: QuickRow,
    hidden: &[QuickRow],
) -> f32 {
    let (start, len) = quick_window(canvas, selected, hidden);
    let held = match row.page() == QuickRow::WIFI {
        true => QuickRow::WIFI.len(),
        false => len,
    };
    let rows = QUICK_PITCH * held as f32;
    let top = match row.page() == QuickRow::PLAY_SCREEN {
        // slotPlus: above the help line, which sits just over the slot.
        true => canvas.h - MOUTH_H - HELP_H - PANEL_GAP - rows,
        false => (legend_y(canvas) - rows) / 2.0,
    };
    top + QUICK_PITCH * (row.position(hidden) as f32 - start as f32)
}

pub fn quick_row_top(canvas: Canvas, row: QuickRow, hidden: &[QuickRow]) -> f32 {
    quick_row_top_at(canvas, row, row, hidden)
}

fn push(out: &mut Vec<Draw>, tex: TexId, x: f32, y: f32, w: u32, h: u32) {
    out.push(Draw::Tex {
        x: x.round(),
        y: y.round(),
        w: w as f32,
        h: h as f32,
        tex,
        alpha: 1.0,
    });
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    /// slotPlus: on every page, whichever row is chosen, the labels shown sit below the
    /// clock and battery and above a one-line help, on the RG SP's 640x480 and the TV's.
    #[test]
    fn every_page_keeps_its_rows_between_the_status_bar_and_the_help_line() {
        let pages: [&[QuickRow]; 36] = [
            &QuickRow::MAIN,
            &QuickRow::DEFAULT_CORES,
            &QuickRow::ONLINE,
            &QuickRow::KID,
            &QuickRow::ACHIEVEMENTS,
            &QuickRow::ACHIEVEMENT_SETS,
            &QuickRow::SHELF_LIFE,
            &QuickRow::GENERAL,
            &QuickRow::SYSTEM,
            &QuickRow::NETWORK,
            &QuickRow::ROMM,
            &QuickRow::ROMM_SETUP,
            &QuickRow::ROMM_PAIRED,
            &QuickRow::SHELF_KEYS,
            &QuickRow::COLLECTION_KEYS,
            &QuickRow::CONTROLS,
            &QuickRow::SHORTCUTS,
            &QuickRow::SCREEN,
            &QuickRow::SCREEN_GENERAL,
            &QuickRow::SCREEN_WS,
            &QuickRow::SCREEN_LYNX,
            &QuickRow::SCREEN_GG,
            &QuickRow::SCREEN_NGP,
            &QuickRow::SCREEN_TG16,
            &QuickRow::SCREEN_NDS,
            &QuickRow::SCREEN_PM,
            &QuickRow::SCREEN_PICO8,
            &QuickRow::SCREEN_NES,
            &QuickRow::SCREEN_GBA,
            &QuickRow::SCREEN_GBC,
            &QuickRow::SCREEN_GB,
            &QuickRow::GAME,
            &QuickRow::PLAY,
            &QuickRow::SETTINGS,
            &QuickRow::PLAY_SCREEN,
            &QuickRow::CONTROL_PAGES,
        ];
        // The RG SP, a TV, and the GKD 350H Ultra (its 1600x1440 panel is an 800x720 canvas).
        for canvas in [
            slot_gfx::Canvas::FRAMED,
            slot_gfx::Canvas::of((1280, 720)),
            slot_gfx::Canvas::of((1600, 1440)),
        ] {
            let help = canvas.h - MOUTH_H - HELP_H;
            // The clock and the battery, centred in the plate along the top.
            let status = (crate::hud::PLATE_H + crate::plate::HINT_H as f32) / 2.0;
            const LABEL_H: f32 = MENU_PX;
            for page in pages {
                for &chosen in page.iter() {
                    let (start, len) = quick_window(canvas, chosen, &[]);
                    for &row in &chosen.shown(&[])[start..start + len] {
                        let top = quick_row_top_at(canvas, row, chosen, &[]) + TYPE_DROP;
                        let bottom = top + LABEL_H;
                        assert!(
                            top >= status && bottom <= help,
                            "{row:?} at {top}..{bottom} with {chosen:?} chosen, status to \
                             {status}, help from {help}, {}x{}",
                            canvas.w,
                            canvas.h
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_screen_page_scrolls_its_general_row_and_eight_consoles_above_the_legend() {
        assert!(scrolls(&QuickRow::SCREEN));
        assert!(QuickRow::SCREEN.len() > QUICK_VISIBLE);
        // Whichever row is chosen, it sits in a window that fits between the top and the legend.
        for row in QuickRow::SCREEN {
            let top = quick_row_top(slot_gfx::Canvas::FRAMED, row, &[]);
            assert!(
                top >= 0.0 && top + QUICK_PITCH <= LEGEND_Y,
                "{row:?} at {top}"
            );
        }
    }
}
