use std::collections::{HashMap, HashSet};
use slot_ui::lang::{t, tf};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use slot_gfx::{Canvas, GameLayout, Sizing, OUT_H, OUT_W, WHOLE_TEXTURE};
use slot_input::{Action, Btn, RawEvent, MENU_DOUBLE_TAP_MS, MUTE_CHORD_MS};
use slot_power::{Battery, Charge, LedState, LidPolicy, Power, RepairResult};
use slot_retro::LinkChannel;
use slot_store::{
    format_stamp, parse_stamp, read_slot_state, scan, write_slot_state, BatteryDisplay, BezelPick,
    Blending, Cart, CleanResets, Collection, Core, GbColors, KidMode, N64Overclock, Platform, Recent, Scale,
    Shader, ShelfMode, ShotDir, ShotEntry, SlotState, StateEntry, StateRing, Stretch,
    WallpaperPick, WallpaperTint, BLUE_LIGHT_MAX, BRIGHTNESS_MAX, CONTRAST_MAX, DIM_MAX, FF_SPEEDS,
    RING_MAX, SATURATION_MAX, SUNLIGHT_MAX, VOLUME_MAX,
};
use slot_ui::{
    board_from_shaped, draw_empty_slot, draw_footer, draw_ground, draw_sticker, ease, footer_ink,
    grown, lid_at, lid_from_shaped, lift_of, repeat_gap, shelf_cart_shaped, BezelArt, ClockFaces,
    ClockPicker, ClockRow, ClockScreen, Draw, FfState, GbShell, Guide, Hud, HudKind, Icon,
    LinkBadge, Millis, Placed, Polaroids, PowerChoice, QuickMenu, QuickMenuFaces, QuickRow,
    QuickValue, Refusal, Seats, Shelf, ShotMode, ShotViewer, SlotChrome, TexId, Toast, CART_W,
    CHIP_H, CHIP_W, GBA_SEATS, HINT_EDGE, HOP_LIFT, MOUTH_H, REPEAT_DELAY_MS, SHADOW_H, SHADOW_W,
    TURN_PAD,
};

use crate::art::jobs::{no_art_jobs, ArtEvent, ArtJob, ArtJobs};

// slotPlus 3.4: RetroShelf's part of the app.
#[path = "app_shelf.rs"]
mod shelf;
pub use shelf::PairFor;

// slotPlus 3.4: Pick for Me.
#[path = "app_pick.rs"]
mod pick;
// slotPlus 3.4: Add Game to PokeDaisy.
#[path = "app_daisy.rs"]
mod daisy;
use crate::art::make::Kind as ArtKind;
use crate::audio::Sfx;
use crate::ble::{Ble, BleWant, Heard};
use crate::core_picker::{Chip, CorePicker, Outcome, Picker, Press, Seat};
use crate::fetch_art::{
    stage_at, FetchArt, FetchTex, Landed as ArtLanded, Run as ArtRun, Scene as ArtScene, Stage,
};
use crate::hold_picker::{self, Hold, HoldPicker};
use crate::invite::{best_host, worth_a_look, Advert, Spot};
use crate::invite_card::{InviteCard, InviteFaces};
use crate::link_family::Family;
use crate::link_kind::{link_carried, link_dual, link_kind, serial_option, LinkKind};
use crate::link_radio::{radio_jobs, HostAp, LinkRole, RadioJob, RadioJobs, RadioRole};
use crate::link_screen::LinkSprites;
use crate::link_start::{link_port, LinkFail, LinkProgress, LinkStarter, LinkStep};
use crate::loading_mark::LoadingMark;
use crate::persist::{self, Snapshot};
use crate::print_scene::{print_draws, Cue, PrintArtState, PrintFrame, PrintTextures};
use crate::romm::{no_romm_jobs, PairFail, RommEvent, RommJob, RommJobs};
use crate::server::{ServerNet, ServerPaper, ServerSession};
use crate::stylus::Stylus;
use crate::unwrap_scene::{unwrap_draws, UnwrapScene, UnwrapTextures};
use crate::update::{
    no_update_jobs, Kind, Release, UpdateEvent, UpdateFail, UpdateJob, UpdateJobs,
};
use crate::video_mode::{self, DsLayout, DsPart, DsScreen, DsView, VideoMode};
pub use pick::SPIN_MS;
use slot_store::{
    read_carousel, read_controls, read_shortcuts, write_carousel, write_controls, write_shortcuts,
    Binding, CarouselKeys, Controls, Device, GameButton, Modifier, ShortcutKeys, LID_OFF_MIN,
};

pub const RECORDING: &str = slot_ui::lang::to_translate("Recording");
pub const CLASH_MARK: &str = "!";

#[derive(Copy, Clone, Debug)]
struct BindCapture {
    row: QuickRow,
    menu: bool,
    first: Option<Device>,
}

pub const INSERT_S: f32 = 0.73;
/// slotPlus: how long Wi-Fi has to be back before Download Achievement Sets picks up again
/// after losing the connection.
const RA_SCAN_RESUME_MS: Millis = 10_000;
/// The GKD's GBA Scale choices (the user, 2026-12-10): the largest whole size, one past it, and
/// filling the width with the picture's shape kept.
const GKD_GBA_SCALES: &[Scale] = &[Scale::Integer, Scale::IntegerPlus, Scale::FullScreen];
/// The GKD's Game Boy and Game Boy Color have no SP Screen (the user, 2026-12-10): their
/// picture opens full size, 10x, which is the whole screen.
const GKD_GB_SCALES: &[Scale] = &[Scale::Integer, Scale::Fit];

/// A Game Boy or Game Boy Color game on the GKD: no SP Screen, no Stretch (the user,
/// 2026-12-10), just the whole screen at 10x.
fn gkd_game_boy(platform: Platform) -> bool {
    matches!(platform.hardware(), Platform::Gb | Platform::Gbc)
        && !platform.is_pokedaisy()
        && video_mode::gba_scales_square()
}

/// A Game Boy or Game Boy Color scale as the GKD draws it: SP Screen, the default, becomes
/// Integer. Elsewhere unchanged.
fn gkd_gb_scale(scale: Scale) -> Scale {
    video_mode::gb_scale(scale, video_mode::gba_scales_square())
}
const INSERT_HOLD_S: f32 = 0.28;

pub const SEATED_AT: f32 = INSERT_S - INSERT_HOLD_S;

pub const EJECT_S: f32 = SEATED_AT;

const EJECT_HOLD_S: f32 = 0.35;
/// How long a cart that goes in upside down takes to turn over, before it
/// goes in and after it comes out.
pub const TURN_S: f32 = 0.3;
/// slotPlus (GKD): how long a Satellaview memory pack takes to dock in its adapter cart
/// before the two go in, and to come out of it after they come out.
pub const DOCK_S: f32 = 1.3;
const DS_INSERT_FLY_S: f32 = 1.8;
const DS_PART_S: f32 = 0.3;
const DS_EJECT_FLY_S: f32 = 1.8;
const DS_CLICK_GAP_S: f32 = 0.53;

pub const POWER_ON_S: f32 = 0.22;

const POWER_OFF_S: f32 = 0.16;

const FOOTER_SLIDE_S: f32 = POWER_ON_S;
const GIFT_REACH: i32 = 4;

const BLANK_WARM_S: f32 = 1.5;
const BLANK_DIM: f32 = 0.1;

const VOLUME_STEP: u8 = 5;

const AUTOSAVE_MS: Millis = 60_000;
const PEEK_IN_MS: Millis = 120;
const PEEK_HOLD_MS: Millis = 680;
const PEEK_OUT_MS: Millis = 200;
const RESUME_MS: Millis = 300_000;
const SETTLED_MS: Millis = 10_000;
const BLE_WARM_MS: Millis = 5_000;
const CARD_CHECK_MS: Millis = 2_000;

const BATTERY_CRITICAL: u8 = 5;

const REPAIR_BATTERY_MIN: u8 = 20;

const BATTERY_POLL_MS: Millis = 10_000;
const MENU_REVEAL_MS: Millis = 180;

const CHARGE_POLL_MS: Millis = 1_000;
const HEADPHONES_POLL_MS: Millis = 500;

const BATTERY_LOW: u8 = 20;

pub const UNDO_GRACE_MS: Millis = 30_000;

pub const LINK_LOST_MS: Millis = 2000;

const PLAY_HOLD_MS: Millis = 500;
/// slotPlus Shelf Life: how long B is held on the shelf to wipe a cart, and how long the
/// shine runs across it after.
const WIPE_HOLD_MS: Millis = 600;
/// slotPlus Clean All Carts: how long B is held to confirm it, how short a press backs out
/// instead, and how wide the bar that fills meanwhile is.
pub const CLEAN_ALL_HOLD_MS: Millis = 5000;
const CLEAN_ALL_TAP_MS: Millis = 400;
const CLEAN_ALL_BAR_W: f32 = 260.0;
const WIPE_SHINE_MS: Millis = 450;

/// slotPlus 3.3: how long X is held on a PICO-8 cart to delete it, and how long it takes to
/// fall apart into pixels after.
pub const DELETE_HOLD_MS: Millis = 3000;
pub const CRUMBLE_MS: Millis = 650;
/// The squares a deleted cart breaks into, in screen pixels.
const CRUMBLE_CELL: f32 = 6.0;

/// slotPlus 3.3: a PICO-8 cart being deleted from its shelf: X held on it (it shakes harder
/// as the hold goes on), then falling apart into pixels, then gone from the card.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Deleting {
    /// X held on the cart. `asks` (slotPlus 3.4, Rename & Delete on): a tap renames it, and
    /// a full hold asks first.
    Holding {
        since: Millis,
        stem: String,
        asks: bool,
    },
    /// slotPlus 3.4: "Delete <name>?", waiting for A or B.
    Asking {
        stem: String,
    },
    Crumbling {
        since: Millis,
        stem: String,
    },
}

/// slotPlus 3.4: an X let go sooner than this is a tap, which renames the cart.
const RENAME_TAP_MS: Millis = 400;
/// slotPlus 3.4: X Rename shows only once the cart in front has been left this long with no
/// press, fading in over the next.
const RENAME_HINT_AFTER_MS: Millis = 2000;
const RENAME_HINT_FADE_MS: Millis = 300;

/// slotPlus Shelf Life: a cart being wiped clean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wipe {
    Holding(Millis),
    Shining(Millis),
}

/// slotPlus Shelf Life: how long shrink wrap takes to tear off a cart before it goes in.
pub const TEAR_MS: Millis = 520;
/// How long the cart waits for its film to be drawn before it goes in without the rip.
pub const FILM_WAIT_MS: Millis = 2_500;
/// How many strips the film is torn into down its height, each split a little off-centre.
const TEAR_STRIPS: usize = 14;

/// slotPlus Shelf Life: a cart's shrink wrap being torn off before it goes into the slot.
struct Tear {
    asked: Millis,
    /// When the rip began: not before there's a film to show it with.
    at: Option<Millis>,
    clean: bool,
    cart: Cart,
    /// The film alone, drawn over the bare cart.
    film: Option<TexId>,
}

const SHUTDOWN_SHOW_MS: Millis = 250;

const REPAIR_GAP: u32 = 12;

const CORE_PICKER_RECEDE: f32 = 0.26;

const SLOT_NAME_IN_MS: Millis = 200;
const SLOT_NAME_HOLD_MS: Millis = 1200;
const SLOT_NAME_OUT_MS: Millis = 800;
const SLOT_NAME_ALPHA: f32 = 1.0;
const CORE_PICKER_DIM: f32 = 0.25 / (1.0 - CORE_PICKER_RECEDE);
const LINK_TEXT_Y: f32 = 44.0;
const LINK_LEGEND_Y: f32 = OUT_H as f32 - MOUTH_H;
/// The Lynx hold picker centres its cart above this line, clear of the footer.
const HOLD_CART_FOOT: f32 = OUT_H as f32 - MOUTH_H * 2.0;
const EDIT_DIM: [f32; 4] = [0.043, 0.043, 0.059, 0.38];
const PART_PUSH: f32 = 300.0;
const SIDE_SCALE: f32 = 0.78;
const SIDE_PITCH: f32 = 368.0;
const GLIDE_MS: Millis = 200;
const ENTER_RISE: f32 = 24.0;
const HEADING_Y: f32 = 12.0;
const STACK_BASE: f32 = 344.0;
const STACK_PICKED: f32 = 0.5;
const STACK_SIDE: f32 = 0.38;
const STACK_SIDE_ALPHA: f32 = 0.75;
const STACK_SPREAD: f32 = 16.0;
const STACK_RAISE: f32 = 6.0;
const STACK_TILT: f32 = 6.0;
const NEW_W: f32 = 155.0;
const NEW_H: f32 = 170.0;
const PAIR_GAP: f32 = 120.0;
const TRIO_GAP: f32 = 230.0;
const ROW_GAP: f32 = 262.0;
const ROW_SIDE: f32 = 0.78;
const ROW_SIDE_ALPHA: f32 = 0.8;
const ROW_HELD: f32 = 0.6;
const ROW_BASE: f32 = 350.0;
const ROW_LIFT: f32 = -16.0;
const ROW_NAME_Y: f32 = 364.0;
const PICKED_NAME_Y: f32 = 362.0;
const SIDE_NAME_Y: f32 = 356.0;
const ADD_FLOAT: f32 = 0.34;
const ADD_FLOAT_TOP: f32 = 46.0;
const REMOVE_FLOAT: f32 = 0.42;
const REMOVE_FLOAT_TOP: f32 = 56.0;
const REMOVE_BASE: f32 = 398.0;
const LAST_SCALE: f32 = 0.82;
const LAST_DROP: f32 = 38.0;
const PICK_DIM_ALPHA: f32 = 0.4;
const BUNDLE_MAX: usize = 4;
const BUNDLE_SCALE: f32 = 0.29;
const BUNDLE_SPREAD: f32 = 30.0;
const BUNDLE_BADGE_DX: f32 = 56.0;
const BUNDLE_BADGE_LIFT: f32 = 6.0;

#[derive(Clone, Debug, PartialEq)]
pub struct StudioTex {
    pub faces: Vec<(crate::studio::LabelKind, TexId)>,
    pub bare: TexId,
    pub under: Option<[TexId; 2]>,
    pub w: u32,
    pub h: u32,
    pub hand: Option<HandTex>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HandTex {
    pub blank: TexId,
    pub atlas: TexId,
    pub cap: TexId,
    pub body: TexId,
    pub cap_glow: TexId,
    pub body_glow: TexId,
    pub cell: (u32, u32),
    pub size: (u32, u32),
    pub pens: Vec<[f32; 2]>,
}

const WIFI_SETTLE_MS: Millis = 2_000;
const STUDIO_SLIDE_MS: f32 = 240.0;
const WIFI_SAMPLE_MS: Millis = 5000;
const WIFI_RETRY_MS: Millis = 60_000;
const WIFI_PROBE_MS: Millis = 1_000;
const SUMMARY_WAIT_MS: f64 = 1500.0;
const SLIP_SHUFFLE_PX: f32 = 28.0;
const WRITE_LEAD: f32 = 0.10;
const MARKER_GLOW: f32 = 0.45;
const WRITE_SPAN: f32 = 0.80;
pub const LINK_SCRIM: [f32; 4] = [0.0, 0.0, 0.0, 0.5];
const LINK_LEGEND_GAP: f32 = 40.0;
const LINK_LEGEND_EDGE: f32 = 0.0;

fn link_keys_w(faces: &[(TexId, u32)]) -> f32 {
    faces
        .iter()
        .map(|(_, w)| w.saturating_sub(HINT_EDGE) as f32)
        .sum::<f32>()
        + LINK_LEGEND_GAP * faces.len().saturating_sub(1) as f32
}
const LID_SHADOW_W: f32 = 168.0;
const LID_SHADOW_H: f32 = 18.0;
const LID_SHADOW_DROP: f32 = 27.1;
const LID_SHADOW_ALPHA: f32 = 0.8;
const FACES_WAIT_MS: Millis = 1500;
/// How far the Lynx cart lifts as it turns over on its way up.
const HOLD_FLIP_RISE: f32 = 30.0;

const ALERT_HOLD: f32 = 0.45;
const ALERT_GONE: f32 = 0.9;

const CLOCK_FLOOR: i64 = 1_577_836_800;

pub enum PendingUndo {
    Save {
        stamp: String,
        evicted: Option<(String, Vec<u8>, Vec<u8>)>,
    },
    Load {
        prior: Vec<u8>,
    },
    Reset {
        prior: Vec<u8>,
    },
}

struct LinkSession {
    client_id: u16,
    lost_at: Option<Millis>,
}

struct LinkStarting {
    starter: LinkStarter,
    client_id: u16,
}

struct Prejoin {
    session: u16,
    ap: HostAp,
    starter: Option<LinkStarter>,
    accepted_at: Option<Millis>,
    go_since: Option<Millis>,
}

type GameKnown = (u32, Vec<(Core, u32)>);

struct GameFacts {
    rom: PathBuf,
    rx: std::sync::mpsc::Receiver<Option<GameKnown>>,
    known: Option<GameKnown>,
}

type LinkSpawn = Box<dyn FnMut(RadioRole, u16, bool) -> LinkStarter + Send>;

type BiosList = Vec<(Platform, Core, u32)>;

struct KidBios {
    rx: std::sync::mpsc::Receiver<BiosList>,
    known: Option<BiosList>,
}

struct Reload {
    stem: String,
    role: LinkRow,
    cancelled: bool,
    from: LinkKind,
    from_serial: &'static str,
    fallback: bool,
    join: Option<HostAp>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GameMenu {
    Pick(LinkRow),
    Working {
        role: LinkRow,
        step: LinkStep,
        since: Millis,
    },
    Linked {
        role: LinkRow,
        worked: Millis,
        since: Millis,
        opened: bool,
    },
    Failed {
        role: LinkRow,
        fail: LinkFail,
        worked: Millis,
        since: Millis,
    },
    Unplug {
        role: LinkRow,
        since: Millis,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LinkRow {
    Host,
    Join,
}

impl LinkRow {
    pub const ALL: [LinkRow; 2] = [LinkRow::Host, LinkRow::Join];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn text(self) -> &'static str {
        match self {
            LinkRow::Host => t("Host"),
            LinkRow::Join => t("Join"),
        }
    }

    pub fn role(self) -> LinkRole {
        match self {
            LinkRow::Host => LinkRole::Host,
            LinkRow::Join => LinkRole::Join,
        }
    }

    pub fn client_id(self) -> u16 {
        match self {
            LinkRow::Host => 0,
            LinkRow::Join => 1,
        }
    }

    pub fn other(self) -> LinkRow {
        match self {
            LinkRow::Host => LinkRow::Join,
            LinkRow::Join => LinkRow::Host,
        }
    }

    pub fn from_client_id(id: u16) -> LinkRow {
        if id == 0 {
            LinkRow::Host
        } else {
            LinkRow::Join
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LinkLegend {
    Cancel,
    Mode,
    Swap,
    Link,
    Ok,
    Back,
    EndLink,
}

impl LinkLegend {
    pub const ALL: [LinkLegend; 7] = [
        LinkLegend::Cancel,
        LinkLegend::Mode,
        LinkLegend::Swap,
        LinkLegend::Link,
        LinkLegend::Ok,
        LinkLegend::Back,
        LinkLegend::EndLink,
    ];

    pub fn index(self) -> usize {
        self as usize
    }
}

const ROMM_HOST_SHOWN: usize = 28;
const ROMM_POLL_MS: Millis = 30_000;

pub const LINKED_HOLD_MS: Millis = 1000;

pub const UNPLUG_HOLD_MS: Millis = slot_ui::HUD_MS;

pub const RADIO_BYE_MS: Millis = 250;

pub type NameFace = (String, [(TexId, u32, u32); 2]);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BoxArtFaces {
    pub boxed: Option<(TexId, u32, u32)>,
    pub logo: Option<(TexId, u32, u32)>,
    pub stem: String,
    pub platform: Platform,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BottomSource {
    DsScreen,
    Compositor,
    Black,
}

#[derive(Debug)]
pub enum Phase {
    SetClock {
        picker: ClockPicker,
        seed: i64,
        from_menu: bool,
    },
    Shelf,
    QuickMenu {
        row: QuickRow,
    },
    Inserting {
        cart: String,
        t: f32,
        core_ready: bool,
        resumed: bool,
        clean: bool,
    },
    Playing {
        cart: String,
    },
    Ejecting {
        cart: String,
        t: f32,
    },
    Polaroids {
        cart: String,
    },
    About,
    Doze {
        cart: Option<String>,
    },
    Networks {
        pick: crate::networks::NetPick,
    },
    NetworkScan {
        pick: crate::networks::NetPick,
    },
    NetworkPage {
        ssid: String,
        row: usize,
    },
    RommPair,
    Unwrap {
        stem: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum PairScreen {
    Starting,
    Show { url: String, code: String },
    Failed(PairFail),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PairView {
    pub url: Option<String>,
    pub lines: Vec<(slot_ui::PairSlot, String)>,
}

pub struct PairFaces {
    pub qr: Option<slot_ui::NetFace>,
    pub lines: Vec<(slot_ui::PairSlot, slot_ui::NetFace)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyboardFor {
    Password {
        ssid: String,
        hidden: bool,
    },
    CollectionName,
    NetworkName,
    /// slotPlus: the RetroAchievements page's account.
    AchievementsUser,
    AchievementsPassword,
    RommServer,
    RommPort,
    Nickname,
    /// slotPlus 3.4: a cart's name on the shelf.
    CartName {
        platform: Platform,
        stem: String,
    },
}

pub struct NetLegends {
    pub join: [(TexId, u32); 2],
    pub scan: [(TexId, u32); 2],
    pub cancel: [(TexId, u32); 2],
    pub connect: [(TexId, u32); 2],
    pub retry: [(TexId, u32); 2],
    pub disconnect: [(TexId, u32); 2],
    pub forget: [(TexId, u32); 2],
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Rack {
    Recents,
    Favorites,
    Collection(usize),
    Of(Platform),
    AllGames,
    /// slotPlus 3.4: the games that can be added to the PokeDaisy shelf, while its reel is up.
    Adding,
}

impl Rack {
    fn platform(self) -> Option<Platform> {
        match self {
            Rack::Of(p) => Some(p),
            Rack::Recents
            | Rack::Favorites
            | Rack::Collection(_)
            | Rack::AllGames
            | Rack::Adding => None,
        }
    }

    fn key(self) -> String {
        match self {
            Rack::Recents => "recents".into(),
            Rack::Favorites => "favorites".into(),
            Rack::Collection(i) => format!("collection/{i}"),
            Rack::Of(p) => p.dir_name().to_ascii_lowercase(),
            Rack::AllGames => slot_store::KID_SHELF_ALL.into(),
            // Its wallpaper is the PokeDaisy shelf's.
            Rack::Adding => Platform::PdGba.dir_name().to_ascii_lowercase(),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Rack::Recents => t("Recents"),
            Rack::Favorites => t("Favorites"),
            Rack::Collection(_) => "",
            Rack::Of(p) => p.name(),
            Rack::AllGames => t("All Games"),
            Rack::Adding => t("Add to PokeDaisy"),
        }
    }
}

const RECENTS_AT: usize = 0;
const FAVORITES_AT: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
enum UpdateState {
    Checking,
    Available(Vec<Release>, usize),
    Battery(Release),
    UpToDate,
    /// slotPlus: switching to the other edition, waiting for A.
    Switch(Release),
    Downloading(Release, u64),
    Cancelling(Release, u64),
    Closing(Release),
    Failed(UpdateFail),
    CheckFailed,
    Notice(NetNotice),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NetNotice {
    Password,
    ServerFailed,
    NoNetwork,
    RommNoServer,
    RommPort,
    /// slotPlus 3.4.1: linking RetroShelf needs the clock: without it the server's
    /// certificate can't be checked.
    NoClock,
}

#[derive(Debug, Clone, Copy)]
pub struct UpdateCart {
    pub cart: TexId,
    pub interior: TexId,
    pub face: TexId,
}

#[derive(Debug, Clone, Copy)]
pub struct UpdateScene {
    /// By `Kind::index`.
    pub carts: [UpdateCart; 3],
    pub chip: TexId,
    pub board: TexId,
    pub logo: (TexId, u32, u32),
    pub logo_ground: [f32; 4],
}

/// slotPlus: where the rows whose new-in-this-version dot has been cleared are kept: the
/// version the dots are for (`QuickRow::NEW_FOR`), then a row a line.
const SEEN_NEW_FILE: &str = "new-seen";
/// slotPlus: how long the pointer rests on a dotted row before its dot goes.
pub const NEW_HOVER_MS: Millis = 5_000;

/// slotPlus: the rows whose dot has been cleared, or none when the card's list was for
/// another version's new rows.
fn read_seen_new(root: &Path) -> Vec<QuickRow> {
    let text = std::fs::read_to_string(root.join("Config").join(SEEN_NEW_FILE)).unwrap_or_default();
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some(QuickRow::NEW_FOR) {
        return Vec::new();
    }
    lines
        .filter_map(|l| {
            QuickRow::ALL
                .into_iter()
                .find(|r| format!("{r:?}") == l.trim())
        })
        .collect()
}

/// slotPlus 3.3.3: clear cyan, labelled slotPlus (`assets/update_cart.png`); slot's was purple.
pub fn update_cart() -> Cart {
    shelled([0x3f, 0xc9, 0xe4], slot_store::ShellFinish::Clear)
}

pub fn baseos_cart() -> Cart {
    shelled([0x1b, 0x1b, 0x1e], slot_store::ShellFinish::Solid)
}

pub fn cart_for(kind: Kind) -> Cart {
    match kind {
        Kind::Slot => update_cart(),
        Kind::BaseOs | Kind::BasedOs => baseos_cart(),
    }
}

fn shelled(colour: [u8; 3], finish: slot_store::ShellFinish) -> Cart {
    Cart {
        platform: Platform::Gba,
        stem: String::new(),
        rom: PathBuf::new(),
        label: None,
        title: String::new(),
        code: String::new(),
        shell: Some(slot_store::ShellChoice {
            outline: slot_store::Outline::Auto,
            colour,
            finish,
            back: None,
        }),
        tags: Vec::new(),
    }
}

const UPDATE_DROP_MS: Millis = 500;
const UPDATE_BOB_MS: f32 = 2800.0;
const UPDATE_BOB_PX: f32 = 7.0;
const UPDATE_SWAY: f32 = 0.8 * std::f32::consts::PI / 180.0;
const UPDATE_OVERSHOOT: f32 = 1.2;
const UPDATE_CHECK_Y: f32 = 170.0;
const UPDATE_PAIR_SCALE: f32 = 0.88;
const UPDATE_PAIR_GAP: f32 = 24.0;
const UPDATE_PAIR_SIDE: f32 = 0.78;
const UPDATE_BACK_MS: f32 = 350.0;
const UPDATE_TITLE_Y: f32 = 30.0;
const TARNISH: [f32; 3] = [0.24, 0.22, 0.16];
const TARNISH_ALPHA: f32 = 0.68;
const UPDATE_HOLD_MS: Millis = 300;
const UPDATE_SWAP_PAUSE_MS: Millis = 1000;
/// slotPlus 3.4: the shelf's own daily look for a newer version waits this long after slot starts.
const QUIET_CHECK_AFTER_MS: Millis = 60_000;
const UPDATE_BLINK_MS: Millis = 400;

/// slotPlus: what Download Achievement Sets asks of the achievements worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaScanCommand {
    /// Sets for games without one on the card.
    Start,
    /// Every set again (X, Refresh All).
    Refresh,
    Stop,
}

/// slotPlus 3.3: how long after the lid shuts on Play-On its shoulder buttons start working.
const LID_KEYS_AFTER_MS: Millis = 1_500;
/// slotPlus 3.3: how long a song paused from the lid keeps the handheld awake for the press
/// that plays it again, before it sleeps as a shut lid would.
const LID_PAUSE_MS: Millis = 10 * 60 * 1_000;

pub struct App {
    phase: Phase,
    shelves: Vec<(Rack, Shelf)>,
    collections: Vec<Collection>,
    shelf_at: usize,
    orphaned: Vec<TexId>,
    /// slotPlus Shelf Life: what the card remembers about each game.
    play_log: slot_store::PlayLog,
    play_held: Option<Millis>,
    wipe: Option<Wipe>,
    /// slotPlus 3.3: a PICO-8 cart being deleted (X held), and the X Delete / Deleting...
    /// hints for the footer, dark and light ink.
    deleting: Option<Deleting>,
    delete_hint_faces: Option<[[(TexId, u32); 3]; 2]>,
    /// slotPlus 3.4: "Delete <name>?", and B Keep / A Delete in dark and light ink.
    delete_ask: Option<(TexId, u32, u32)>,
    delete_ask_legends: Option<[[(TexId, u32); 2]; 2]>,
    /// slotPlus 3.4: Add Game to PokeDaisy, and its legends: B Back / A Add on the reel,
    /// B Cancel / X Copy / A Move under the question.
    daisy: daisy::DaisyAdd,
    daisy_legends: Option<[[(TexId, u32); 5]; 2]>,
    tear: Option<Tear>,
    /// Whether anything is drawing cart faces, so a tear can be shown at all.
    shows_tears: bool,
    /// slotPlus: Kid Mode's play allowance: the part of a second counted but not yet
    /// added, and whether the five-minute warning has been shown today.
    kid_frac: f32,
    kid_warned: bool,
    /// slotPlus 3.4: the five-minute bedtime warning has been shown.
    kid_bed_warned: bool,
    /// slotPlus 3.4: the cart switcher, open over a paused game.
    switcher: Option<CartSwitcher>,
    /// slotPlus 3.4: a swap under way: the Recents seat of the cart going in, the old and new
    /// carts' systems (for the bespoke slots), and when the old cart was out.
    swap: Option<Swap>,
    /// slotPlus 3.4: a swap's cart is going in; once it plays, see `swap_home_tick`.
    swap_home: bool,
    /// slotPlus 3.4: the switcher's title (the chosen game's name), and its legends, B Back
    /// and A Swap, in dark and light ink.
    switcher_title: Option<(TexId, u32, u32)>,
    /// slotPlus 3.4: the chosen cart's resume picture, loaded by the frontend.
    switcher_peek: Option<(TexId, u32, u32)>,
    switcher_legends: Option<[[(TexId, u32); 2]; 2]>,
    held_dir: Option<(Btn, Millis, usize)>,
    refusal: Option<Refusal>,
    refused_from: Option<f32>,
    alert_face: Option<TexId>,
    shutdown_faces: Vec<(TexId, u32, u32)>,
    repair_faces: Vec<(TexId, u32, u32)>,
    /// slotPlus 3.3: a core, or on the Splore cart how PICO-8 draws its screen.
    core_picker: Option<Picker<Seat>>,
    hold_picker: Option<HoldPicker>,
    edit: Option<crate::editing::Edit>,
    picking_faces: Option<[[(TexId, u32); 8]; 2]>,
    heading_face: Option<(TexId, u32, u32)>,
    glide: Option<(f32, Millis)>,
    leaving: Option<(Leaving, Millis)>,
    press: Option<(Btn, Millis)>,
    name_faces: Vec<NameFace>,
    add_faces: Option<([(TexId, u32); 2], usize)>,
    count_badge: Option<((TexId, f32, f32), usize)>,
    core_board_face: Option<TexId>,
    core_interior_face: Option<TexId>,
    core_lid_face: Option<TexId>,
    /// slotPlus: the lid is shut on the music cart, which plays on with the screen off.
    music_dark: bool,
    /// slotPlus 3.3: when it was shut, so the shoulder buttons wait a moment after.
    music_dark_at: Millis,
    /// slotPlus 3.3: when the song was found paused from the lid.
    music_paused_at: Option<Millis>,
    /// slotPlus: when the heartbeat that keeps `lid.sh` from powering off under Play-On
    /// was last written, while the lid is shut on it.
    lid_awake_at: Option<Millis>,
    core_faces_for: Option<(Platform, String)>,
    core_socket_faces: Vec<TexId>,
    core_chip_faces: Vec<TexId>,
    core_blank_chip_face: Option<TexId>,
    core_gb_socket_faces: Vec<TexId>,
    core_gb_chip_faces: Vec<TexId>,
    core_gb_blank_chip_face: Option<TexId>,
    core_chip_shadow_face: Option<TexId>,
    core_legend_faces: [Vec<(TexId, u32)>; 2],
    game_menu: Option<GameMenu>,
    link_sprites: Option<LinkSprites>,
    link_shot: Option<TexId>,
    link_hardware: LinkKind,
    last_role: LinkRow,
    link_choices: HashMap<String, LinkKind>,
    link_loaded: Option<&'static str>,
    link_reload: Option<(String, &'static str)>,
    reload: Option<Reload>,
    link_core: Option<Core>,
    link_kind_once: Option<LinkKind>,
    invite_return: Option<crate::editing::Seat>,
    join_later: Option<Heard>,
    switch_back: bool,
    reloading_back: bool,
    joined_link: bool,
    radio_bye: Option<Millis>,
    link_menu_faces: Vec<(TexId, u32, u32)>,
    link_linked_face: Option<(TexId, u32, u32)>,
    link_step_faces: Vec<(TexId, u32, u32)>,
    link_fail_faces: Vec<(TexId, u32, u32)>,
    link_fail_wireless_faces: Vec<Option<(TexId, u32, u32)>>,
    link_fail_hint_faces: Vec<Option<(TexId, u32, u32)>>,
    link_legend_faces: Vec<(TexId, u32)>,
    starting: Option<LinkStarting>,
    link_transport: Option<(u16, Box<dyn LinkChannel>)>,
    restarting: bool,
    relaunching: bool,
    /// slotPlus 3.3: the program slot is to step aside for, once it has saved.
    hand_off: Option<HandOff>,
    /// slotPlus 3.3: when Splore was all the way in, waiting for Wi-Fi.
    splore_since: Option<Millis>,
    repairing: bool,
    repair_prompt: bool,
    reset_prompt: Option<QuickRow>,
    /// slotPlus 3.3: Default Cores asks before a system's every cart, now and later, changes core.
    default_core_prompt: Option<(Platform, Core)>,
    /// slotPlus (GKD): arqSNES refused a game for want of a chip's firmware: the game, and the
    /// file missing from the BIOS folder. Asks whether to play the cart on Snes9x.
    firmware_prompt: Option<MissingFirmware>,
    firmware_legends: Vec<(TexId, u32, u32)>,
    /// The player said yes: the cart goes in again once it is back on the shelf.
    firmware_relaunch: bool,
    /// slotPlus 3.3: the shelf picker (#49): the shelves it lists (where each lands) and the one
    /// chosen.
    shelf_picker: Option<(Vec<usize>, usize)>,
    /// slotPlus 3.3: its rows' faces, for the rows `shelf_picker_rows` gave.
    shelf_picker_faces: Vec<slot_ui::shelf_picker::ShelfRowFaces>,
    /// slotPlus 3.3: that prompt's Cancel and Change legends.
    default_core_legends: Vec<(TexId, u32, u32)>,
    /// slotPlus 3.3: that prompt's title and detail, drawn for the system and core asked about.
    default_core_text: Option<[(TexId, u32, u32); 3]>,
    reset_faces: Vec<(TexId, u32, u32)>,
    delete_prompt: bool,
    delete_faces: Vec<(TexId, u32, u32)>,
    act_at: Millis,
    root: Option<PathBuf>,
    state: SlotState,
    left_stick: bool,
    /// slotPlus 3.4: BaseOS can set the panel's refresh rate (1.6 on, on the panel).
    panel_rate: bool,
    controls: Controls,
    capture: Option<BindCapture>,
    plugged_face: Option<TexId>,
    binding_faces: HashMap<String, [(TexId, u32, u32); 2]>,
    carousel: CarouselKeys,
    shortcuts: ShortcutKeys,
    vol_before: Vec<(u8, bool, Millis)>,
    snapshot: Option<Box<dyn Snapshot>>,
    core: Core,
    colour_pending: Option<bool>,
    palette_live: bool,
    /// slotPlus 3.3: whether the game in play started on armGBA's Game Boy Color (the palette
    /// was Auto) rather than an original Game Boy (`palette_waits`).
    palette_started_coloured: bool,
    /// slotPlus 3.3: whether the game in play can run on mGBA's Super Game Boy, and whether it
    /// did (`palette_waits`).
    palette_takes_sgb: bool,
    palette_started_sgb: bool,
    palette_pending: Option<GbColors>,
    sunlight_manual: Option<u8>,
    link_player: Option<u8>,
    join_target: Option<HostAp>,
    ble: Box<dyn Ble>,
    ble_on: bool,
    ble_warm: bool,
    ble_warm_at: Option<Millis>,
    heard: HashMap<u16, Heard>,
    first_heard: HashMap<u16, Millis>,
    session: Option<u16>,
    hosted: Option<HostAp>,
    join_wait: Option<Millis>,
    facts: Option<GameFacts>,
    link_spawn: LinkSpawn,
    prejoin: Option<Prejoin>,
    invite: Option<InviteCard>,
    ignored: HashSet<u16>,
    finder: Option<crate::invite_find::GameFinder>,
    looked: HashMap<u16, Option<String>>,
    finding: Option<(u16, u32)>,
    kid_listening: bool,
    kid_bios: Option<KidBios>,
    invite_faces: Option<InviteFaces>,
    platform: Platform,
    named_core: bool,
    video_mode: VideoMode,
    /// A DS game's view of its two screens.
    ds_view: DsView,
    /// The DS stylus while R2 is held, and where it was last left.
    stylus: Option<Stylus>,
    stylus_at: (f32, f32),
    portrait: bool,
    /// The size of the frame the core last drew.
    shown: (u32, u32),
    /// slotPlus 3.3: where PokeDaisy said its game is in that frame; None while it shows its
    /// companion or quick menu (and from a core that never says).
    pd_game_rect: Option<[u32; 4]>,
    link: Option<LinkSession>,
    sfx: Option<Sfx>,
    polaroids: Option<Polaroids>,
    pending: Option<(PendingUndo, Millis)>,
    legend_faces: Vec<TexId>,
    undo_face: Option<TexId>,
    clock_faces: Option<ClockFaces>,
    clock_legends: Option<[[(TexId, u32); 6]; 2]>,
    clock_title: Option<(TexId, u32, u32)>,
    quick_menu_faces: Option<QuickMenuFaces>,
    quick_clock_faces: Option<[(TexId, u32, u32); 2]>,
    quick_wallpaper_faces: Option<[(TexId, u32, u32); 2]>,
    quick_network_faces: Option<[(TexId, u32, u32); 2]>,
    quick_romm_faces: [Option<[(TexId, u32, u32); 2]>; 6],
    quick_kid_shelf_faces: Option<[(TexId, u32, u32); 2]>,
    quick_nickname_faces: Option<[(TexId, u32, u32); 2]>,
    /// slotPlus 3.4: the languages on the card (English, built in, isn't among them), and the
    /// Language row's value.
    languages: Vec<slot_ui::lang::Language>,
    /// slotPlus 3.4: the language Left/Right has stepped to on System → Language, waiting for A.
    language_pending: Option<String>,
    quick_language_faces: Option<[(TexId, u32, u32); 2]>,
    kid_faces: Vec<(TexId, u32, u32)>,
    /// slotPlus Clean All Carts: the prompt is up (`Some`), and since when B has been held.
    clean_all: Option<Option<Millis>>,
    /// The prompt's lines, its two legends, then the held countdown's lines: "Keep holding
    /// B" and 5 down to 1.
    clean_all_faces: Vec<(TexId, u32, u32)>,
    kid_prompt: Option<KidMode>,
    kid_unlocked: bool,
    kid_toast_due: bool,
    kid_lock_on_close: bool,
    seated_platform: Option<Platform>,
    kid_icon_faces: Option<[(TexId, u32, u32); 2]>,
    pub romm: crate::romm::RommConf,
    quick_palette_faces: Option<[(TexId, u32, u32); 2]>,
    quick_bezel_faces: [Option<[(TexId, u32, u32); 2]>; 10],
    quick_overlay_faces: [Option<[(TexId, u32, u32); 2]>; 4],
    overlay_cache: std::sync::Mutex<Vec<OverlayScan>>,
    game_bezel: Option<TexId>,
    bezel_column: Vec<u8>,
    in_game_menu: Option<QuickRow>,
    /// slotPlus: wired controllers plugged in now.
    pads: u32,
    /// slotPlus: the rows whose new-in-this-version dot has been cleared, kept on the card,
    /// and the dotted row the pointer is resting on, since when.
    seen_new: Vec<QuickRow>,
    /// slotPlus 3.4: what the shelf's daily look for a newer version found, and whether one is
    /// running (its answer goes to no screen unless Check for Updates is opened meanwhile).
    update_notice: crate::update::Notice,
    quiet_checking: bool,
    new_hover: Option<(QuickRow, Millis)>,
    footer: f32,
    footer_row: Option<QuickRow>,
    states_from_menu: bool,
    menu_tap: Option<(Millis, Option<QuickRow>)>,
    tint_peek: Option<Millis>,
    /// slotPlus (GKD): the system whose Play page is open from the shelf (Settings → Play).
    play_system: Option<Platform>,
    sticker_face: Option<(TexId, u32, u32)>,
    /// slotPlus: the credits under the About sticker.
    sticker_credits: Option<(TexId, u32, u32)>,
    ground: Option<TexId>,
    ground_w: u32,
    blur: Option<TexId>,
    wallpaper: Option<TexId>,
    random_wallpaper: Option<Option<String>>,
    shelf_wallpaper: Option<String>,
    collection_wallpaper: Option<String>,
    collection_pngs: Vec<String>,
    battery_percent: slot_ui::Printed,
    bolt: Option<TexId>,
    hud_bolt: Option<TexId>,
    slot_faces: Option<(TexId, TexId)>,
    /// The systems with a cart slot of their own: back, front and plugged.
    /// Each system's own cart slot, and whether its plastic is pale.
    bespoke_slots: Vec<(Platform, [TexId; 3], bool)>,
    /// slotPlus (GKD): the Disk System drive's strips (inside, face, plugged), and its
    /// movement: whether it is wanted up, since when, and how far up it was then.
    drive_slot: Option<[TexId; 3]>,
    /// slotPlus (GKD): the Satellaview adapter cart a memory pack docks in to go in.
    bsx_adapter: Option<TexId>,
    /// slotPlus (GKD): the 32X a 32X cart docks in to go in.
    x32_adapter: Option<TexId>,
    /// slotPlus: the game being played has screen settings of its own: `state` holds them
    /// while it plays, and this the shelf's, to go back in when it stops (and to the card).
    game_screen: Option<GameScreen>,
    /// slotPlus: the Turbo shortcut was pressed at this time and waits for a button.
    turbo_pick: Option<Millis>,
    /// slotPlus: the core's buttons whose turbo is on (`ButtonMask` bits), for this game.
    turbo_bits: u16,
    /// The game they are on for, and the button whose press picked one, kept from the game.
    turbo_game: Option<String>,
    turbo_swallow: Option<Btn>,
    /// When SELECT went down, while it is still held (the in-game Screen page's 3-second hold).
    select_held: Option<Millis>,
    /// The two notes at the top of the in-game Screen page: whole shelf, this game only.
    scope_faces: Option<[(TexId, u32, u32); 2]>,
    drive_move: (bool, Millis, f32),
    /// The charging bolt in the dark and the light theme's ink, for a slot of
    /// a system's own that keeps neither theme.
    bolts: Option<[TexId; 2]>,
    shelf_platform: slot_ui::Printed,
    shelf_title: slot_ui::Printed,
    name_pending: bool,
    slot_letter: Option<char>,
    shelf_named: Option<Millis>,
    shelf_clock: slot_ui::Printed,
    hud: Hud,
    screen: f32,
    blank_s: f32,
    lift: f32,
    sp_strip: Option<TexId>,
    eject_overlay: f32,
    panel: (u32, u32),
    game_ready: bool,
    clock: f64,
    power: Option<Power>,
    dozed_at: Millis,
    woke_on_press: bool,
    /// The picture is on a TV over HDMI: the lid does nothing.
    external_display: bool,
    autosave_at: Millis,
    resume_at: Millis,
    loading: Option<LoadingMark>,
    marked: bool,
    playing_since: Option<Millis>,
    pending_save: Option<std::thread::JoinHandle<()>>,
    eject_write: Option<std::thread::JoinHandle<bool>>,
    two_panels: bool,
    bottom_lit: Option<bool>,
    ds_slot_faces: Option<(TexId, TexId)>,
    box_art: Option<BoxArtFaces>,
    ds_landed: Option<f64>,
    card_writes: Arc<crate::card_log::CardWrites>,
    resume_unread: bool,
    card_read_only: bool,
    card_check_at: Millis,
    battery_at: Millis,
    charge_at: Millis,
    headphones: bool,
    headphones_at: Millis,
    battery: Option<Battery>,
    last_led: Option<LedState>,
    powering_off: bool,
    radio: Box<dyn RadioJobs>,
    update_jobs: Box<dyn UpdateJobs>,
    art_jobs: Box<dyn ArtJobs>,
    romm_jobs: Box<dyn RommJobs>,
    /// slotPlus 3.4: RetroShelf's worker, settings, session and queue.
    shelf_jobs: crate::retroshelf::ShelfJobs,
    shelf: shelf::Shelf,
    /// Which service the pairing screen is linking.
    pair_for: PairFor,
    /// slotPlus 3.4: Pick for Me's spin, and its generator.
    spin: Option<pick::Spin>,
    /// slotPlus 3.4: the game in play has badges still to fetch, which keeps Wi-Fi up.
    badges_wanted: bool,
    /// slotPlus 3.4: when the last press came, and the cart in front since, for X Rename.
    rested_at: Millis,
    rested_on: Option<(Platform, String)>,
    pick_seed: u64,
    romm_poll_at: Millis,
    romm_open: bool,
    romm_carts: Option<Vec<Cart>>,
    romm_gifts: Vec<(Platform, String)>,
    gifts: crate::romm::Gifts,
    /// slotPlus 3.3: games just arrived on the card, for their achievement sets.
    arrivals: Vec<PathBuf>,
    unwrap_scene: Option<UnwrapScene>,
    unwrap_tex: Option<UnwrapTextures>,
    romm_note: Option<String>,
    romm_online: bool,
    pair_screen: PairScreen,
    pair_faces: Option<PairFaces>,
    fetch_art: Option<FetchArt>,
    wifi_held: bool,
    wifi_boot_blocked: bool,
    wifi_probe: Option<(PathBuf, Millis)>,
    core_stale: bool,
    studio_saving: Option<String>,
    studio_write: Option<(std::thread::JoinHandle<bool>, Box<crate::studio::Studio>)>,
    studio_hex: Option<(String, crate::studio_view::Style)>,
    wifi_wanted_at: Option<Millis>,
    wifi: Option<(crate::wifi::Wifi, std::time::Instant, Millis)>,
    joined_hidden: Option<(String, bool)>,
    wifi_bars: u8,
    wifi_faces: Option<[[slot_ui::NetFace; 4]; 2]>,
    /// The RetroAchievements sync mark beside the shelf's clock.
    achievement_sync: Option<slot_ui::SyncIndicator>,
    /// slotPlus: Download Achievement Sets: the worker's last report, whether it has been
    /// asked to start, and the start (true) or stop (false) waiting for the session.
    ra_scan: slot_achievements::ScanReport,
    ra_scan_started: bool,
    ra_scan_command: Option<RaScanCommand>,
    /// slotPlus: when this visit's scan ended with the connection lost while Wi-Fi is up
    /// again, so it picks up again by itself after `RA_SCAN_RESUME_MS`.
    ra_scan_lost_at: Option<Millis>,
    /// slotPlus: what earlier runs this visit downloaded (new sets, badges), so the counts
    /// carry on across a pick-up rather than starting again from 0.
    ra_scan_carry: (usize, usize),
    /// slotPlus: X "Refresh All", in footer ink for dark and light shelves.
    ra_refresh_legend: Option<[(TexId, u32); 2]>,
    /// slotPlus: the ROMs with a downloaded set, and the gold trophy shown over them.
    achievement_sets: std::sync::Arc<std::collections::HashSet<PathBuf>>,
    /// slotPlus: the beaten and mastered games, for the stamps on the carts' fronts.
    achievement_awards:
        std::sync::Arc<std::collections::HashMap<PathBuf, slot_achievements::Award>>,
    trophy_face: Option<(TexId, u32, u32)>,
    /// The RetroAchievements page's view of the card's settings.
    achievement_settings: slot_achievements::Settings,
    achievements_changed: bool,
    quick_achievement_faces: [Option<[(TexId, u32, u32); 2]>; 8],
    wifi_sampled: Millis,
    wifi_scanning: bool,
    keyboard: Option<(slot_ui::Keyboard, KeyboardFor)>,
    keyboard_tex: Option<slot_ui::KeyboardTex>,
    net_lines: Vec<slot_ui::NetLine>,
    net_message: Option<slot_ui::NetFace>,
    net_icons: Option<slot_ui::NetIcons>,
    net_legends: Option<NetLegends>,
    forget_prompt: bool,
    forget_faces: Vec<(TexId, u32, u32)>,
    forgotten: Option<String>,
    collection_said: Option<(u64, String)>,
    studio_art: Option<crate::art::jobs::StudioArt>,
    studio_fetched: bool,
    studio_stale: usize,
    studio_session: u64,
    studio_tex: Option<StudioTex>,
    studio_chips: Option<(TexId, u32, u32)>,
    studio_text: std::collections::HashMap<(String, crate::studio_view::Style), (TexId, u32, u32)>,
    studio_legends: std::collections::HashMap<(crate::studio::Legend, bool, bool), (TexId, u32)>,
    studio_opened: Millis,
    studio_closing: Option<Millis>,
    studio_shelf_face: Option<TexId>,
    studio_shelf_under: [Option<TexId>; 2],
    studio_from: [f32; 4],
    studio_liner: Option<TexId>,
    studio_disc: Option<TexId>,
    studio_printer: Option<TexId>,
    studio_scene: Option<crate::studio::ApplyScene>,
    studio_writing: Option<f64>,
    studio_marker: Option<(bool, f64)>,
    studio_slips: Vec<crate::studio::Slip>,
    studio_prints: u32,
    studio_shuffled: f64,
    studio_picked: Option<(crate::studio::LabelKind, f64)>,
    studio_repeat: (Option<Btn>, Millis, u32),
    studio_applied: bool,
    studio: Option<crate::studio::Studio>,
    server: Option<ServerSession>,
    server_net: ServerNet,
    print_cues: Vec<Cue>,
    /// slotPlus: a game's achievement set coming out of the printer.
    set_print: Option<crate::set_print::SetPrint>,
    /// slotPlus: the opened cart's game has its achievement set on the card.
    core_has_set: bool,
    rescanned: bool,
    stale_labels: Vec<Cart>,
    fetch_landed: Vec<ArtLanded>,
    fetch_relabeled: usize,
    art_pending: usize,
    fetch_faces_required: bool,
    fetch_tex: Vec<(Platform, String, FetchTex)>,
    fetch_example_tex: Option<[(TexId, u32, u32); 2]>,
    fetch_legends: Option<[[(TexId, u32); 5]; 2]>,
    fetch_text: Vec<(TexId, u32, u32)>,
    fetch_paper: Option<TexId>,
    update: Option<UpdateState>,
    update_busy: bool,
    update_at: Millis,
    update_sounded: bool,
    update_faces: Vec<(TexId, u32, u32)>,
    update_legends: Option<[(TexId, u32); 3]>,
    update_scene: Option<UpdateScene>,
    update_picker: Option<CorePicker>,
    update_seat_at: Option<Millis>,
    update_offers: Vec<Release>,
    /// slotPlus: the other edition's build on the latest release, from the last check.
    other_edition: Option<Release>,
    update_back: bool,
    update_sockets: Vec<TexId>,
    update_chips: Vec<TexId>,
    state_writer: crate::state_writer::StateWriter,
    shot_writer: crate::shot_writer::ShotWriter,
    shot_wanted: bool,
    /// slotPlus 3.4: MENU + R2 asked for a picture of the whole screen (`Screenshots/Slot/`).
    whole_shot_wanted: bool,
    last_shot: Option<i64>,
    shot_listing: Option<std::sync::mpsc::Receiver<Vec<ShotEntry>>>,
    has_states: bool,
    has_shots: bool,
    shot_viewer: Option<ShotViewer>,
    delete_shot_faces: Vec<(TexId, u32, u32)>,
    shot_hint_faces: Vec<TexId>,
    shot_opens: u64,
    shot_tick_face: Option<(TexId, u32, u32)>,
    delete_shot_text: Option<[(TexId, u32, u32); 2]>,
    has_guide: bool,
    guide: Option<(Guide, PathBuf)>,
    guide_hint_faces: Vec<TexId>,
    guide_help_face: Option<((TexId, u32, u32), TexId)>,
    /// slotPlus (GKD): the handheld's stick, as a game's analog stick (`set_stick`).
    stick: (i16, i16),
}

const FACE_AHEAD: i32 = 8;
const LETTER_REPEAT_MS: Option<Millis> = None;
const FACE_KEEP: i32 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FaceWant {
    pub shelf: usize,
    pub index: usize,
    pub on_screen: bool,
}

fn retain_headers(carts: &[Cart]) {
    let roms: Vec<std::path::PathBuf> = carts.iter().map(|c| c.rom.clone()).collect();
    slot_store::header_index::retain(&roms);
}

fn shelves_of(carts: Vec<Cart>, collections: usize) -> Vec<(Rack, Shelf)> {
    let mut rows: Vec<(Rack, Vec<Cart>)> = [Rack::Recents, Rack::Favorites]
        .into_iter()
        .chain((0..collections).map(Rack::Collection))
        // slotPlus: the PokeDaisy shelf's three systems share one shelf, `PdGba`'s.
        .chain(
            Platform::ALL
                .iter()
                .filter(|p| p.shelf() == **p)
                .map(|p| Rack::Of(*p)),
        )
        .chain([Rack::AllGames, Rack::Adding])
        .map(|r| (r, Vec::new()))
        .collect();
    for cart in carts {
        let rack = Rack::Of(cart.platform.shelf());
        if let Some((_, row)) = rows.iter_mut().find(|(r, _)| *r == rack) {
            row.push(cart);
        }
    }
    rows.into_iter()
        .map(|(rack, carts)| (rack, Shelf::new(carts)))
        .collect()
}

const SHELF_FALLBACK_WALLPAPER: &str = "default";
/// slotPlus Core: where its own wallpapers ship, under `System/`.
const CORE_WALLPAPERS: &str = "wallpapers";

/// slotPlus Core: Fast Forward's one speed when it's on: 4×, in quarters.
const CORE_FF_SPEED: u8 = 16;

/// slotPlus 3.3: how long Splore waits in the slot for Wi-Fi before PICO-8 starts anyway.
const SPLORE_WIFI_WAIT_MS: Millis = 10_000;

/// slotPlus 3.3: a program slot steps aside for, saving first and starting again after.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandOff {
    /// The player's own PICO-8, in Splore, its screen 3x (integer) or at the panel's full
    /// height (`fill`).
    Splore { fill: bool },
    /// The player's own PICO-8 playing one cart from the shelf, its screen as for Splore.
    Cart { rom: PathBuf, fill: bool },
}

/// slotPlus Core: the rows it leaves out, each set for you (`App::pin_core`) or left unused.
/// See the project's "SlotPlus Core definition".
/// slotPlus: how long SELECT is held on the in-game Screen page to switch between the whole
/// shelf and this game only.
const SCOPE_HOLD_MS: f32 = 3000.0;

/// slotPlus 3.4: the cart switcher, which shows the Recents shelf over the paused game:
/// where Recents was before it opened, to put it back.
struct CartSwitcher {
    before: usize,
    /// The Recents seat chosen, and since when.
    hover: (usize, Millis),
    /// The picture of the chosen cart's resume state, once it has been chosen for
    /// `PEEK_AFTER_MS`: the seat it is for, and the file, if it has one.
    peek: Option<(usize, Option<std::path::PathBuf>)>,
}

/// slotPlus 3.4: how long a cart is chosen in the switcher before the picture of where it would
/// pick up fades in, and how long the fade takes.
const PEEK_AFTER_MS: Millis = 1500;
const PEEK_FADE_MS: Millis = 300;

/// slotPlus 3.4: a swap from the cart switcher: the Recents seat of the cart going in, the
/// systems whose bespoke slots slide past each other, and when the old cart landed.
struct Swap {
    to: usize,
    from_platform: Platform,
    to_platform: Platform,
    landed: Option<Millis>,
}

/// slotPlus 3.4: how many recent games the switcher offers, after the one playing.
const SWITCHER_SHOWN: usize = 6;
/// How long the shelf glides to the chosen cart, and the slots slide, before it goes in.
const SWAP_GLIDE_MS: Millis = 550;

/// slotPlus: the game being played, and the shelf's screen settings it stands in for.
struct GameScreen {
    platform: Platform,
    stem: String,
    shelf: Vec<(String, String)>,
}

/// slotPlus 3.4: Rumble's strengths, after Off.
const RUMBLE_LEVELS: [QuickValue; 3] = [
    QuickValue::RumbleLow,
    QuickValue::RumbleMedium,
    QuickValue::RumbleHigh,
];

/// slotPlus: how long the Turbo shortcut waits for its button.
const TURBO_PICK_MS: Millis = 3000;

/// slotPlus (GKD): how long the Disk System drive takes to slide up or down.
const DRIVE_SLIDE_MS: f32 = 260.0;

const CORE_HIDDEN: [QuickRow; 98] = [
    // slotPlus 3.3: each system comes set up in Core.
    QuickRow::DefaultCores,
    // slotPlus 3.4: renaming and deleting carts on the handheld.
    QuickRow::EditCarts,
    // Look: only the one Shelf Life switch.
    // No RetroAchievements in Core, so nothing to stamp.
    QuickRow::Stamps,
    QuickRow::Theme,
    QuickRow::Wallpaper,
    QuickRow::WallpaperTint,
    QuickRow::CartSlot,
    QuickRow::ShowTitles,
    QuickRow::ShelfLife,
    // Library: only Fetch Missing Art.
    QuickRow::ShelfMode,
    QuickRow::Recents,
    QuickRow::Server,
    QuickRow::Romm,
    // Play: Fast Forward and Rewind.
    QuickRow::FastForwardSound,
    QuickRow::Rumble,
    // slotPlus 3.4: Match Refresh Rate: Core keeps it on.
    QuickRow::MatchRefresh,
    QuickRow::LeftStick,
    QuickRow::ResumeInsert,
    QuickRow::ResumePowerOn,
    // Screen: brightness, and each system's Shader (Clean or Retro), with Color Correction on
    // the GBA and Game Boy Color and Palette on the Game Boy.
    QuickRow::BlueLight,
    QuickRow::Saturation,
    QuickRow::Contrast,
    QuickRow::PlayBlueLight,
    QuickRow::PlaySaturation,
    QuickRow::PlayContrast,
    QuickRow::GbaOverlay,
    QuickRow::GbOverlay,
    QuickRow::GbcOverlay,
    QuickRow::Overlay,
    QuickRow::GbaBlending,
    QuickRow::GbBlending,
    QuickRow::GbcBlending,
    QuickRow::Blending,
    QuickRow::GbaBezel,
    QuickRow::GbBezel,
    QuickRow::GbcBezel,
    QuickRow::WsBezel,
    QuickRow::LynxBezel,
    QuickRow::GgBezel,
    QuickRow::NgpBezel,
    QuickRow::Tg16Bezel,
    QuickRow::NdsBezel,
    QuickRow::PmBezel,
    QuickRow::Bezel,
    QuickRow::GbaScale,
    QuickRow::GbScale,
    QuickRow::GbcScale,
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
    QuickRow::GbStretch,
    QuickRow::GbcStretch,
    QuickRow::Stretch,
    QuickRow::PmFullScreen,
    // slotPlus 3.3: PICO-8's Shader has no Retro look; Core keeps it Shimmerless.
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
    QuickRow::GbColourCorrection,
    // Controls: only the game's own buttons.
    QuickRow::ControlsShelf,
    QuickRow::ControlsCollections,
    QuickRow::Shortcuts,
    // Online: Wi-Fi and updates.
    QuickRow::Achievements,
    // System.
    QuickRow::LidOff,
    QuickRow::BatteryDisplay,
    // In a game: Resume, Settings and Exit Game.
    QuickRow::UndoSave,
    QuickRow::UndoLoad,
    QuickRow::UndoReset,
    QuickRow::States,
    QuickRow::Screenshots,
    QuickRow::Guide,
    // slotPlus 3.3: no RetroAchievements in Core, so no set to read in a game.
    QuickRow::AchievementList,
    // slotPlus 3.4: no Recents in Core, so no cart switcher.
    QuickRow::SwapCart,
    QuickRow::ScDoubleTap,
];

/// slotPlus Core: Retro, a system's original screen: the Game Boy family's unlit pixels
/// (and the Pokémon mini's), the LCD grid on every other screen.
fn retro_shader(system: Platform) -> Shader {
    match system {
        Platform::Gb | Platform::Gbc | Platform::Pm => Shader::Transparent,
        _ => Shader::Lcd3x,
    }
}

/// slotPlus Core: Clean, sharp pixels: Shimmerless where a system's list has it, and plain
/// pixels where the picture already sits at a whole multiple (the GBA on a 3:2 screen).
fn clean_shader(choices: &[Shader]) -> Shader {
    match choices.contains(&Shader::Shimmerless) {
        true => Shader::Shimmerless,
        false => Shader::Off,
    }
}

fn wallpaper_of_rack(rack: Rack, files: &[String]) -> Option<String> {
    std::iter::once(rack)
        .chain(rack.platform().map(|p| Rack::Of(p.hardware())))
        .map(|rack| rack.key())
        .chain(std::iter::once(SHELF_FALLBACK_WALLPAPER.to_owned()))
        .find_map(|key| {
            files
                .iter()
                .find(|file| {
                    file.rsplit_once('.')
                        .is_some_and(|(stem, _)| stem.eq_ignore_ascii_case(&key))
                })
                .cloned()
        })
}

/// What fills the game's frame on a screen Slot has no bezels for yet (a TV over HDMI, or a
/// panel other than 640x480). Slot marks it lime green, as a placeholder to be replaced by real
/// bezels; slotPlus leaves it black, as a plain border, until those bezels exist.
const PLACEHOLDER_BEZEL: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

pub(crate) fn shift_down(draws: &mut [Draw], dy: f32) {
    if dy == 0.0 {
        return;
    }
    for draw in draws {
        match draw {
            Draw::Rect { y, .. }
            | Draw::Tex { y, .. }
            | Draw::Part { y, .. }
            | Draw::Turned { y, .. } => *y += dy,
            Draw::Quad { corners, .. } => {
                for c in corners {
                    c[1] += dy;
                }
            }
            Draw::Paper { pivot, .. } => pivot[1] += dy,
            Draw::Game | Draw::Shot { .. } | Draw::Capture => {}
        }
    }
}

#[derive(Clone)]
enum Leaving {
    Added {
        snap: crate::editing::Edit,
        game: Recent,
        stack_x: f32,
        multi: bool,
        before: (usize, Vec<Recent>),
    },
    Backed {
        snap: crate::editing::Edit,
        game: Recent,
        float_x: f32,
    },
    Removed {
        game: Recent,
        around: Vec<Recent>,
    },
    Kept {
        game: Recent,
        around: Vec<Recent>,
        last: bool,
    },
    LastRemoved {
        game: Recent,
    },
}

/// slotPlus (GKD): a game a core refused for want of a chip's firmware, and the file it wanted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingFirmware {
    pub stem: String,
    pub platform: Platform,
    pub file: String,
}

/// slotPlus (GKD): the firmware file a core's refusal names, from arqSNES's "The <board> board
/// needs <file> in the system folder" (libretro.c, at the pinned commit).
pub fn missing_firmware(why: &str) -> Option<String> {
    let (_, rest) = why.split_once(" needs ")?;
    let (file, _) = rest.split_once(" in the system folder")?;
    let file = file.trim();
    (!file.is_empty() && !file.contains(' ') && !file.contains('/')).then(|| file.to_string())
}

impl App {
    pub fn new(carts: Vec<Cart>) -> Self {
        let shelves = shelves_of(carts, 0);
        let shelf_at = shelves
            .iter()
            .position(|(_, s)| !s.carts.is_empty())
            .unwrap_or(0);
        let state_writer = crate::state_writer::StateWriter::spawn();
        let card_writes = state_writer.card_writes();
        App {
            radio: radio_jobs(),
            update_jobs: no_update_jobs(),
            art_jobs: no_art_jobs(),
            romm_jobs: no_romm_jobs(),
            shelf_jobs: crate::retroshelf::no_shelf_jobs(),
            shelf: shelf::Shelf::default(),
            pair_for: PairFor::Romm,
            spin: None,
            badges_wanted: false,
            rested_at: 0,
            rested_on: None,
            pick_seed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1)
                | 1,
            romm_poll_at: 0,
            romm_open: false,
            romm_carts: None,
            romm_gifts: Vec::new(),
            gifts: crate::romm::Gifts::default(),
            arrivals: Vec::new(),
            unwrap_scene: None,
            unwrap_tex: None,
            romm_note: None,
            romm_online: false,
            pair_screen: PairScreen::Starting,
            pair_faces: None,
            fetch_art: None,
            wifi_held: false,
            wifi_boot_blocked: false,
            wifi_probe: None,
            core_stale: false,
            studio_saving: None,
            studio_write: None,
            studio_hex: None,
            wifi_wanted_at: None,
            wifi: None,
            joined_hidden: None,
            wifi_bars: 3,
            wifi_faces: None,
            achievement_sync: None,
            ra_scan: slot_achievements::ScanReport::default(),
            ra_scan_started: false,
            ra_scan_command: None,
            ra_scan_lost_at: None,
            ra_scan_carry: (0, 0),
            ra_refresh_legend: None,
            achievement_sets: Default::default(),
            achievement_awards: Default::default(),
            trophy_face: None,
            achievement_settings: slot_achievements::Settings::default(),
            achievements_changed: false,
            quick_achievement_faces: [None; 8],
            wifi_sampled: 0,
            wifi_scanning: false,
            keyboard: None,
            keyboard_tex: None,
            net_lines: Vec::new(),
            net_message: None,
            net_icons: None,
            net_legends: None,
            forget_prompt: false,
            forget_faces: Vec::new(),
            forgotten: None,
            collection_said: None,
            studio_art: None,
            studio_fetched: false,
            studio_stale: 0,
            studio_session: 0,
            studio_tex: None,
            studio_chips: None,
            studio_text: Default::default(),
            studio_legends: Default::default(),
            studio_opened: 0,
            studio_closing: None,
            studio_shelf_face: None,
            studio_shelf_under: [None; 2],
            studio_from: [0.0; 4],
            studio_liner: None,
            studio_disc: None,
            studio_printer: None,
            studio_scene: None,
            studio_writing: None,
            studio_marker: None,
            studio_slips: Vec::new(),
            studio_prints: 0,
            studio_shuffled: f64::NEG_INFINITY,
            studio_picked: None,
            studio_repeat: (None, 0, 0),
            studio_applied: false,
            studio: None,
            server: None,
            server_net: ServerNet::default(),
            print_cues: Vec::new(),
            set_print: None,
            core_has_set: false,
            rescanned: false,
            stale_labels: Vec::new(),
            fetch_landed: Vec::new(),
            fetch_relabeled: 0,
            art_pending: 0,
            fetch_faces_required: false,
            fetch_tex: Vec::new(),
            fetch_example_tex: None,
            fetch_legends: None,
            fetch_text: Vec::new(),
            fetch_paper: None,
            update: None,
            update_busy: false,
            update_at: 0,
            update_sounded: false,
            update_faces: Vec::new(),
            update_legends: None,
            update_scene: None,
            update_picker: None,
            update_seat_at: None,
            update_offers: Vec::new(),
            other_edition: None,
            update_back: false,
            update_sockets: Vec::new(),
            update_chips: Vec::new(),
            state_writer,
            shot_writer: crate::shot_writer::ShotWriter::spawn(card_writes.clone()),
            shot_wanted: false,
            whole_shot_wanted: false,
            last_shot: None,
            shot_listing: None,
            has_states: false,
            has_shots: false,
            shot_viewer: None,
            delete_shot_faces: Vec::new(),
            shot_hint_faces: Vec::new(),
            has_guide: false,
            guide: None,
            guide_hint_faces: Vec::new(),
            guide_help_face: None,
            shot_opens: 0,
            shot_tick_face: None,
            delete_shot_text: None,
            phase: Phase::Shelf,
            shelves,
            collections: Vec::new(),
            shelf_at,
            orphaned: Vec::new(),
            play_log: slot_store::PlayLog::default(),
            play_held: None,
            wipe: None,
            deleting: None,
            delete_hint_faces: None,
            delete_ask: None,
            delete_ask_legends: None,
            daisy: Default::default(),
            daisy_legends: None,
            tear: None,
            shows_tears: false,
            kid_frac: 0.0,
            kid_warned: false,
            kid_bed_warned: false,
            switcher: None,
            swap: None,
            swap_home: false,
            switcher_title: None,
            switcher_peek: None,
            switcher_legends: None,
            held_dir: None,
            refusal: None,
            refused_from: None,
            alert_face: None,
            shutdown_faces: Vec::new(),
            repair_faces: Vec::new(),
            core_picker: None,
            hold_picker: None,
            edit: None,
            picking_faces: None,
            heading_face: None,
            glide: None,
            leaving: None,
            press: None,
            name_faces: Vec::new(),
            add_faces: None,
            count_badge: None,
            core_board_face: None,
            core_interior_face: None,
            core_lid_face: None,
            music_dark: false,
            music_dark_at: 0,
            music_paused_at: None,
            lid_awake_at: None,
            core_faces_for: None,
            core_socket_faces: Vec::new(),
            core_chip_faces: Vec::new(),
            core_blank_chip_face: None,
            core_gb_socket_faces: Vec::new(),
            core_gb_chip_faces: Vec::new(),
            core_gb_blank_chip_face: None,
            core_chip_shadow_face: None,
            core_legend_faces: [Vec::new(), Vec::new()],
            game_menu: None,
            link_sprites: None,
            link_shot: None,
            link_hardware: LinkKind::Cable,
            last_role: LinkRow::Host,
            link_choices: HashMap::new(),
            link_loaded: None,
            link_reload: None,
            reload: None,
            link_core: None,
            link_kind_once: None,
            invite_return: None,
            join_later: None,
            switch_back: false,
            reloading_back: false,
            joined_link: false,
            radio_bye: None,
            link_menu_faces: Vec::new(),
            link_linked_face: None,
            link_step_faces: Vec::new(),
            link_fail_faces: Vec::new(),
            link_fail_wireless_faces: Vec::new(),
            link_fail_hint_faces: Vec::new(),
            link_legend_faces: Vec::new(),
            starting: None,
            link_transport: None,
            restarting: false,
            relaunching: false,
            hand_off: None,
            splore_since: None,
            repairing: false,
            repair_prompt: false,
            reset_prompt: None,
            default_core_prompt: None,
            firmware_prompt: None,
            firmware_legends: Vec::new(),
            firmware_relaunch: false,
            shelf_picker: None,
            shelf_picker_faces: Vec::new(),
            default_core_legends: Vec::new(),
            default_core_text: None,
            reset_faces: Vec::new(),
            delete_prompt: false,
            delete_faces: Vec::new(),
            act_at: 0,
            root: None,
            state: SlotState::default(),
            left_stick: false,
            panel_rate: false,
            controls: Controls::default(),
            capture: None,
            plugged_face: None,
            binding_faces: HashMap::new(),
            carousel: CarouselKeys::default(),
            shortcuts: ShortcutKeys::default(),
            vol_before: Vec::new(),
            snapshot: None,
            core: Core::default(),
            colour_pending: None,
            palette_live: false,
            palette_started_coloured: true,
            palette_takes_sgb: false,
            palette_started_sgb: false,
            palette_pending: None,
            sunlight_manual: None,
            link_player: None,
            join_target: None,
            ble: crate::ble::ble(),
            ble_on: false,
            ble_warm: false,
            ble_warm_at: None,
            heard: HashMap::new(),
            first_heard: HashMap::new(),
            session: None,
            hosted: None,
            join_wait: None,
            facts: None,
            link_spawn: Box::new(LinkStarter::spawn_held),
            prejoin: None,
            invite: None,
            ignored: HashSet::new(),
            finder: None,
            looked: HashMap::new(),
            finding: None,
            kid_listening: false,
            kid_bios: None,
            invite_faces: None,
            platform: Platform::default(),
            named_core: false,
            video_mode: VideoMode::default(),
            ds_view: DsView::default(),
            stylus: None,
            stylus_at: (crate::stylus::SCREEN_W / 2.0, crate::stylus::SCREEN_H / 2.0),
            portrait: false,
            shown: (0, 0),
            pd_game_rect: None,
            link: None,
            sfx: None,
            polaroids: None,
            pending: None,
            legend_faces: Vec::new(),
            undo_face: None,
            clock_faces: None,
            clock_legends: None,
            clock_title: None,
            quick_menu_faces: None,
            quick_clock_faces: None,
            quick_wallpaper_faces: None,
            quick_network_faces: None,
            quick_romm_faces: [None; 6],
            quick_kid_shelf_faces: None,
            quick_nickname_faces: None,
            languages: Vec::new(),
            language_pending: None,
            quick_language_faces: None,
            kid_faces: Vec::new(),
            clean_all: None,
            clean_all_faces: Vec::new(),
            kid_prompt: None,
            kid_unlocked: false,
            kid_toast_due: false,
            kid_lock_on_close: false,
            seated_platform: None,
            kid_icon_faces: None,
            romm: crate::romm::RommConf::default(),
            quick_palette_faces: None,
            quick_bezel_faces: [None; 10],
            quick_overlay_faces: [None; 4],
            overlay_cache: std::sync::Mutex::new(Vec::new()),
            game_bezel: None,
            bezel_column: Vec::new(),
            in_game_menu: None,
            seen_new: Vec::new(),
            update_notice: crate::update::Notice::default(),
            quiet_checking: false,
            pads: 0,
            new_hover: None,
            footer: 0.0,
            footer_row: None,
            states_from_menu: false,
            menu_tap: None,
            tint_peek: None,
            play_system: None,
            sticker_face: None,
            sticker_credits: None,
            ground: None,
            ground_w: OUT_W,
            blur: None,
            wallpaper: None,
            random_wallpaper: None,
            shelf_wallpaper: None,
            collection_wallpaper: None,
            collection_pngs: Vec::new(),
            battery_percent: slot_ui::Printed::default(),
            bolt: None,
            hud_bolt: None,
            slot_faces: None,
            bespoke_slots: Vec::new(),
            drive_slot: None,
            bsx_adapter: None,
            x32_adapter: None,
            stick: (0, 0),
            game_screen: None,
            turbo_pick: None,
            turbo_bits: 0,
            turbo_game: None,
            turbo_swallow: None,
            select_held: None,
            scope_faces: None,
            drive_move: (false, 0, 0.0),
            bolts: None,
            shelf_platform: slot_ui::Printed::default(),
            shelf_title: slot_ui::Printed::default(),
            name_pending: false,
            slot_letter: None,
            shelf_named: None,
            shelf_clock: slot_ui::Printed::default(),
            hud: Hud::new(),
            screen: 0.0,
            blank_s: 0.0,
            lift: 1.0,
            sp_strip: None,
            eject_overlay: 0.0,
            panel: (0, 0),
            game_ready: false,
            clock: 0.0,
            power: None,
            dozed_at: 0,
            woke_on_press: false,
            external_display: false,
            autosave_at: AUTOSAVE_MS,
            resume_at: RESUME_MS,
            loading: None,
            marked: false,
            playing_since: None,
            pending_save: None,
            eject_write: None,
            two_panels: false,
            bottom_lit: None,
            ds_slot_faces: None,
            box_art: None,
            ds_landed: None,
            card_writes,
            resume_unread: false,
            card_read_only: false,
            card_check_at: 0,
            battery_at: BATTERY_POLL_MS,
            charge_at: CHARGE_POLL_MS,
            headphones: false,
            headphones_at: 0,
            battery: None,
            last_led: None,
            powering_off: false,
        }
    }

    pub fn boot(root: &Path) -> Self {
        Self::boot_marked(root, LoadingMark::from_env())
    }

    pub fn boot_marked(root: &Path, loading: Option<LoadingMark>) -> Self {
        crate::root::ensure(root);
        crate::server::sweep_names(root);
        slot_store::header_index::load(root);
        crate::boot_time::mark("root");
        let carts = scan(root).unwrap_or_default();
        retain_headers(&carts);
        crate::boot_time::mark("scan");
        let mut app = App::new(carts);
        app.root = Some(root.to_path_buf());
        app.loading = loading;
        app.state = read_slot_state(root);
        // slotPlus 3.4: the language, before any of slot's words are drawn.
        app.languages = slot_ui::lang::available(root);
        slot_ui::lang::load(root, &app.state.language);
        app.play_log = slot_store::read_play_log(root);
        let turbo_off = slot_store::legacy_turbo_off(root);
        app.give_wallpapers(root);
        tell_libc_the_zone(app.state.zone);
        app.romm = crate::romm::RommConf::load(root);
        app.shelf_boot(root);
        // slotPlus 3.4: the launcher put the version before back, as an update never started.
        if crate::update::take_rolled_back(root) {
            app.hud.toast(Toast::UpdateRolledBack, app.now());
        }
        app.gifts = crate::romm::Gifts::load(root);
        app.carousel = read_carousel(root);
        app.shortcuts = read_shortcuts(root);
        app.controls = read_controls(root);
        if turbo_off {
            app.turbo_off_moves_to_controls(root);
        }
        app.settle_edition(root);
        app.seen_new = read_seen_new(root);
        app.update_notice = crate::update::Notice::read(root);
        app.install_collections(slot_store::read_collections(root));
        app.restock_recents();
        app.restock_favorites();
        app.restock_all_games();
        app.restock_collections();
        app.see_carts();
        if let Some((at, i)) = app.remembered_seat() {
            app.shelf_at = at;
            app.shelves[at].1.select(i);
        } else if !app.shelves[RECENTS_AT].1.carts.is_empty() {
            app.shelf_at = RECENTS_AT;
        }
        let hidden = matches!(
            (app.state.shelf_mode, app.shelves[app.shelf_at].0),
            (ShelfMode::Collections, Rack::Of(_))
        );
        if hidden {
            if let Some(to) = (0..app.shelves.len()).find_map(|at| app.row_target(at)) {
                app.shelf_at = to;
            }
        }
        if app.kid_one_shelf() {
            app.shelf_at = app.kid_shelf_at();
        }
        if app.state.clock_set {
            app.start();
        } else {
            app.phase = clock_screen(system_secs(), &app.state, app.has_saved(), false);
        }
        app
    }

    fn start(&mut self) {
        if let Some(stem) = self.loading.as_ref().and_then(LoadingMark::left) {
            return self.start_after_a_crash(&stem);
        }
        let seated = if self.single_cart() {
            Some((self.shelf_at, 0))
        } else {
            let stem = self.state.cart.clone();
            let platform = self.state.cart_platform;
            stem.and_then(|stem| {
                let shelf = &self.shelf().carts;
                let here = shelf
                    .iter()
                    .position(|c| c.stem == stem && platform.is_none_or(|p| c.platform == p));
                here.map(|i| (self.shelf_at, i))
                    .or_else(|| self.seat_of(&stem, platform))
            })
        };
        self.phase = Phase::Shelf;
        match seated {
            Some((at, i)) => {
                self.shelf_at = at;
                self.shelf_mut().select(i);
                let system = self.selected_cart().map_or(Platform::Gba, |c| c.platform);
                self.insert(!self.state.play_for(system).resume_power_on);
                if let Phase::Inserting { resumed, t, .. } = &mut self.phase {
                    *resumed = true;
                    *t = INSERT_S;
                }
            }
            None => {
                self.state.cart = None;
                self.state.cart_platform = None;
                self.name_pending = true;
            }
        }
    }

    fn start_after_a_crash(&mut self, stem: &str) {
        eprintln!("slot: {stem} took slot down while it was loading, starting on the shelf");
        if let Some(mark) = &self.loading {
            mark.clear();
        }
        self.phase = Phase::Shelf;
        let platform = self
            .state
            .cart_platform
            .or_else(|| self.carts().find(|c| c.stem == stem).map(|c| c.platform));
        self.state.cart = None;
        self.state.cart_platform = None;
        self.name_pending = true;
        self.persist_soon();
        let (Some(root), Some(platform)) = (&self.root, platform) else {
            return;
        };
        let core = slot_store::core_for_platform(root, stem, platform, self.state.gb_core);
        let ring = StateRing::new(root, platform, core, stem);
        match ring.retire_resume(&format_stamp(self.wall_secs())) {
            Ok(Some(to)) => eprintln!("slot: resume: moved {stem}'s state to {}", to.display()),
            Ok(None) => {}
            Err(e) => eprintln!("slot: resume: could not move {stem}'s state aside: {e}"),
        }
    }

    fn settle_loading_mark(&mut self) {
        if !self.marked {
            return;
        }
        let settled = match self.phase {
            Phase::Playing { .. } => {
                let since = *self.playing_since.get_or_insert(self.now());
                self.now().saturating_sub(since) >= SETTLED_MS
            }
            Phase::Shelf => true,
            _ => false,
        };
        if settled {
            self.clear_loading_mark();
        }
    }

    pub fn clear_loading_mark(&mut self) {
        if let Some(mark) = &self.loading {
            mark.clear();
        }
        self.marked = false;
        self.playing_since = None;
    }

    fn shelf(&self) -> &Shelf {
        &self.shelves[self.shelf_at].1
    }

    fn shelf_mut(&mut self) -> &mut Shelf {
        &mut self.shelves[self.shelf_at].1
    }

    /// slotPlus 3.3: SELECT + L1 or R1 lists the shelves (Ultra), on the shelf with nothing
    /// else open, and not in a locked Kid Mode.
    pub fn shelf_picker_offered(&self) -> bool {
        !crate::edition::is_core()
            && matches!(self.phase, Phase::Shelf)
            && !self.kid_locked()
            && !self.picker_open()
            && self.edit.is_none()
            && self.studio.is_none()
            && self.shelf_picker.is_none()
    }

    /// slotPlus 3.3: every shelf L1 and R1 reach, in their order, each where it lands.
    fn shelf_targets(&self) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        for at in 0..self.shelves.len() {
            if let Some(to) = self.row_target(at).filter(|to| !out.contains(to)) {
                out.push(to);
            }
        }
        out
    }

    fn open_shelf_picker(&mut self) {
        let targets = self.shelf_targets();
        if targets.is_empty() {
            return self.refuse();
        }
        let here = self.row_seat(self.shelf_at);
        let at = targets
            .iter()
            .position(|&t| self.row_seat(t) == here)
            .unwrap_or(0);
        self.shelf_mut().release_hold();
        self.play_held = None;
        self.shelf_picker = Some((targets, at));
    }

    pub fn shelf_picker_open(&self) -> bool {
        self.shelf_picker.is_some()
    }

    /// slotPlus 3.3: the shelf picker's chosen row.
    pub fn shelf_picker_at(&self) -> Option<usize> {
        self.shelf_picker.as_ref().map(|(_, at)| *at)
    }

    /// slotPlus 3.3: the shelf picker's rows: each shelf's name and how many games it has.
    pub fn shelf_picker_rows(&self) -> Option<Vec<(String, String)>> {
        let (targets, _) = self.shelf_picker.as_ref()?;
        Some(
            targets
                .iter()
                .map(|&t| {
                    let (rack, shelf) = &self.shelves[t];
                    let name = match rack {
                        Rack::Collection(i) => self.collections[*i].name.clone(),
                        rack => rack.name().to_string(),
                    };
                    let n = shelf.carts.len();
                    (
                        name,
                        format!("{n} {}", if n == 1 { "game" } else { "games" }),
                    )
                })
                .collect(),
        )
    }

    pub fn set_shelf_picker_faces(&mut self, faces: Vec<slot_ui::shelf_picker::ShelfRowFaces>) {
        self.shelf_picker_faces = faces;
    }

    /// slotPlus 3.3: Up and Down choose, A goes there, B (or SELECT + L1 or R1 again) closes.
    fn shelf_picker_input(&mut self, action: Action) {
        let Some((targets, at)) = &mut self.shelf_picker else {
            return;
        };
        let n = targets.len();
        match action {
            Action::GbaDown(Btn::Up) => *at = (*at + n - 1) % n,
            Action::GbaDown(Btn::Down) => *at = (*at + 1) % n,
            Action::GbaDown(Btn::A) => {
                let to = targets[*at];
                self.shelf_picker = None;
                if to != self.shelf_at {
                    self.land_on(to);
                    self.note_shelf();
                }
            }
            Action::GbaDown(Btn::B) | Action::ShelfPicker | Action::QuickMenu => {
                self.shelf_picker = None
            }
            _ => {}
        }
    }

    fn draw_shelf_picker(&self, out: &mut Vec<Draw>) {
        let Some((targets, at)) = &self.shelf_picker else {
            return;
        };
        if self.shelf_picker_faces.len() != targets.len() {
            return;
        }
        let pointer = self.quick_menu_faces.as_ref().map(|f| f.pointer);
        slot_ui::shelf_picker::ShelfPickerView {
            rows: &self.shelf_picker_faces,
            at: *at,
            pointer,
            canvas: self.canvas(),
        }
        .draw(out);
        // The footer as Settings has it: the empty slot, B and A.
        draw_empty_slot(self.canvas(), self.slot_now(), out);
        if let Some(faces) = &self.quick_menu_faces {
            let [back, _, open, ..] = match self.legends_light() {
                true => faces.legend_light,
                false => faces.legend,
            };
            self.draw_side_legend(back, false, self.legend_y(), out);
            self.draw_side_legend(open, true, self.legend_y(), out);
        }
    }

    fn switch_shelf(&mut self, by: i32) {
        let Some(to) = self.next_shelf(by) else {
            return;
        };
        self.land_on(to);
        self.note_shelf();
    }

    fn land_on(&mut self, to: usize) {
        self.shelf_mut().release_hold();
        self.play_held = None;
        self.shelf_at = to;
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
    }

    fn track_held_dir(&mut self, action: Action) {
        match action {
            Action::GbaDown(b @ (Btn::Up | Btn::Down | Btn::Left | Btn::Right)) => {
                if self.held_dir.map(|(held, ..)| held) != Some(b) {
                    self.held_dir = Some((b, self.now() + REPEAT_DELAY_MS, 0));
                }
            }
            Action::GbaDown(b @ (Btn::A | Btn::B | Btn::L1 | Btn::R1))
                if self.keyboard.is_some() =>
            {
                if self.held_dir.map(|(held, ..)| held) != Some(b) {
                    self.held_dir = Some((b, self.now() + REPEAT_DELAY_MS, 0));
                }
            }
            Action::GbaUp(b) if self.held_dir.is_some_and(|(held, ..)| held == b) => {
                self.held_dir = None;
            }
            _ => {}
        }
    }

    fn repeat_held_dir(&mut self) {
        let Some((btn, due, fired)) = self.held_dir else {
            return;
        };
        if self.now() < due {
            return;
        }
        if !self.repeats(btn) {
            self.held_dir = None;
            return;
        }
        let gap = match LETTER_REPEAT_MS {
            Some(ms) if self.jumps_letters(btn) => ms,
            _ => repeat_gap(fired),
        };
        self.held_dir = Some((btn, self.now() + gap, fired + 1));
        self.apply(Action::GbaDown(btn));
    }

    fn jumps_letters(&self, btn: Btn) -> bool {
        matches!(btn, Btn::Up | Btn::Down)
            && matches!(self.phase, Phase::Shelf)
            && self.core_picker.is_none()
            && self.studio.is_none()
            && self.keyboard.is_none()
            && self.game_menu.is_none()
    }

    fn repeats(&self, btn: Btn) -> bool {
        let vertical = matches!(btn, Btn::Up | Btn::Down);
        let direction = vertical || matches!(btn, Btn::Left | Btn::Right);
        if let Some((kb, _)) = &self.keyboard {
            return !kb.help() && (btn != Btn::A || kb.on_delete());
        }
        if !direction {
            return false;
        }
        if self.game_menu.is_some() {
            return false;
        }
        if self.studio.is_some() {
            return true;
        }
        match self.phase {
            Phase::SetClock { .. } => true,
            Phase::QuickMenu { .. } => vertical,
            Phase::Shelf => vertical && !self.picker_open(),
            Phase::Polaroids { .. } if self.guide.is_some() => true,
            Phase::Polaroids { .. } => match self.shot_viewer.as_ref().map(ShotViewer::mode) {
                Some(ShotMode::Grid) => true,
                Some(ShotMode::Zoomed) => false,
                _ => !vertical,
            },
            Phase::Playing { .. } => vertical && self.in_game_menu.is_some(),
            _ => false,
        }
    }

    fn jump_letter(&mut self, dir: i32) {
        let before = self.shelf().index;
        match dir > 0 {
            true => self.shelf_mut().jump_next_letter(),
            false => self.shelf_mut().jump_prev_letter(),
        }
        if self.shelf().index == before {
            return;
        }
        let Some(letter) = self
            .selected_cart()
            .map(|c| slot_store::initial(&slot_store::sort_name(c)))
        else {
            return;
        };
        if self.slot_letter != Some(letter) {
            self.shelf_platform = slot_ui::Printed::default();
        }
        self.slot_letter = Some(letter);
        self.shelf_named = None;
        self.name_pending = true;
    }

    fn slot_name_alpha(&self) -> f32 {
        // slotPlus 3.4: Move or copy is printed there.
        if self.daisy_asking() {
            return 0.0;
        }
        let Some(at) = self.shelf_named else {
            return 0.0;
        };
        let t = self.now().saturating_sub(at);
        let level = if t < SLOT_NAME_IN_MS {
            t as f32 / SLOT_NAME_IN_MS as f32
        } else if t < SLOT_NAME_IN_MS + SLOT_NAME_HOLD_MS {
            1.0
        } else {
            let out = t - SLOT_NAME_IN_MS - SLOT_NAME_HOLD_MS;
            1.0 - (out as f32 / SLOT_NAME_OUT_MS as f32).min(1.0)
        };
        SLOT_NAME_ALPHA * ease(level)
    }

    fn next_shelf(&self, by: i32) -> Option<usize> {
        let n = self.shelves.len() as i32;
        let from = self.row_seat(self.shelf_at) as i32;
        (1..n)
            .map(|step| (from + by * step).rem_euclid(n) as usize)
            .find_map(|at| self.row_target(at))
    }

    fn row_seat(&self, at: usize) -> usize {
        match (self.state.shelf_mode, self.shelves[at].0) {
            (ShelfMode::All, Rack::Collection(_)) => FAVORITES_AT,
            (_, Rack::Of(Platform::Gbav)) => self.rack_at(Rack::Of(Platform::Gba)).unwrap_or(at),
            _ => at,
        }
    }

    fn row_target(&self, at: usize) -> Option<usize> {
        let (rack, shelf) = &self.shelves[at];
        if self.kid_one_shelf() {
            return (at == self.kid_shelf_at()).then_some(at);
        }
        match (self.state.shelf_mode, rack) {
            (_, Rack::AllGames | Rack::Adding) => None,
            (ShelfMode::All, Rack::Collection(_)) => None,
            (ShelfMode::All, Rack::Favorites) => self.stack_landing(),
            (ShelfMode::Collections, Rack::Of(_)) if !self.shows_systems() => None,
            (_, Rack::Of(Platform::Gbav)) => None,
            (_, Rack::Of(Platform::Gba)) => self.video_landing(),
            _ => (!shelf.carts.is_empty()).then_some(at),
        }
    }

    fn rack_at(&self, rack: Rack) -> Option<usize> {
        self.shelves.iter().position(|(r, _)| *r == rack)
    }

    fn video_stack(&self) -> Vec<usize> {
        [Platform::Gba, Platform::Gbav]
            .into_iter()
            .filter_map(|p| self.rack_at(Rack::Of(p)))
            .filter(|&at| !self.shelves[at].1.carts.is_empty())
            .collect()
    }

    fn video_landing(&self) -> Option<usize> {
        let stack = self.video_stack();
        let want = Rack::Of(match self.state.gba_video {
            true => Platform::Gbav,
            false => Platform::Gba,
        });
        stack
            .iter()
            .copied()
            .find(|&at| self.shelves[at].0 == want)
            .or(stack.first().copied())
    }

    fn shows_systems(&self) -> bool {
        matches!(
            self.edit,
            Some(crate::editing::Edit::Selecting { .. })
                | Some(crate::editing::Edit::Choosing { multi: true, .. })
        )
    }

    fn rack_key(&self, rack: Rack) -> String {
        match rack {
            Rack::Collection(i) => format!("collection/{}", self.collections[i].name),
            rack => rack.key(),
        }
    }

    fn rack_name(&self, rack: Rack) -> &str {
        match rack {
            Rack::Collection(i) => &self.collections[i].name,
            rack => rack.name(),
        }
    }

    fn stack(&self) -> Vec<usize> {
        self.shelves
            .iter()
            .enumerate()
            .filter(|(_, (r, s))| {
                matches!(r, Rack::Favorites | Rack::Collection(_)) && !s.carts.is_empty()
            })
            .map(|(at, _)| at)
            .collect()
    }

    fn stack_landing(&self) -> Option<usize> {
        let stack = self.stack();
        let want = self.state.collection.as_deref();
        stack
            .iter()
            .copied()
            .find(|&at| match self.shelves[at].0 {
                Rack::Collection(i) => want == Some(self.collections[i].name.as_str()),
                _ => want.is_none(),
            })
            .or(stack.first().copied())
    }

    fn flip_stack(&mut self, by: i32) {
        let stack = match self.shelves[self.shelf_at].0 {
            Rack::Of(Platform::Gba | Platform::Gbav) => self.video_stack(),
            _ if self.state.shelf_mode != ShelfMode::All => return,
            _ => self.stack(),
        };
        let Some(pos) = stack.iter().position(|&at| at == self.shelf_at) else {
            return;
        };
        if stack.len() < 2 {
            return;
        }
        let to = stack[(pos as i32 + by).rem_euclid(stack.len() as i32) as usize];
        self.land_on(to);
        self.note_shelf();
    }

    fn fallback_shelf(&self) -> usize {
        let on_stack = matches!(
            self.shelves[self.shelf_at].0,
            Rack::Favorites | Rack::Collection(_)
        );
        if on_stack && self.state.shelf_mode == ShelfMode::All {
            if let Some(at) = self.stack_landing() {
                return at;
            }
        }
        self.next_shelf(1).unwrap_or(0)
    }

    fn set_shelf_mode(&mut self, mode: ShelfMode) {
        self.state.shelf_mode = mode;
        let here = self.shelf_at;
        let stays = match (mode, self.shelves[here].0) {
            (ShelfMode::Collections, Rack::Of(_)) => false,
            _ => !self.shelves[here].1.carts.is_empty(),
        };
        if !stays {
            if let Some(to) = (0..self.shelves.len()).find_map(|at| self.row_target(at)) {
                self.land_on(to);
            }
        }
        self.remember_shelf();
        self.persist();
    }

    fn install_collections(&mut self, collections: Vec<Collection>) {
        self.collection_pngs = self
            .root
            .as_deref()
            .map(crate::wallpaper::collection_list)
            .unwrap_or_default();
        let keep = self.rack_key(self.shelves[self.shelf_at].0);
        let mut kept = Vec::new();
        let mut old: Vec<(String, Shelf)> = Vec::new();
        for (rack, shelf) in std::mem::take(&mut self.shelves) {
            match rack {
                Rack::Collection(i) => old.push((self.collections[i].name.clone(), shelf)),
                _ => kept.push((rack, shelf)),
            }
        }
        let tail = kept.split_off(FAVORITES_AT + 1);
        let fresh: Vec<(Rack, Shelf)> = collections
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let shelf = match old.iter().position(|(n, _)| *n == c.name) {
                    Some(at) => old.remove(at).1,
                    None => kept[FAVORITES_AT].1.empty_like(),
                };
                (Rack::Collection(i), shelf)
            })
            .collect();
        for (_, mut shelf) in old {
            self.orphaned.extend(shelf.restock(Vec::new()));
        }
        kept.extend(fresh);
        kept.extend(tail);
        self.shelves = kept;
        self.collections = collections;
        self.shelf_at = (0..self.shelves.len())
            .find(|&at| self.rack_key(self.shelves[at].0) == keep)
            .unwrap_or(0);
    }

    fn restock_collections(&mut self) {
        for i in 0..self.collections.len() {
            let carts: Vec<Cart> = self.collections[i]
                .games
                .iter()
                .filter_map(|g| {
                    self.carts()
                        .find(|c| c.platform == g.platform && c.stem == g.stem)
                })
                .cloned()
                .collect();
            let at = self
                .shelves
                .iter()
                .position(|(r, _)| *r == Rack::Collection(i))
                .expect("a rack per collection");
            self.restock(at, carts);
        }
        self.mark_hearts();
    }

    fn on_collection(&self) -> Option<usize> {
        match self.shelves[self.shelf_at].0 {
            Rack::Collection(i) => Some(i),
            _ => None,
        }
    }

    fn collection_at(&self, i: usize) -> usize {
        self.shelves
            .iter()
            .position(|(r, _)| *r == Rack::Collection(i))
            .expect("a rack per collection")
    }

    fn save_collection(&self, i: usize) {
        let Some(root) = &self.root else {
            return;
        };
        let written = slot_store::write_collection(root, &self.collections[i]);
        if let Err(e) = &written {
            eprintln!("slot: collection: {e}");
        }
        self.card_writes.wrote("collection", &written);
    }

    fn delete_collection(&mut self, i: usize) {
        let mut collections = self.collections.clone();
        let gone = collections.remove(i);
        self.install_collections(collections);
        self.restock_collections();
        self.save_order();
        let Some(root) = &self.root else {
            return;
        };
        let deleted = slot_store::delete_collection(root, &gone.name);
        if let Err(e) = &deleted {
            eprintln!("slot: collection: {e}");
        }
        self.card_writes.wrote("collection", &deleted);
    }

    fn save_order(&self) {
        let Some(root) = &self.root else {
            return;
        };
        let names: Vec<String> = self.collection_names();
        let written = slot_store::write_order(root, &names);
        if let Err(e) = &written {
            eprintln!("slot: collection order: {e}");
        }
        self.card_writes.wrote("collection order", &written);
    }

    fn say_collection(&mut self, text: String) {
        let generation = self.collection_said.as_ref().map_or(0, |(g, _)| *g) + 1;
        let now = self.now();
        self.hud.toast_saying(Toast::Collection, &text, now);
        self.collection_said = Some((generation, text));
    }

    pub fn collection_said(&self) -> Option<(u64, &str)> {
        self.collection_said
            .as_ref()
            .map(|(g, text)| (*g, text.as_str()))
    }

    fn selected_game(&self) -> Option<Recent> {
        self.shelf().carts.get(self.shelf().index).map(|c| Recent {
            platform: c.platform,
            stem: c.stem.clone(),
        })
    }

    fn remove_from_collection(&mut self) {
        let Some(crate::editing::Edit::Removing {
            game,
            collection: i,
            ..
        }) = self.edit.take()
        else {
            return;
        };
        let around =
            crate::editing::remove_stack(&self.shelf_games(self.shelf_at), self.shelf().index);
        if !self.collections[i].remove(&game) {
            return;
        }
        let leaving = match around.is_empty() {
            true => Leaving::LastRemoved { game: game.clone() },
            false => Leaving::Removed {
                game: game.clone(),
                around,
            },
        };
        self.leaving = Some((leaving, self.now()));
        self.save_collection(i);
        let index = self.shelf().index;
        let at = self.shelf_at;
        self.restock_collections();
        let left = self.shelves[at].1.carts.len();
        if left > 0 {
            let shelf = &mut self.shelves[at].1;
            shelf.select(if index < left { index } else { 0 });
        } else {
            let to = self.after_emptied(at);
            self.land_on(to);
        }
        let name = self.collections[i].name.clone();
        if self.collections[i].games.is_empty() {
            self.delete_collection(i);
        }
        self.say_collection(tf("Removed from {name}", &[("name", &name)]));
        self.note_shelf();
    }

    fn after_emptied(&self, at: usize) -> usize {
        if self.state.shelf_mode == ShelfMode::All {
            let stack = self.stack();
            if let Some(&to) = stack.iter().find(|&&s| s > at).or_else(|| stack.first()) {
                return to;
            }
        }
        let n = self.shelves.len();
        (1..=n)
            .map(|k| (at + k) % n)
            .find_map(|s| self.row_target(s))
            .unwrap_or(0)
    }

    pub fn edit(&self) -> Option<&crate::editing::Edit> {
        self.edit.as_ref()
    }

    fn choosing(&self) -> Option<(&[Recent], &[crate::editing::Choice], usize)> {
        match self.edit.as_ref()? {
            crate::editing::Edit::Choosing {
                games, choices, at, ..
            } => Some((games, choices, *at)),
            _ => None,
        }
    }

    fn picked(&self) -> Option<crate::editing::Choice> {
        let (_, choices, at) = self.choosing()?;
        choices.get(at).copied()
    }

    fn choice_name(&self, c: crate::editing::Choice) -> &str {
        match c {
            crate::editing::Choice::Collection(i) => &self.collections[i].name,
            crate::editing::Choice::New => t("New Collection"),
        }
    }

    pub fn picked_choice(&self) -> Option<&str> {
        self.picked().map(|c| self.choice_name(c))
    }

    pub fn choice_names(&self) -> Vec<String> {
        self.choosing()
            .map(|(_, choices, _)| {
                choices
                    .iter()
                    .map(|c| self.choice_name(*c).to_string())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn here(&self) -> crate::editing::Seat {
        crate::editing::Seat {
            shelf: self.shelf_at,
            index: self.shelf().index,
        }
    }

    fn sit(&mut self, seat: crate::editing::Seat) {
        if self.shelf_at != seat.shelf {
            self.land_on(seat.shelf);
        }
        let shelf = self.shelf_mut();
        if seat.index < shelf.carts.len() {
            shelf.select(seat.index);
        }
    }

    fn edit_input(&mut self, action: Action, now: Millis) {
        use crate::editing::Edit;
        match self.edit {
            Some(Edit::Selecting { .. }) => self.selecting_input(action, now),
            Some(Edit::Choosing { .. }) => self.choosing_input(action),
            Some(Edit::MovingGame { .. } | Edit::MovingCollection { .. }) => {
                self.moving_input(action, now)
            }
            Some(Edit::Removing { .. }) => match action {
                Action::GbaDown(Btn::A) => self.remove_from_collection(),
                Action::GbaDown(Btn::B) => {
                    if let Some(crate::editing::Edit::Removing { game, last, .. }) =
                        self.edit.take()
                    {
                        let around = crate::editing::remove_stack(
                            &self.shelf_games(self.shelf_at),
                            self.shelf().index,
                        );
                        self.leaving = Some((Leaving::Kept { game, around, last }, now));
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn open_moving(&mut self, now: Millis) {
        let Some(collection) = self.on_collection() else {
            return;
        };
        self.edit = Some(crate::editing::Edit::MovingGame {
            collection,
            before: self.collections[collection].games.clone(),
            from: self.shelf().index,
            hold: None,
            done: 0,
            since: now,
        });
    }

    fn moving_input(&mut self, action: Action, now: Millis) {
        use crate::editing::{Edit, Hold};
        let dir = match action {
            Action::GbaDown(Btn::Left) | Action::GbaUp(Btn::Left) => -1,
            Action::GbaDown(Btn::Right) | Action::GbaUp(Btn::Right) => 1,
            Action::GbaDown(Btn::A) => return self.drop_moved(),
            Action::GbaDown(Btn::B) => return self.cancel_move(),
            Action::ForgetRecentHold => return self.lift_collection(now),
            _ => return,
        };
        let pressed = matches!(action, Action::GbaDown(_));
        let room = match &self.edit {
            Some(Edit::MovingCollection { row, .. }) => row.len(),
            _ => self.shelf().carts.len(),
        };
        if pressed && room < 2 {
            return;
        }
        self.tick_move(now);
        let (Some(Edit::MovingGame { hold, done, .. })
        | Some(Edit::MovingCollection { hold, done, .. })) = self.edit.as_mut()
        else {
            return;
        };
        match pressed {
            true => {
                *hold = Some(Hold {
                    down: now,
                    up: None,
                    dir,
                });
                *done = 0;
            }
            false => {
                if let Some(h) = hold.as_mut().filter(|h| h.dir == dir && h.up.is_none()) {
                    h.up = Some(now);
                }
            }
        }
    }

    fn tick_move(&mut self, now: Millis) {
        use crate::editing::Edit;
        let (target, dir) = match &self.edit {
            Some(Edit::MovingGame {
                hold: Some(h),
                done,
                ..
            })
            | Some(Edit::MovingCollection {
                hold: Some(h),
                done,
                ..
            }) => {
                let target = crate::editing::travel(h, now, 10_000).floor() as usize;
                (target.saturating_sub(*done), h.dir)
            }
            _ => return,
        };
        for _ in 0..target {
            self.carry(dir);
        }
    }

    fn lift_collection(&mut self, now: Millis) {
        use crate::editing::Edit;
        let Some(Edit::MovingGame {
            collection,
            before,
            from,
            hold: None,
            done: 0,
            ..
        }) = self.edit.clone()
        else {
            return;
        };
        self.collections[collection].games = before;
        self.restock_collections();
        let at = self.collection_at(collection);
        self.shelves[at].1.select(from);
        let row: Vec<String> = (0..self.collections.len())
            .filter(|&i| !self.shelves[self.collection_at(i)].1.carts.is_empty())
            .map(|i| self.collections[i].name.clone())
            .collect();
        let name = self.collections[collection].name.clone();
        let Some(pos) = row.iter().position(|n| *n == name) else {
            return;
        };
        self.edit = Some(Edit::MovingCollection {
            before: self.collection_names(),
            row,
            at: pos,
            hold: None,
            done: 0,
            since: now,
        });
    }

    fn carry(&mut self, dir: i32) {
        use crate::editing::Edit;
        if let Some(Edit::MovingCollection { row, at, done, .. }) = self.edit.as_mut() {
            *done += 1;
            let n = row.len();
            if n > 1 {
                let to = (*at as i32 + dir).rem_euclid(n as i32) as usize;
                row.swap(*at, to);
                *at = to;
            }
            return;
        }
        let Some(Edit::MovingGame {
            collection, done, ..
        }) = self.edit.as_mut()
        else {
            return;
        };
        *done += 1;
        let i = *collection;
        let at = self.collection_at(i);
        let Some((from, to)) = self.shelves[at].1.carry(dir) else {
            return;
        };
        let shelf = &self.shelves[at].1;
        let [a, b] = [from, to].map(|k| Recent {
            platform: shelf.carts[k].platform,
            stem: shelf.carts[k].stem.clone(),
        });
        let games = &mut self.collections[i].games;
        if let (Some(p), Some(q)) = (
            games.iter().position(|g| *g == a),
            games.iter().position(|g| *g == b),
        ) {
            games.swap(p, q);
        }
    }

    fn drop_moved(&mut self) {
        use crate::editing::Edit;
        match self.edit.take() {
            Some(Edit::MovingGame { collection, .. }) => {
                self.save_collection(collection);
                self.note_shelf();
            }
            Some(Edit::MovingCollection { before, row, .. }) => {
                let order = crate::editing::reorder_with_hidden(&before, &row);
                let mut collections = self.collections.clone();
                collections.sort_by_key(|c| order.iter().position(|n| *n == c.name));
                self.install_collections(collections);
                self.restock_collections();
                self.save_order();
                self.note_shelf();
            }
            _ => {}
        }
    }

    fn cancel_move(&mut self) {
        if let Some(crate::editing::Edit::MovingGame {
            collection,
            before,
            from,
            ..
        }) = self.edit.take()
        {
            self.collections[collection].games = before;
            self.restock_collections();
            let at = self.collection_at(collection);
            self.shelves[at].1.select(from);
        }
    }

    pub fn moving(&self) -> Option<String> {
        match self.edit.as_ref()? {
            crate::editing::Edit::MovingGame { .. } => Some(t("Move").to_string()),
            crate::editing::Edit::MovingCollection { row, at, .. } => {
                Some(tf("Move {name}", &[("name", &row[*at])]))
            }
            _ => None,
        }
    }

    fn open_removing(&mut self, now: Millis) {
        let (Some(collection), Some(game)) = (self.on_collection(), self.selected_game()) else {
            return;
        };
        let last = self.shelf().carts.len() == 1;
        self.edit = Some(crate::editing::Edit::Removing {
            game,
            collection,
            last,
            since: now,
        });
    }

    pub fn removing(&self) -> Option<(&str, bool)> {
        match self.edit.as_ref()? {
            crate::editing::Edit::Removing {
                collection, last, ..
            } => Some((self.collections[*collection].name.as_str(), *last)),
            _ => None,
        }
    }

    fn selecting_input(&mut self, action: Action, now: Millis) {
        use crate::editing::Edit;
        let all = self.state.shelf_mode == ShelfMode::All;
        match action {
            Action::GbaDown(Btn::A) => {
                if let (Some(game), Some(edit)) = (self.selected_game(), self.edit.as_mut()) {
                    edit.toggle(game);
                }
            }
            Action::GbaDown(Btn::Start) => {
                let checked = match &self.edit {
                    Some(Edit::Selecting { checked, .. }) => checked.clone(),
                    _ => return,
                };
                if !checked.is_empty() {
                    let from = self.here();
                    self.open_choosing(checked, from, true, now);
                }
            }
            Action::GbaDown(Btn::B) => {
                if all || !matches!(self.shelves[self.shelf_at].0, Rack::Of(_)) {
                    self.end_edit();
                }
            }
            Action::PreviousShelf => self.switch_shelf(-1),
            Action::NextShelf => self.switch_shelf(1),
            Action::PreviousCollection => self.flip_stack(-1),
            Action::NextCollection => self.flip_stack(1),
            Action::GbaDown(Btn::Up) => self.jump_letter(-1),
            Action::GbaDown(Btn::Down) => self.jump_letter(1),
            Action::ShelfLeft | Action::GbaDown(Btn::Left) => self.shelf_mut().hold_left(now),
            Action::ShelfRight | Action::GbaDown(Btn::Right) => self.shelf_mut().hold_right(now),
            _ => {}
        }
    }

    fn open_choosing(
        &mut self,
        games: Vec<Recent>,
        from: crate::editing::Seat,
        multi: bool,
        now: Millis,
    ) {
        let choices = crate::editing::choices(&self.collections, &games);
        let at = crate::editing::opening_pick(&choices);
        self.edit = Some(crate::editing::Edit::Choosing {
            games,
            from,
            multi,
            choices,
            at,
            since: now,
        });
    }

    fn choosing_input(&mut self, action: Action) {
        use crate::editing::{Choice, Edit};
        let step = match action {
            Action::ShelfLeft | Action::GbaDown(Btn::Left) => -1,
            Action::ShelfRight | Action::GbaDown(Btn::Right) => 1,
            Action::GbaDown(Btn::A) => {
                return match self.picked() {
                    Some(Choice::New) => self.open_keyboard(
                        t("New Collection"),
                        None,
                        KeyboardFor::CollectionName,
                        slot_ui::Layout::General,
                        "",
                    ),
                    Some(Choice::Collection(i)) => self.add_to_collection(i),
                    None => {}
                };
            }
            Action::GbaDown(Btn::B) => return self.back_out(),
            _ => return,
        };
        let from = self.choosing().and_then(|(_, choices, at)| {
            match crate::editing::layout(choices.len()) {
                crate::editing::Layout::Carousel => {
                    Some(self.canvas().w / 2.0 + step as f32 * ROW_GAP)
                }
                layout => self.choice_x(layout, at, at, choices.len()),
            }
        });
        if let Some(Edit::Choosing { choices, at, .. }) = self.edit.as_mut() {
            *at = crate::editing::step_pick(*at, step, choices.len());
        }
        let now = self.now();
        self.glide = from.map(|x| (x, now));
    }

    fn picked_x(&self) -> f32 {
        self.choosing()
            .and_then(|(_, choices, at)| {
                self.choice_x(crate::editing::layout(choices.len()), at, at, choices.len())
            })
            .unwrap_or(self.canvas().w / 2.0)
    }

    fn back_out(&mut self) {
        use crate::editing::Edit;
        let float_x = self.picked_x();
        let snap = self.edit.clone();
        let Some(Edit::Choosing {
            games, from, multi, ..
        }) = self.edit.take()
        else {
            return;
        };
        if let (false, Some(snap), Some(game)) = (multi, snap, games.first()) {
            self.leaving = Some((
                Leaving::Backed {
                    snap,
                    game: game.clone(),
                    float_x,
                },
                self.now(),
            ));
        }
        if multi {
            self.edit = Some(Edit::Selecting {
                checked: games,
                seat: Some(from),
            });
        }
        self.sit(from);
    }

    fn add_to_collection(&mut self, i: usize) {
        let Some((games, _, _)) = self.choosing() else {
            return;
        };
        let fresh = crate::editing::missing(&self.collections[i], games);
        let before = self.stack_of(i);
        self.collections[i].add(&fresh);
        if !fresh.is_empty() {
            self.save_collection(i);
            self.restock_collections();
        }
        self.finish_adding(i, &fresh, before);
    }

    fn finish_adding(&mut self, i: usize, added: &[Recent], before: Vec<Recent>) {
        use crate::editing::Edit;
        let stack_x = self.picked_x();
        let snap = self.edit.clone();
        let Some(Edit::Choosing {
            from, games, multi, ..
        }) = self.edit.take()
        else {
            return;
        };
        if let (Some(snap), Some(game)) = (snap, games.first()) {
            self.leaving = Some((
                Leaving::Added {
                    snap,
                    game: game.clone(),
                    stack_x,
                    multi,
                    before: (i, before),
                },
                self.now(),
            ));
        }
        let name = self.collections[i].name.clone();
        let hidden = self.state.shelf_mode == ShelfMode::Collections
            && matches!(self.shelves[from.shelf].0, Rack::Of(_));
        match hidden {
            false => self.sit(from),
            true => {
                self.land_on(self.collection_at(i));
                if let Some(at) = added.first().and_then(|g| {
                    self.shelf()
                        .carts
                        .iter()
                        .position(|c| c.platform == g.platform && c.stem == g.stem)
                }) {
                    self.shelf_mut().select(at);
                }
            }
        }
        self.say_collection(match added.len() {
            1 => tf("Added to {name}", &[("name", &name)]),
            n => tf("Added {n} to {name}", &[("n", &n.to_string()), ("name", &name)]),
        });
        self.note_shelf();
    }

    fn end_edit(&mut self) {
        self.edit = None;
        let hidden = matches!(
            (self.state.shelf_mode, self.shelves[self.shelf_at].0),
            (ShelfMode::Collections, Rack::Of(_))
        );
        if hidden {
            let to = (0..self.shelves.len()).find_map(|at| self.row_target(at));
            if let Some(to) = to {
                self.land_on(to);
            }
        }
    }

    fn name_collection(&mut self, text: String) {
        let name = text.trim().to_string();
        if !slot_store::name_ok(&name, &self.collections) {
            let taken = self
                .collections
                .iter()
                .any(|c| c.name.eq_ignore_ascii_case(&name));
            let why = match taken {
                true => t("Name already exists, use a different name"),
                false => t("Name not allowed, use a different name"),
            };
            match self.keyboard.as_mut() {
                Some((kb, _)) => kb.refuse(why),
                None => self.open_keyboard(
                    t("New Collection"),
                    Some(why),
                    KeyboardFor::CollectionName,
                    slot_ui::Layout::General,
                    &text,
                ),
            }
            return;
        }
        let Some((games, _, _)) = self.choosing() else {
            return;
        };
        let games = games.to_vec();
        self.keyboard = None;
        let from_key = match &self.edit {
            Some(crate::editing::Edit::Choosing { from, .. }) => {
                Some(self.rack_key(self.shelves[from.shelf].0))
            }
            _ => None,
        };
        let mut collections = self.collections.clone();
        collections.push(Collection {
            name: name.clone(),
            games: games.clone(),
        });
        self.install_collections(collections);
        let moved = from_key.and_then(|key| {
            (0..self.shelves.len()).find(|&at| self.rack_key(self.shelves[at].0) == key)
        });
        if let (Some(at), Some(crate::editing::Edit::Choosing { from, .. })) =
            (moved, self.edit.as_mut())
        {
            from.shelf = at;
        }
        let i = self.collections.len() - 1;
        self.save_collection(i);
        self.save_order();
        self.restock_collections();
        self.finish_adding(i, &games, Vec::new());
    }

    pub fn collection_names(&self) -> Vec<String> {
        self.collections.iter().map(|c| c.name.clone()).collect()
    }

    pub fn shelf_key(&self) -> String {
        self.rack_key(self.shelves[self.shelf_at].0)
    }

    pub fn shelf_stems(&self) -> Vec<&str> {
        self.shelf().carts.iter().map(|c| c.stem.as_str()).collect()
    }

    fn remembered_seat(&self) -> Option<(usize, usize)> {
        let key = self.state.shelf.as_deref()?;
        let cart = self.state.shelf_cart.as_ref()?;
        let at = self
            .shelves
            .iter()
            .position(|(r, _)| self.rack_key(*r) == key)?;
        let i = self.shelves[at]
            .1
            .carts
            .iter()
            .position(|c| c.platform == cart.platform && c.stem == cart.stem)?;
        Some((at, i))
    }

    fn note_shelf(&mut self) {
        // slotPlus 3.4: the reel of games to add to PokeDaisy is never the shelf to come back to.
        if self.shelves[self.shelf_at].0 == Rack::Adding {
            return;
        }
        self.note_collection();
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return self.persist_soon();
        };
        self.state.shelf_cart = Some(Recent {
            platform: cart.platform,
            stem: cart.stem.clone(),
        });
        self.state.shelf = Some(self.rack_key(self.shelves[self.shelf_at].0));
        self.persist_soon();
    }

    fn note_collection(&mut self) {
        self.state.gba_video = match self.shelves[self.shelf_at].0 {
            Rack::Of(Platform::Gba) => false,
            Rack::Of(Platform::Gbav) => true,
            _ => self.state.gba_video,
        };
        self.state.collection = match self.shelves[self.shelf_at].0 {
            Rack::Collection(i) => Some(self.collections[i].name.clone()),
            Rack::Favorites => None,
            _ => return,
        };
    }

    fn remember_shelf(&mut self) {
        self.note_collection();
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        self.state.shelf_cart = Some(Recent {
            platform: cart.platform,
            stem: cart.stem.clone(),
        });
        self.state.shelf = Some(self.rack_key(self.shelves[self.shelf_at].0));
        self.persist();
    }

    fn seat_of(&self, stem: &str, platform: Option<Platform>) -> Option<(usize, usize)> {
        self.shelves
            .iter()
            .enumerate()
            .filter(|(_, (r, _))| {
                platform.is_none_or(|want| r.platform().is_none_or(|p| p == want))
            })
            .find_map(|(at, (_, shelf))| {
                shelf
                    .carts
                    .iter()
                    .position(|c| c.stem == stem && platform.is_none_or(|p| c.platform == p))
                    .map(|i| (at, i))
            })
    }

    pub fn confirm_clock(&mut self) {
        let Phase::SetClock {
            picker,
            seed,
            from_menu,
        } = &self.phase
        else {
            return;
        };
        let network_time = picker.network_time();
        let moved = match network_time {
            Some(true) => 0,
            _ => picker.secs() - *seed,
        };
        let (zone, clock_24h, from_menu) = (picker.zone(), picker.clock_24h(), *from_menu);
        let utc = self.utc_secs() + moved;
        let network_time = network_time.unwrap_or(self.state.network_time);
        if let Some(power) = &mut self.power {
            power.set_clock(utc);
            if network_time != self.state.network_time {
                power.set_network_time(network_time);
            }
        }
        self.state.zone = zone;
        tell_libc_the_zone(zone);
        self.state.clock_24h = clock_24h;
        self.state.network_time = network_time;
        self.state.clock_set = true;
        self.persist();
        if from_menu {
            self.phase = Phase::QuickMenu {
                row: QuickRow::DateTime,
            };
        } else {
            self.start();
        }
    }

    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    pub fn wall_secs(&self) -> i64 {
        self.state.zone.local(self.utc_secs())
    }

    pub fn clock_24h(&self) -> bool {
        self.state.clock_24h
    }

    fn utc_secs(&self) -> i64 {
        self.power.as_ref().map_or_else(system_secs, |p| p.now())
    }

    pub fn picker(&self) -> Option<&ClockPicker> {
        match &self.phase {
            Phase::SetClock { picker, .. } => Some(picker),
            _ => None,
        }
    }

    pub fn quick_menu(&self) -> Option<QuickRow> {
        match self.phase {
            Phase::QuickMenu { row } => Some(row),
            _ => None,
        }
    }

    pub fn in_game_menu(&self) -> Option<QuickRow> {
        self.in_game_menu
    }

    pub fn in_game_hidden(&self) -> Vec<QuickRow> {
        let platform = self.playing_platform();
        // slotPlus: on a screen with no bezels yet (a TV, or a panel other than 640x480) the
        // Bezel row would change nothing, so it isn't offered.
        let no_bezel =
            (platform.hardware() == Platform::Gba && !self.framed_panel()) || self.table_panel();
        let mut hidden = Vec::new();
        // slotPlus (GKD): Play in a game is the playing system's page; elsewhere it is the
        // card-wide rows, with no list of systems.
        hidden.extend(&QuickRow::GAME[6..]);
        match self.play_by_system() {
            true => self.play_page_hidden(platform, &mut hidden),
            false => hidden.extend(QuickRow::PLAY_SYSTEM),
        }
        // None of the added systems' cores has colour correction to set. Their
        // bezel is None, the SP frame on a 4:3 panel, or a png of the card's own.
        if matches!(
            platform,
            Platform::Ws
                | Platform::Lynx
                | Platform::Gg
                | Platform::Ngp
                | Platform::Tg16
                | Platform::Nds
                | Platform::Pm
        ) {
            hidden.push(QuickRow::ColourCorrection);
        }
        // The Pokémon mini has no Start: Select is its Power button.
        if platform == Platform::Pm {
            hidden.push(QuickRow::GameStart);
        }
        if !self.palette_live {
            hidden.push(QuickRow::Palette);
        }
        if no_bezel {
            hidden.push(QuickRow::Bezel);
        }
        if self.overlay_entries(self.playing_platform()).is_empty() {
            hidden.push(QuickRow::Overlay);
        }
        if self.scale_choices(self.playing_platform()).len() < 2 {
            hidden.push(QuickRow::Scale);
        }
        // slotPlus (GKD): Aspect is the NES's and SNES's alone.
        if !video_mode::gkd_whole(platform) || !matches!(platform, Platform::Nes | Platform::Snes) {
            hidden.push(QuickRow::Aspect);
        }
        // The Pokémon mini's Stretch is its Full Screen, PICO-8's its Fill (slotPlus 3.4).
        if !matches!(platform, Platform::Pm | Platform::Pico8)
            && self.stretch_choices(self.playing_platform()).len() < 2
        {
            hidden.push(QuickRow::Stretch);
        }
        // slotPlus's other cores have no frame blending to pick.
        if Blending::choices(self.core).len() < 2 {
            hidden.push(QuickRow::Blending);
        }
        if self.single_cart() {
            hidden.push(QuickRow::ExitGame);
        }
        // L1 and R1 are the Lynx's Option 1 and 2 and the WonderSwan's Y-pad
        // and vertical A and B, so those two keep them.
        // The Game Gear, NeoGeo Pocket and TurboGrafx-16 have no L or R either:
        // slot keeps L1 and R1 there to stretch the picture.
        if matches!(
            platform.hardware(),
            Platform::Gb | Platform::Gbc | Platform::Gg | Platform::Ngp | Platform::Tg16
        ) && !platform.is_pokedaisy()
        {
            hidden.extend([QuickRow::GameL, QuickRow::GameR]);
        }
        // slotPlus: PokeDaisy draws its own canvas over the whole screen, so the picture's
        // settings have nothing to change there.
        // slotPlus 3.3: PICO-8 has only O and X, and of the screen settings only a shader (Off,
        // LCD from 3.4, or Shimmerless): no overlay, bezel, palette, colour correction or
        // blending. Its size is L1 and R1 (actual, filled), so no Scale; slotPlus 3.4: its
        // Stretch row is Fill, the same as L1 and R1.
        if platform == Platform::Pico8 {
            hidden.extend([
                QuickRow::GameL,
                QuickRow::GameR,
                QuickRow::Scale,
                QuickRow::Overlay,
                QuickRow::Bezel,
                QuickRow::Palette,
                QuickRow::ColourCorrection,
                QuickRow::Blending,
            ]);
        }
        // slotPlus (GKD): an NES game has its Shader and Scale; no overlay, bezel, palette,
        // colour correction or blending, and no Stretch on the GKD.
        if matches!(platform, Platform::Nes | Platform::Snes | Platform::N64 | Platform::Sms | Platform::Md | Platform::Sega32x) {
            hidden.extend([
                QuickRow::Stretch,
                QuickRow::Overlay,
                QuickRow::Bezel,
                QuickRow::Palette,
                QuickRow::ColourCorrection,
                QuickRow::Blending,
            ]);
        }
        // slotPlus Core keeps PICO-8 Shimmerless (`CORE_HIDDEN`): no Shader in game either.
        if platform == Platform::Pico8 && crate::edition::is_core() {
            hidden.push(QuickRow::Shader);
        }
        // slotPlus 3.3: a PokeDaisy game keeps its system's Shader and Colour Correction (the
        // shader only over gameplay, see `screen_shader`).
        if platform.is_pokedaisy() {
            hidden.extend([
                QuickRow::Overlay,
                QuickRow::Bezel,
                QuickRow::Scale,
                QuickRow::Stretch,
                QuickRow::Palette,
                QuickRow::Blending,
            ]);
        }
        // slotPlus 3.4: PokeDaisy's DS stage takes no shader, and DSperate has no colour
        // correction.
        if platform == Platform::PdNds {
            hidden.extend([QuickRow::Shader, QuickRow::ColourCorrection]);
        }
        // A DS game records no rewind (its states are ~6 MB each), so it
        // offers none. Nor does PICO-8: see `records_rewind`.
        // slotPlus 3.4: PokeDaisy's DS games neither.
        if matches!(platform.hardware(), Platform::Nds | Platform::Pico8) {
            hidden.extend([QuickRow::Rewind, QuickRow::ScRewind]);
        }
        if !self.left_stick {
            hidden.push(QuickRow::LeftStick);
        }
        if !self.has_states || self.link_active() {
            hidden.push(QuickRow::States);
        }
        // slotPlus 3.4: the switcher needs another recent game, and no link.
        if self.link_active()
            || (matches!(self.phase, Phase::Playing { .. }) && self.switcher_row().is_none())
        {
            hidden.push(QuickRow::SwapCart);
        }
        if !self.has_shots || self.link_active() {
            hidden.push(QuickRow::Screenshots);
        }
        if !self.has_guide || self.link_active() {
            hidden.push(QuickRow::Guide);
        }
        // slotPlus 3.3: the achievement list, for a game whose set is on the card.
        if !self.playing_has_set() || self.link_active() {
            hidden.push(QuickRow::AchievementList);
        }
        let offer = match self.undo_available(self.now()) {
            true => self.pending.as_ref().map(|(what, _)| what),
            false => None,
        };
        if !matches!(offer, Some(PendingUndo::Save { .. })) {
            hidden.push(QuickRow::UndoSave);
        }
        if !matches!(offer, Some(PendingUndo::Load { .. })) || !self.may_load_state() {
            hidden.push(QuickRow::UndoLoad);
        }
        if !matches!(offer, Some(PendingUndo::Reset { .. })) || !self.may_load_state() {
            hidden.push(QuickRow::UndoReset);
        }
        hidden
    }

    fn refresh_albums(&mut self) {
        self.has_states = !self.entries().is_empty();
        let removing = self.shot_writer.removing();
        self.has_shots = self.shot_dir().is_some_and(|s| s.any(&removing));
        self.has_guide = self.guide_file().is_some();
    }

    fn list_shots_later(&mut self) {
        let (Some(dir), (tx, rx)) = (self.shot_dir(), std::sync::mpsc::channel()) else {
            return;
        };
        let removing = self.shot_writer.removing();
        let spawned = std::thread::Builder::new()
            .name("slot-shot-list".into())
            .spawn(move || {
                let at = std::time::Instant::now();
                let mut shots = dir.list().unwrap_or_default();
                shots.retain(|e| !removing.contains(&e.path));
                eprintln!(
                    "slot: shots: listed {} in {} ms",
                    shots.len(),
                    at.elapsed().as_millis()
                );
                let _ = tx.send(shots);
            });
        match spawned {
            Ok(_) => self.shot_listing = Some(rx),
            Err(e) => eprintln!("slot: shots: no list thread: {e}"),
        }
    }

    fn take_shot_list(&mut self) {
        let Some(rx) = &self.shot_listing else {
            return;
        };
        let shots = match rx.try_recv() {
            Ok(shots) => shots,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Vec::new(),
        };
        self.shot_listing = None;
        let Some(v) = &mut self.shot_viewer else {
            return;
        };
        if shots.is_empty() {
            self.has_shots = false;
            return self.close_polaroids();
        }
        v.fill(shots);
        self.push_hint_faces();
    }

    fn shot_dir(&self) -> Option<ShotDir> {
        let (Some(root), Some(cart)) = (&self.root, self.seated()) else {
            return None;
        };
        Some(ShotDir::new(root, self.platform, cart))
    }

    pub fn gb_colors_label(&self) -> &'static str {
        self.shown_gb_colors().label()
    }

    /// slotPlus 3.3: the palette as the game in play shows it: on armGBA, one of its five
    /// looks (`GbColors::on_armgba`); the Super Game Boy as Auto in a game that can't take it.
    pub fn shown_gb_colors(&self) -> GbColors {
        let chosen = self.state.gb_colors();
        match self.palette_live {
            true if self.core == Core::Armgba => chosen.on_armgba(),
            true if !self.palette_takes_sgb => chosen.without_sgb(),
            _ => chosen,
        }
    }

    /// Steps the Game Boy palette, kept for the card. In a game on armGBA (`in_game`) only
    /// through the five looks it has; a step that changes armGBA's console says it shows when
    /// the game starts again. slotPlus 3.3: in a game that can't take the Super Game Boy, the
    /// step passes it by.
    fn step_gb_colors(&mut self, right: bool, in_game: bool) -> GbColors {
        let live = in_game && self.palette_live;
        let armgba = live && self.core == Core::Armgba;
        let skips_sgb = live && !self.palette_takes_sgb;
        let from = match skips_sgb {
            true => self.state.gb_colors().without_sgb(),
            false => self.state.gb_colors(),
        };
        let step = |c: GbColors| match right {
            true => c.next(),
            false => c.prev(),
        };
        let to = match (armgba, step(from)) {
            (true, _) => from.step_on_armgba(right),
            (false, GbColors::Sgb) if skips_sgb => step(GbColors::Sgb),
            (false, to) => to,
        };
        self.state.set_gb_colors(to);
        let waits = self.palette_waits(to);
        // mGBA takes the Super Game Boy, or leaves it, only as the game starts; till then the
        // game keeps the colours it has.
        if !waits || self.core == Core::Armgba {
            self.palette_pending = Some(self.shown_gb_colors());
        }
        self.persist();
        if waits {
            self.hud.toast(Toast::PaletteNextStart, self.now());
        }
        to
    }

    /// Whether `to` asks for another console than the game started on, which only a restart
    /// brings: on armGBA, its Game Boy Color (for Auto) or an original Game Boy; slotPlus 3.3:
    /// on mGBA, the Super Game Boy or not, for a game that can run on one.
    fn palette_waits(&self, to: GbColors) -> bool {
        let armgba = self.core == Core::Armgba
            && crate::core::armgba_colours_it(to) != self.palette_started_coloured;
        let sgb = self.palette_takes_sgb && (to == GbColors::Sgb) != self.palette_started_sgb;
        self.palette_live && (armgba || sgb)
    }

    pub fn set_quick_palette_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_palette_faces = Some([dim, lit]);
    }

    fn playing_row(&self, row: QuickRow) -> QuickRow {
        let hardware = match self.playing_platform().hardware() {
            #[cfg(feature = "nds")]
            Platform::Nds => Platform::Gba,
            p => p,
        };
        match (row, hardware) {
            (QuickRow::Shader, Platform::Gba) => QuickRow::GbaShader,
            (QuickRow::Shader, Platform::Gb) => QuickRow::GbShader,
            (QuickRow::Shader, Platform::Gbc) => QuickRow::GbcShader,
            (QuickRow::ColourCorrection, Platform::Gba) => QuickRow::GbaColourCorrection,
            (QuickRow::ColourCorrection, Platform::Gb) => QuickRow::GbColourCorrection,
            (QuickRow::ColourCorrection, Platform::Gbc) => QuickRow::GbcColourCorrection,
            (QuickRow::Bezel, Platform::Gba) => QuickRow::GbaBezel,
            (QuickRow::Bezel, Platform::Gb) => QuickRow::GbBezel,
            (QuickRow::Bezel, Platform::Gbc) => QuickRow::GbcBezel,
            (QuickRow::Shader, Platform::Ws) => QuickRow::WsShader,
            (QuickRow::Shader, Platform::Lynx) => QuickRow::LynxShader,
            (QuickRow::Bezel, Platform::Ws) => QuickRow::WsBezel,
            (QuickRow::Bezel, Platform::Lynx) => QuickRow::LynxBezel,
            (QuickRow::Shader, Platform::Gg) => QuickRow::GgShader,
            (QuickRow::Bezel, Platform::Gg) => QuickRow::GgBezel,
            (QuickRow::Shader, Platform::Ngp) => QuickRow::NgpShader,
            (QuickRow::Bezel, Platform::Ngp) => QuickRow::NgpBezel,
            (QuickRow::Shader, Platform::Tg16) => QuickRow::Tg16Shader,
            (QuickRow::Shader, Platform::Nds) => QuickRow::NdsShader,
            (QuickRow::Bezel, Platform::Tg16) => QuickRow::Tg16Bezel,
            (QuickRow::Bezel, Platform::Nds) => QuickRow::NdsBezel,
            (QuickRow::Shader, Platform::Pm) => QuickRow::PmShader,
            (QuickRow::Shader, Platform::Pico8) => QuickRow::Pico8Shader,
            (QuickRow::Shader, Platform::Nes) => QuickRow::NesShader,
            (QuickRow::Shader, Platform::Snes) => QuickRow::SnesShader,
            (QuickRow::Shader, Platform::N64) => QuickRow::N64Shader,
            (QuickRow::Shader, Platform::Sms) => QuickRow::SmsShader,
            (QuickRow::Shader, Platform::Md) => QuickRow::MdShader,
            (QuickRow::Shader, Platform::Sega32x) => QuickRow::Sega32xShader,
            (QuickRow::Scale, Platform::N64) => QuickRow::N64Scale,
            (QuickRow::Scale, Platform::Sms) => QuickRow::SmsScale,
            (QuickRow::Scale, Platform::Md) => QuickRow::MdScale,
            (QuickRow::Scale, Platform::Sega32x) => QuickRow::Sega32xScale,
            (QuickRow::Bezel, Platform::Pm) => QuickRow::PmBezel,
            (QuickRow::Stretch, Platform::Pm) => QuickRow::PmFullScreen,
            (QuickRow::Stretch, Platform::Pico8) => QuickRow::Pico8Fill,
            (QuickRow::Scale, Platform::Gba) => QuickRow::GbaScale,
            (QuickRow::Scale, Platform::Gb) => QuickRow::GbScale,
            (QuickRow::Scale, Platform::Gbc) => QuickRow::GbcScale,
            (QuickRow::Scale, Platform::Ws) => QuickRow::WsScale,
            (QuickRow::Scale, Platform::Lynx) => QuickRow::LynxScale,
            (QuickRow::Scale, Platform::Ngp) => QuickRow::NgpScale,
            (QuickRow::Scale, Platform::Nes) => QuickRow::NesScale,
            (QuickRow::Aspect, Platform::Nes) => QuickRow::NesAspect,
            (QuickRow::Scale, Platform::Snes) => QuickRow::SnesScale,
            (QuickRow::Aspect, Platform::Snes) => QuickRow::SnesAspect,
            (QuickRow::Scale, Platform::Tg16) => QuickRow::Tg16Scale,
            (QuickRow::Stretch, Platform::Gb) => QuickRow::GbStretch,
            (QuickRow::Stretch, Platform::Gbc) => QuickRow::GbcStretch,
            (QuickRow::PlayBrightness, _) => QuickRow::Brightness,
            (QuickRow::PlayBlueLight, _) => QuickRow::BlueLight,
            (QuickRow::PlaySaturation, _) => QuickRow::Saturation,
            (QuickRow::PlayContrast, _) => QuickRow::Contrast,
            (row, _) => row,
        }
    }

    pub fn quick_value(&self, row: QuickRow) -> Option<QuickValue> {
        if crate::edition::is_core() {
            if let Some(value) = self.core_value(row) {
                return Some(value);
            }
        }
        match row {
            // The in-game rows show the playing system's own row. A system
            // with no row of its own (no colour correction on a WonderSwan,
            // Lynx, Game Gear or NeoGeo Pocket, no Scale or Stretch off the
            // Game Boy family) has no value to show.
            QuickRow::Shader
            | QuickRow::ColourCorrection
            | QuickRow::Scale
            | QuickRow::Aspect
            | QuickRow::Stretch => match self.playing_row(row) {
                own if own == row => None,
                own => self.quick_value(own),
            },
            QuickRow::PlayBrightness
            | QuickRow::PlayBlueLight
            | QuickRow::PlaySaturation
            | QuickRow::PlayContrast => self.quick_value(self.playing_row(row)),
            QuickRow::GbaScale => Some(scale_value(self.resolved_scale(Platform::Gba))),
            QuickRow::GbScale => Some(scale_value(self.resolved_scale(Platform::Gb))),
            QuickRow::GbcScale => Some(scale_value(self.resolved_scale(Platform::Gbc))),
            QuickRow::WsScale => Some(scale_value(self.resolved_scale(Platform::Ws))),
            QuickRow::LynxScale => Some(scale_value(self.resolved_scale(Platform::Lynx))),
            QuickRow::NgpScale => Some(scale_value(self.resolved_scale(Platform::Ngp))),
            QuickRow::NesScale => Some(scale_value(self.resolved_scale(Platform::Nes))),
            QuickRow::NesAspect => Some(match self.state.nes_tv_aspect {
                true => QuickValue::FourByThree,
                false => QuickValue::Uncorrected,
            }),
            QuickRow::SnesScale => Some(scale_value(self.resolved_scale(Platform::Snes))),
            QuickRow::N64Scale => Some(scale_value(self.resolved_scale(Platform::N64))),
            QuickRow::SmsScale => Some(scale_value(self.resolved_scale(Platform::Sms))),
            QuickRow::MdScale => Some(scale_value(self.resolved_scale(Platform::Md))),
            QuickRow::Sega32xScale => Some(scale_value(self.resolved_scale(Platform::Sega32x))),
            QuickRow::N64Overclock => Some(match self.state.overclock_n64 {
                N64Overclock::Off => QuickValue::Off,
                N64Overclock::X1_5 => QuickValue::Speed1_5,
                N64Overclock::X2 => QuickValue::Speed2,
            }),
            QuickRow::N64FrameSkip => Some(if self.state.frameskip_n64 {
                QuickValue::Auto
            } else {
                QuickValue::Off
            }),
            QuickRow::SnesAspect => Some(match self.state.snes_tv_aspect {
                true => QuickValue::FourByThree,
                false => QuickValue::Uncorrected,
            }),
            QuickRow::Tg16Scale => Some(scale_value(self.resolved_scale(Platform::Tg16))),
            QuickRow::GbStretch => Some(stretch_value(self.resolved_stretch(Platform::Gb))),
            QuickRow::GbcStretch => Some(stretch_value(self.resolved_stretch(Platform::Gbc))),
            QuickRow::GbaBlending => Some(blending_value(self.state.blending_gba)),
            QuickRow::GbcBlending => Some(blending_value(self.state.blending_gbc)),
            QuickRow::GbBlending => Some(blending_value(self.state.blending_gb)),
            QuickRow::Blending => Some(blending_value(self.blending_in_play())),
            QuickRow::Brightness => Some(QuickValue::level(self.brightness_level())),
            QuickRow::BlueLight => Some(match self.state.blue_light {
                0 => QuickValue::Off,
                n => QuickValue::level(n),
            }),
            QuickRow::Saturation => Some(match self.state.saturation {
                0 => QuickValue::Off,
                n => QuickValue::level(n),
            }),
            QuickRow::Contrast => Some(match self.state.contrast {
                0 => QuickValue::Off,
                n => QuickValue::level(n),
            }),
            QuickRow::ScreenGeneral => None,
            QuickRow::FastForward => {
                QuickValue::speed_with(self.state.ff_speed, self.state.ff_sound)
            }
            QuickRow::FastForwardSound => Some(QuickValue::flag(self.state.ff_sound)),
            QuickRow::GbaColourCorrection => {
                Some(QuickValue::flag(self.state.colour_correction_gba))
            }
            QuickRow::GbColourCorrection => Some(QuickValue::flag(self.state.colour_correction_gb)),
            QuickRow::GbcColourCorrection => {
                Some(QuickValue::flag(self.state.colour_correction_gbc))
            }
            QuickRow::GbaShader => Some(shader_value(self.gba_shader())),
            QuickRow::GbShader => Some(shader_value(self.gb_shader_shown(self.state.shader_gb))),
            QuickRow::GbcShader => Some(shader_value(self.gb_shader_shown(self.state.shader_gbc))),
            QuickRow::WsShader => Some(shader_value(self.state.shader_ws)),
            QuickRow::LynxShader => Some(shader_value(self.state.shader_lynx)),
            QuickRow::GgShader => Some(shader_value(self.state.shader_gg)),
            QuickRow::NgpShader => Some(shader_value(self.state.shader_ngp)),
            QuickRow::Tg16Shader => Some(shader_value(self.state.shader_tg16)),
            QuickRow::NdsShader => Some(shader_value(self.state.shader_nds)),
            QuickRow::PmShader => Some(shader_value(self.state.shader_pm)),
            QuickRow::Pico8Shader => Some(shader_value(self.state.shader_pico8)),
            QuickRow::NesShader => Some(shader_value(self.state.shader_nes)),
            QuickRow::SnesShader => Some(shader_value(self.state.shader_snes)),
            QuickRow::N64Shader => Some(shader_value(self.state.shader_n64)),
            QuickRow::SmsShader => Some(shader_value(self.state.shader_sms)),
            QuickRow::MdShader => Some(shader_value(self.state.shader_md)),
            QuickRow::Sega32xShader => Some(shader_value(self.state.shader_32x)),
            QuickRow::PmFullScreen => Some(QuickValue::flag(self.state.pm_full_screen)),
            QuickRow::Pico8Fill => Some(QuickValue::flag(self.pico8_filled())),
            QuickRow::Rumble => Some(match (self.state.rumble, self.rumble_levels()) {
                (false, _) => QuickValue::Off,
                (true, false) => QuickValue::On,
                (true, true) => RUMBLE_LEVELS[usize::from(self.state.rumble_level.min(2))],
            }),
            QuickRow::MatchRefresh => Some(QuickValue::flag(self.state.match_refresh)),
            QuickRow::LeftStick => Some(QuickValue::flag(self.state.left_stick_dpad)),
            QuickRow::ResumeInsert => Some(QuickValue::resume(
                self.state.resume_insert,
                self.state.resume_power_on,
            )),
            QuickRow::ResumePowerOn => Some(QuickValue::flag(self.state.resume_power_on)),
            QuickRow::Rewind => Some(QuickValue::flag(self.state.rewind)),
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
            | QuickRow::PlaySysPico8 => None,
            QuickRow::SysFastForward => {
                let p = self.state.play_for(self.page_system());
                QuickValue::speed_with(p.ff_speed, p.ff_sound)
            }
            QuickRow::SysRewind => Some(QuickValue::flag(self.state.play_for(self.page_system()).rewind)),
            QuickRow::SysRumble => Some(QuickValue::flag(self.state.play_for(self.page_system()).rumble)),
            QuickRow::SysLeftStick => {
                Some(QuickValue::flag(self.state.play_for(self.page_system()).left_stick_dpad))
            }
            QuickRow::SysResume => {
                let p = self.state.play_for(self.page_system());
                Some(QuickValue::resume(p.resume_insert, p.resume_power_on))
            }
            QuickRow::SysDefaultCore => QuickValue::core(self.system_core(self.page_system())),
            QuickRow::Recents => Some(if self.state.show_recents {
                QuickValue::Show
            } else {
                QuickValue::Hide
            }),
            QuickRow::CartSlot => Some(if self.state.bespoke_slot {
                QuickValue::SlotBespoke
            } else {
                QuickValue::SlotDefault
            }),
            QuickRow::ShelfMode => Some(match self.state.shelf_mode {
                ShelfMode::All => QuickValue::All,
                ShelfMode::Collections => QuickValue::Collections,
            }),
            QuickRow::KidMode => Some(match self.state.kid_mode {
                KidMode::Off => QuickValue::Off,
                KidMode::OneShelf => QuickValue::OneShelf,
                KidMode::Shelves => QuickValue::Shelves,
            }),
            QuickRow::ShowTitles => Some(if self.state.show_titles {
                QuickValue::Show
            } else {
                QuickValue::Hide
            }),
            QuickRow::BatteryDisplay => Some(match self.state.battery_display {
                BatteryDisplay::Both => QuickValue::Both,
                BatteryDisplay::Icon => QuickValue::Icon,
                BatteryDisplay::Percent => QuickValue::Percentage,
            }),
            QuickRow::WallpaperTint => Some(match self.state.wallpaper_tint {
                WallpaperTint::Off => QuickValue::Off,
                WallpaperTint::Low => QuickValue::Low,
                WallpaperTint::Medium => QuickValue::Medium,
                WallpaperTint::High => QuickValue::High,
            }),
            QuickRow::LidOff => QuickValue::LID_OFF
                .into_iter()
                .find(|v| v.minutes() == Some(self.lid_off_min())),
            QuickRow::Theme => Some(if self.light() {
                QuickValue::Light
            } else {
                QuickValue::Dark
            }),
            QuickRow::WifiPower => Some(QuickValue::flag(!self.state.wifi_off)),
            QuickRow::RaEncore => Some(QuickValue::flag(self.achievement_settings.encore)),
            QuickRow::ShrinkWrap => Some(QuickValue::flag(self.state.shrink_wrap)),
            QuickRow::Stamps => Some(QuickValue::flag(self.state.stamps)),
            QuickRow::MonthlySummary => Some(QuickValue::flag(self.state.monthly)),
            QuickRow::PadSwap => Some(QuickValue::flag(self.state.pad_swap)),
            QuickRow::ShelfLifeSwitch => Some(QuickValue::flag(
                self.state.shrink_wrap || self.state.dust || self.state.wear,
            )),
            QuickRow::KidAllowance => Some(
                QuickValue::ALLOWANCE
                    .into_iter()
                    .find(|v| v.minutes().map_or(0, u16::from) == self.state.kid_allowance)
                    .unwrap_or(QuickValue::Off),
            ),
            QuickRow::KidVolumeCap => Some(
                QuickValue::VOLUME_CAP
                    .into_iter()
                    .find(|v| v.cap().unwrap_or(0) == self.state.kid_volume_cap)
                    .unwrap_or(QuickValue::Off),
            ),
            QuickRow::KidBedtime => Some(
                self.state
                    .kid_bedtime
                    .and_then(|at| QuickValue::clock(at, self.state.clock_24h))
                    .unwrap_or(QuickValue::Off),
            ),
            QuickRow::KidWake => QuickValue::clock(self.state.kid_wake, self.state.clock_24h),
            QuickRow::Mono => Some(QuickValue::flag(self.state.mono)),
            QuickRow::EditCarts => Some(QuickValue::flag(self.state.edit_carts)),
            QuickRow::ScDoubleTap => Some(match self.state.double_tap_states {
                true => QuickValue::TapStates,
                false => QuickValue::TapSwitcher,
            }),
            QuickRow::SwapCart => None,
            QuickRow::Dust => Some(QuickValue::flag(self.state.dust)),
            QuickRow::Wear => Some(QuickValue::flag(self.state.wear)),
            QuickRow::CleanResets => Some(match self.state.clean_resets {
                CleanResets::Wear => QuickValue::WearOnly,
                CleanResets::Dust => QuickValue::DustOnly,
                CleanResets::Both => QuickValue::Both,
                CleanResets::Disabled => QuickValue::Disabled,
            }),
            QuickRow::ShelfLife | QuickRow::DefaultCores => None,
            QuickRow::DefaultCoreGba
            | QuickRow::DefaultCoreGbav
            | QuickRow::DefaultCoreGb
            | QuickRow::DefaultCoreGbc
            | QuickRow::DefaultCorePico8 => row
                .default_core_system()
                .and_then(|system| QuickValue::core(self.system_core(system))),
            QuickRow::RommProtocol => Some(match self.romm.protocol {
                crate::romm::Protocol::Https => QuickValue::Https,
                crate::romm::Protocol::Http => QuickValue::Http,
            }),
            QuickRow::RommSelfSigned => Some(QuickValue::flag(self.romm.self_signed)),
            QuickRow::ShelfSend => Some(QuickValue::flag(!self.shelf.conf.paused)),
            QuickRow::RetroShelf
            | QuickRow::ShelfLink
            | QuickRow::ShelfStatus
            | QuickRow::ShelfUnlink => None,
            QuickRow::Achievements
            | QuickRow::RaUsername
            | QuickRow::RaPassword
            | QuickRow::RaMode
            | QuickRow::RaDownload
            | QuickRow::RaSetsStatus
            | QuickRow::RaSetsSystems
            | QuickRow::RaSetsFound
            | QuickRow::RaSetsNone
            | QuickRow::RaSetsBadges
            | QuickRow::Romm
            | QuickRow::RommServer
            | QuickRow::KidShelf
            | QuickRow::Nickname
            | QuickRow::Language
            | QuickRow::RommPort
            | QuickRow::RommPair
            | QuickRow::RommStatus
            | QuickRow::RommPairedServer
            | QuickRow::RommDisconnect
            | QuickRow::DateTime
            | QuickRow::FetchArt
            | QuickRow::Network
            | QuickRow::Wifi
            | QuickRow::Networks
            | QuickRow::CheckUpdates
            | QuickRow::Server
            | QuickRow::About
            | QuickRow::CleanAllCarts
            | QuickRow::PrintMonth
            | QuickRow::Screen
            | QuickRow::Game
            | QuickRow::Wallpaper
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
            | QuickRow::Palette
            | QuickRow::GbPalette
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb
            | QuickRow::GbBezel
            | QuickRow::GbcBezel
            | QuickRow::GbaOverlay
            | QuickRow::GbOverlay
            | QuickRow::GbcOverlay
            | QuickRow::Overlay
            | QuickRow::GbaBezel
            | QuickRow::WsBezel
            | QuickRow::LynxBezel
            | QuickRow::GgBezel
            | QuickRow::NgpBezel
            | QuickRow::Tg16Bezel
            | QuickRow::NdsBezel
            | QuickRow::PmBezel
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
            | QuickRow::Bezel
            | QuickRow::General
            | QuickRow::System
            | QuickRow::Online
            | QuickRow::Kid
            | QuickRow::ShelfPrev
            | QuickRow::ShelfNext
            | QuickRow::ShelfFavorite
            | QuickRow::ShelfForget
            | QuickRow::CollPrev
            | QuickRow::CollNext
            | QuickRow::PlayControls
            | QuickRow::Shortcuts
            | QuickRow::GameUp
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
            | QuickRow::GameTurboB
            | QuickRow::ScSave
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
            | QuickRow::ScTurbo
            | QuickRow::Controls
            | QuickRow::ControlsShelf
            | QuickRow::ControlsCollections
            | QuickRow::ControlsInGame => None,
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt => None,
        }
    }

    pub fn set_quick_menu_faces(&mut self, faces: QuickMenuFaces) {
        self.quick_menu_faces = Some(faces);
    }

    pub fn set_quick_clock_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_clock_faces = Some([dim, lit]);
    }

    pub fn set_quick_wallpaper_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_wallpaper_faces = Some([dim, lit]);
    }

    pub fn set_quick_network_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_network_faces = Some([dim, lit]);
    }

    pub fn set_quick_romm_faces(&mut self, faces: [Option<[(TexId, u32, u32); 2]>; 6]) {
        self.quick_romm_faces = faces;
    }

    pub fn set_quick_kid_shelf_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_kid_shelf_faces = Some([dim, lit]);
    }

    pub fn set_quick_nickname_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_nickname_faces = Some([dim, lit]);
    }

    pub fn set_quick_language_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_language_faces = Some([dim, lit]);
    }

    /// slotPlus 3.4: the language slot speaks, by its own name.
    pub fn language_name(&self) -> String {
        match self.state.language.is_empty() {
            true => slot_ui::lang::ENGLISH.to_string(),
            false => self.state.language.clone(),
        }
    }

    /// slotPlus 3.4: the languages System → Language steps through: English, then the card's.
    pub fn language_choices(&self) -> Vec<String> {
        std::iter::once(slot_ui::lang::ENGLISH.to_string())
            .chain(self.languages.iter().map(|l| l.name.clone()))
            .collect()
    }

    /// slotPlus 3.4: the language the Language row shows: the one stepped to, or the one in use.
    pub fn language_shown(&self) -> String {
        self.language_pending
            .clone()
            .unwrap_or_else(|| self.language_name())
    }

    /// slotPlus 3.4: Left/Right on System → Language steps the row to the next language (or the
    /// one before); nothing changes until A.
    fn step_language(&mut self, forward: bool) {
        let choices = self.language_choices();
        let n = choices.len();
        if n < 2 {
            return self.refuse();
        }
        let at = choices
            .iter()
            .position(|c| *c == self.language_shown())
            .unwrap_or(0);
        let to = choices[if forward { (at + 1) % n } else { (at + n - 1) % n }].clone();
        self.language_pending = (to != self.language_name()).then_some(to);
    }

    /// slotPlus 3.4: A on System → Language keeps the language stepped to, and slot starts again
    /// in it: its words are drawn once, as it starts. With nothing stepped to, A does nothing.
    fn confirm_language(&mut self) {
        let Some(to) = self.language_pending.take() else {
            return self.refuse();
        };
        self.state.language = match to.as_str() {
            slot_ui::lang::ENGLISH => String::new(),
            name => name.to_string(),
        };
        eprintln!("slot: language: {to} chosen, starting again");
        self.persist();
        self.settle_saves();
        self.relaunching = true;
    }

    pub fn nickname(&self) -> String {
        if self.state.nickname.is_empty() {
            self.device_name().to_string()
        } else {
            self.state.nickname.clone()
        }
    }

    pub fn nickname_set(&self) -> bool {
        !self.state.nickname.is_empty()
    }

    fn device_name(&self) -> &'static str {
        match self.panel {
            (720, 480) => "RG SP",
            (640, 480) => "RG35XXSP",
            _ => "slot",
        }
    }

    pub fn set_kid_icon_faces(&mut self, faces: [(TexId, u32, u32); 2]) {
        self.kid_icon_faces = Some(faces);
    }

    fn draw_kid_icon(&self, out: &mut Vec<Draw>) {
        if !self.kid_locked() {
            return;
        }
        let wifi = self.wifi_up().then(|| self.wifi_face()).flatten();
        let face = self.kid_icon_faces.map(|f| f[usize::from(self.light())]);
        slot_ui::draw_kid_icon(
            self.canvas(),
            self.gauge(),
            wifi,
            self.shelf_clock,
            face,
            out,
        );
    }

    pub fn set_clean_all_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.clean_all_faces = faces;
    }

    /// slotPlus: the Clean All Carts prompt is up.
    pub fn clean_all_prompt(&self) -> bool {
        self.clean_all.is_some()
    }

    /// slotPlus: whole seconds of B still to hold, while it's held.
    pub fn clean_all_countdown(&self) -> Option<u64> {
        let since = self.clean_all.flatten()?;
        let left = CLEAN_ALL_HOLD_MS.saturating_sub(self.now().saturating_sub(since));
        Some(left.div_ceil(1000).max(1))
    }

    fn clean_all_input(&mut self, action: Action) {
        let now = self.now();
        match action {
            Action::GbaDown(Btn::B) => self.clean_all = Some(Some(now)),
            // A quick tap of B backs out, as B does anywhere; let go during the count and
            // it starts again.
            Action::GbaUp(Btn::B) => match self.clean_all.flatten() {
                Some(at) if now.saturating_sub(at) < CLEAN_ALL_TAP_MS => self.clean_all = None,
                _ => self.clean_all = Some(None),
            },
            Action::GbaDown(Btn::A) => self.clean_all = None,
            _ => {}
        }
    }

    fn clean_all_tick(&mut self) {
        let Some(Some(at)) = self.clean_all else {
            return;
        };
        if self.now().saturating_sub(at) >= CLEAN_ALL_HOLD_MS {
            self.clean_all = None;
            self.clean_all_carts();
        }
    }

    /// slotPlus Shelf Life: every cart on the card wiped of its dust and wear, and every
    /// sealed one opened, whatever Clean Button Resets says.
    pub fn clean_all_carts(&mut self) {
        let now = self.unix_now();
        let games: Vec<(Platform, String)> =
            self.carts().map(|c| (c.platform, c.stem.clone())).collect();
        self.play_log
            .clean_all(games.iter().map(|(p, s)| (*p, s.as_str())), now);
        self.save_play_log();
        self.reface_all();
        self.hud.toast(Toast::CartsCleaned, self.now());
    }

    fn draw_clean_all(&self, out: &mut Vec<Draw>) {
        let faces = &self.clean_all_faces;
        let [title, d1, d2, d3, no, yes, keep, counts @ ..] = &faces[..] else {
            return;
        };
        let Some(left) = self.clean_all_countdown() else {
            return self.draw_prompt(&[*title, *d1, *d2, *d3, *no, *yes], out);
        };
        let n = (left as usize).clamp(1, counts.len().max(1));
        let Some(count) = counts.get(counts.len().saturating_sub(n)) else {
            return;
        };
        self.draw_prompt(&[*title, *keep, *count, *no, *yes], out);
        // A bar filling as the count runs down.
        let since = self.clean_all.flatten().unwrap_or(self.now());
        let done = (self.now().saturating_sub(since) as f32 / CLEAN_ALL_HOLD_MS as f32).min(1.0);
        let (w, h) = (CLEAN_ALL_BAR_W, 6.0);
        let x = self.canvas().centred(w).floor();
        let y = (self.canvas().h * 0.74).floor();
        out.push(Draw::Rect {
            x,
            y,
            w,
            h,
            colour: [1.0, 1.0, 1.0, 0.18],
        });
        out.push(Draw::Rect {
            x,
            y,
            w: w * done,
            h,
            colour: [1.0, 1.0, 1.0, 0.9],
        });
    }

    pub fn set_kid_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.kid_faces = faces;
    }

    pub fn kid_locked(&self) -> bool {
        self.state.kid_mode != KidMode::Off && !self.kid_unlocked
    }

    pub fn kid_prompt(&self) -> Option<KidMode> {
        self.kid_prompt
    }

    pub fn unlock_kid_mode(&mut self) {
        if self.state.kid_mode == KidMode::Off {
            return;
        }
        self.kid_unlocked = true;
        self.kid_lock_on_close = false;
        self.kid_toast_due = true;
        let seated = match &self.phase {
            Phase::Inserting { cart, .. }
            | Phase::Playing { cart }
            | Phase::Ejecting { cart, .. } => Some(cart.clone()),
            _ => None,
        };
        if let Some(stem) = seated {
            if let Some((at, i)) = self.seat_of(&stem, self.state.cart_platform) {
                self.shelf_at = at;
                self.shelves[at].1.select(i);
                return;
            }
        }
        if self.shelves[self.shelf_at].0 == Rack::AllGames {
            if let Some(to) = (0..self.shelves.len()).find_map(|at| self.row_target(at)) {
                self.land_on(to);
            }
        }
    }

    fn kid_one_shelf(&self) -> bool {
        self.kid_locked() && self.state.kid_mode == KidMode::OneShelf
    }

    fn kid_shelf_at(&self) -> usize {
        let all = self.rack_at(Rack::AllGames).unwrap_or(0);
        (0..self.shelves.len())
            .find(|&at| {
                at != all
                    && self.rack_key(self.shelves[at].0) == self.state.kid_shelf
                    && !self.shelves[at].1.carts.is_empty()
            })
            .unwrap_or(all)
    }

    fn land_for_kid(&mut self) {
        if !self.kid_one_shelf() {
            return;
        }
        let to = self.kid_shelf_at();
        if to != self.shelf_at {
            self.land_on(to);
        }
    }

    fn restock_all_games(&mut self) {
        let Some(at) = self.rack_at(Rack::AllGames) else {
            return;
        };
        let mut carts: Vec<Cart> = self.carts().cloned().collect();
        // slotPlus 3.4: Book-On and Play-On after the games.
        carts.sort_by(|a, b| {
            let key = |c: &Cart| {
                let audio = slot_store::music::is_music(c);
                (audio, slot_store::sort_key(&c.stem), c.platform as u8)
            };
            key(a).cmp(&key(b))
        });
        self.restock(at, carts);
    }

    pub fn kid_shelf_choices(&self) -> Vec<String> {
        std::iter::once(slot_store::KID_SHELF_ALL.to_string())
            .chain(
                self.shelves
                    .iter()
                    .filter(|(r, s)| {
                        !matches!(r, Rack::Of(Platform::Gbav) | Rack::AllGames)
                            && !s.carts.is_empty()
                    })
                    .map(|(r, _)| self.rack_key(*r)),
            )
            .collect()
    }

    pub fn kid_shelf_text(&self) -> String {
        self.shelves
            .iter()
            .find(|(r, _)| self.rack_key(*r) == self.state.kid_shelf)
            .map(|(r, _)| self.rack_name(*r).to_string())
            .unwrap_or_else(|| t("All Games").to_string())
    }

    fn step_kid_mode(&mut self, right: bool) {
        let order = [KidMode::Off, KidMode::OneShelf, KidMode::Shelves];
        let at = order
            .iter()
            .position(|m| *m == self.state.kid_mode)
            .unwrap_or(0);
        let to = order[match right {
            true => (at + 1) % order.len(),
            false => (at + order.len() - 1) % order.len(),
        }];
        if self.state.kid_mode == KidMode::Off {
            self.kid_prompt = Some(to);
            return;
        }
        self.state.kid_mode = to;
        self.persist();
    }

    fn step_kid_shelf(&mut self, right: bool) {
        let choices = self.kid_shelf_choices();
        let n = choices.len();
        let at = choices
            .iter()
            .position(|c| *c == self.state.kid_shelf)
            .unwrap_or(0);
        self.state.kid_shelf = choices[match right {
            true => (at + 1) % n,
            false => (at + n - 1) % n,
        }]
        .clone();
        self.persist();
    }

    fn confirm_kid_mode(&mut self, mode: KidMode) {
        self.kid_prompt = None;
        self.state.kid_mode = mode;
        self.kid_unlocked = true;
        self.kid_lock_on_close = true;
        self.persist();
    }

    fn lock_kid_on_close(&mut self) {
        if !self.kid_lock_on_close || !matches!(self.phase, Phase::Shelf | Phase::Playing { .. }) {
            return;
        }
        self.kid_lock_on_close = false;
        self.kid_unlocked = false;
        self.land_for_kid();
    }

    /// RomM's values, then (slotPlus 3.4) RetroShelf's two.
    pub fn romm_texts(&self) -> [String; 6] {
        let host = self.romm.host();
        let server = match host.is_empty() {
            true => t("Not Set").to_string(),
            false if host.chars().count() > ROMM_HOST_SHOWN => {
                let head: String = host.chars().take(ROMM_HOST_SHOWN - 3).collect();
                format!("{head}...")
            }
            false => host.to_string(),
        };
        let row = match (self.romm.paired(), self.romm_online) {
            (false, _) => "SETUP",
            (true, true) => "ONLINE",
            (true, false) => "OFFLINE",
        }
        .to_string();
        let port = self.romm.port.map(|p| p.to_string()).unwrap_or_default();
        let status = self.romm_note.clone().unwrap_or(t("Paired").to_string());
        let [shelf, shelf_status] = self.shelf_texts();
        [row, server, port, status, shelf, shelf_status]
    }

    pub fn set_quick_bezel_faces(
        &mut self,
        platform: Platform,
        dim: (TexId, u32, u32),
        lit: (TexId, u32, u32),
    ) {
        self.quick_bezel_faces[bezel_slot(platform)] = Some([dim, lit]);
    }

    pub fn bezel_files(&self, platform: Platform) -> Vec<String> {
        match platform.hardware() == Platform::Gba && !self.framed_panel() {
            true => Vec::new(),
            false => self
                .root()
                .map(|root| crate::bezel::list(root, platform))
                .unwrap_or_default(),
        }
    }

    fn bezel_choices(&self, platform: Platform) -> Vec<BezelPick> {
        let mut choices = vec![BezelPick::None];
        // The Game Boy, Game Boy Color, Game Gear and NeoGeo Pocket have a bundled bezel.
        if slot_ui::has_default_game_bezel(platform) {
            choices.push(BezelPick::Default);
        }
        // The TurboGrafx-16 has two bundled, each under its own name.
        choices.extend(
            slot_ui::bundled_game_bezels(platform)
                .into_iter()
                .map(|name| BezelPick::Bundled(name.to_string())),
        );
        if self.framed_panel() {
            choices.push(BezelPick::Ags102);
        }
        let scale = self.resolved_scale(platform);
        choices.extend(
            self.bezel_files(platform)
                .into_iter()
                .filter(|name| slot_store::bezel_scale(name).is_none_or(|s| s == scale))
                .map(BezelPick::File),
        );
        choices
    }

    fn bezel_pick(&mut self, platform: Platform) -> &mut BezelPick {
        match platform {
            // slotPlus: PokeDaisy fills the screen with its own canvas, so no bezel is drawn
            // (`resolved_bezel`); its row, if ever reached, is its system's.
            Platform::Gba | Platform::Gbav | Platform::PdGba => &mut self.state.bezel_gba,
            Platform::PdGb => &mut self.state.bezel_gb,
            Platform::PdGbc => &mut self.state.bezel_gbc,
            Platform::PdNds => &mut self.state.bezel_nds,
            #[cfg(feature = "nds")]
            Platform::Nds => &mut self.state.bezel_gba,
            Platform::Gb => &mut self.state.bezel_gb,
            Platform::Gbc => &mut self.state.bezel_gbc,
            Platform::Ws => &mut self.state.bezel_ws,
            Platform::Lynx => &mut self.state.bezel_lynx,
            Platform::Gg => &mut self.state.bezel_gg,
            Platform::Ngp => &mut self.state.bezel_ngp,
            Platform::Tg16 => &mut self.state.bezel_tg16,
            Platform::Nds => &mut self.state.bezel_nds,
            Platform::Pm => &mut self.state.bezel_pm,
            // slotPlus 3.3: PICO-8 has no Bezel row (`in_game_hidden`) and no bezel
            // (`resolved_bezel`); this is never reached for it. Nor for the NES.
            Platform::Pico8 | Platform::Nes | Platform::Snes | Platform::N64 | Platform::Sms | Platform::Md | Platform::Sega32x => {
                &mut self.state.bezel_pm
            }
        }
    }

    pub fn resolved_bezel(&self, platform: Platform) -> BezelPick {
        let pick = match platform {
            Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => {
                return BezelPick::None
            }
            // slotPlus 3.3: no PICO-8 bezels yet.
            Platform::Pico8 | Platform::Nes | Platform::Snes | Platform::N64 | Platform::Sms | Platform::Md | Platform::Sega32x => {
                return BezelPick::None
            }
            Platform::Gba | Platform::Gbav => &self.state.bezel_gba,
            #[cfg(feature = "nds")]
            Platform::Nds => &self.state.bezel_gba,
            Platform::Gb => &self.state.bezel_gb,
            Platform::Gbc => &self.state.bezel_gbc,
            Platform::Ws => &self.state.bezel_ws,
            Platform::Lynx => &self.state.bezel_lynx,
            Platform::Gg => &self.state.bezel_gg,
            Platform::Ngp => &self.state.bezel_ngp,
            Platform::Tg16 => &self.state.bezel_tg16,
            Platform::Nds => &self.state.bezel_nds,
            Platform::Pm => &self.state.bezel_pm,
        };
        let choices = self.bezel_choices(platform);
        if choices.contains(pick) {
            return pick.clone();
        }
        let BezelPick::File(name) = pick else {
            return BezelPick::None;
        };
        slot_store::bezel_for_scale(name, self.resolved_scale(platform))
            .map(BezelPick::File)
            .filter(|swapped| choices.contains(swapped))
            .unwrap_or(BezelPick::None)
    }

    pub fn overlay_frame(&self) -> (u32, u32) {
        match slot_gfx::fills(self.panel) {
            true => slot_gfx::panel_pixels(self.panel),
            false => (slot_gfx::OUT_W, slot_gfx::OUT_H),
        }
    }

    pub fn overlay_entries(&self, platform: Platform) -> Vec<slot_store::OverlayEntry> {
        let frame = self.overlay_frame();
        let Some(root) = self.root() else {
            return Vec::new();
        };
        let now = std::time::Instant::now();
        let mut cache = self
            .overlay_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(scan) = cache.iter().find(|s| {
            s.platform == platform.hardware()
                && s.frame == frame
                && now.duration_since(s.at) < OVERLAY_RESCAN
        }) {
            return scan.entries.clone();
        }
        let entries = crate::overlay::usable(root, platform, frame, frame);
        cache.retain(|s| s.platform != platform.hardware());
        cache.push(OverlayScan {
            platform: platform.hardware(),
            frame,
            at: now,
            entries: entries.clone(),
        });
        entries
    }

    fn overlay_pick(&mut self, platform: Platform) -> &mut Option<String> {
        match platform {
            Platform::Gba | Platform::Gbav => &mut self.state.overlay_gba,
            #[cfg(feature = "nds")]
            Platform::Nds => &mut self.state.overlay_nds,
            Platform::Gb => &mut self.state.overlay_gb,
            Platform::Gbc
            | Platform::Ws
            | Platform::Lynx
            | Platform::Gg
            | Platform::Ngp
            | Platform::Tg16
            | Platform::Nds
            | Platform::Pm
            | Platform::Nes
            | Platform::Snes
            | Platform::N64
            | Platform::Sms
            | Platform::Md
            | Platform::Sega32x
            | Platform::Pico8 => &mut self.state.overlay_gbc,
            Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => {
                &mut self.state.overlay_gbc
            }
        }
    }

    pub fn resolved_overlay(&self, platform: Platform) -> Option<slot_store::OverlayEntry> {
        let pick = match platform {
            Platform::Gba | Platform::Gbav => &self.state.overlay_gba,
            #[cfg(feature = "nds")]
            Platform::Nds => &self.state.overlay_nds,
            Platform::Gb => &self.state.overlay_gb,
            Platform::Gbc => &self.state.overlay_gbc,
            Platform::Ws
            | Platform::Lynx
            | Platform::Gg
            | Platform::Ngp
            | Platform::Tg16
            | Platform::Nds
            | Platform::Pm
            | Platform::Nes
            | Platform::Snes
            | Platform::N64
            | Platform::Sms
            | Platform::Md
            | Platform::Sega32x
            | Platform::Pico8 => return None,
            Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => return None,
        };
        let name = pick.as_deref()?;
        self.overlay_entries(platform)
            .into_iter()
            .find(|e| e.name == name)
    }

    pub fn overlay_label(&self, platform: Platform) -> String {
        self.resolved_overlay(platform)
            .map_or_else(|| t("Off").to_string(), |e| e.name)
    }

    fn cycle_overlay(&mut self, platform: Platform, right: bool) {
        let mut choices: Vec<Option<String>> = vec![None];
        choices.extend(
            self.overlay_entries(platform)
                .into_iter()
                .map(|e| Some(e.name)),
        );
        let now = self.resolved_overlay(platform).map(|e| e.name);
        let at = choices.iter().position(|c| *c == now).unwrap_or(0);
        let n = choices.len();
        *self.overlay_pick(platform) = choices[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
        .clone();
    }

    pub fn set_quick_overlay_faces(
        &mut self,
        platform: Platform,
        dim: (TexId, u32, u32),
        lit: (TexId, u32, u32),
    ) {
        self.quick_overlay_faces[overlay_slot(platform)] = Some([dim, lit]);
    }

    fn cycle_bezel(&mut self, platform: Platform, right: bool) {
        let choices = self.bezel_choices(platform);
        let key = self.resolved_bezel(platform).key();
        let at = choices.iter().position(|c| c.key() == key).unwrap_or(0);
        let n = choices.len();
        *self.bezel_pick(platform) = choices[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
        .clone();
    }

    pub fn sp_frame(&self) -> bool {
        self.resolved_bezel(self.playing_platform()) == BezelPick::Ags102
            && !self.game_layout().panel
    }

    pub fn picture_on_top(&self) -> bool {
        if self.sp_frame() {
            return true;
        }
        let layout = self.game_layout();
        matches!(
            self.resolved_bezel(self.playing_platform()),
            BezelPick::File(_)
        ) && self.shown_game_bezel().is_some()
            && !layout.panel
            && slot_gfx::hole_on_top(&self.bezel_column, self.panel, self.picture_in_band(layout))
    }

    fn picture_in_band(&self, layout: GameLayout) -> (f32, f32) {
        let [_, y, _, h] = layout.rect;
        let (top, tall) = match self.source_rect() == WHOLE_TEXTURE {
            true if self.sgb_bordered() => (0.0, 1.0),
            true => {
                let rows = self.playing_platform().picture().1 as f32;
                let src = slot_gfx::SRC_H as f32;
                ((src - rows) / 2.0 / src, rows / src)
            }
            false => (0.0, 1.0),
        };
        ((y + h * top) / OUT_H as f32, h * tall / OUT_H as f32)
    }

    pub fn set_game_bezel(&mut self, tex: Option<TexId>) {
        self.game_bezel = tex;
    }

    pub fn set_bezel_column(&mut self, column: Vec<u8>) {
        self.bezel_column = column;
    }

    pub fn shown_game_bezel(&self) -> Option<TexId> {
        if self.picture_fills() || self.table_panel() {
            return None;
        }
        if self.resolved_bezel(self.playing_platform()) == BezelPick::Default
            && self.bezel_art().is_none()
        {
            return None;
        }
        self.game_bezel
    }

    pub fn bezel_art(&self) -> Option<BezelArt> {
        if self.picture_fills() || self.table_panel() {
            return None;
        }
        let gba = self.playing_platform().hardware() == Platform::Gba;
        match (self.picture().0, self.framed_panel()) {
            (Sizing::Band, _) => Some(BezelArt::Default),
            _ if gba => None,
            (Sizing::Integer, false) => Some(BezelArt::Default),
            (Sizing::Integer, true) => Some(BezelArt::Integer4x3),
            (Sizing::Fit, false) => Some(BezelArt::Fit3x2),
            (Sizing::Fit, true) => Some(BezelArt::Fit4x3),
            (Sizing::Panel | Sizing::IntegerPlus, _) => None,
        }
    }

    pub fn wallpaper_files(&self) -> Vec<String> {
        self.root().map(crate::wallpaper::list).unwrap_or_default()
    }

    fn give_wallpapers(&mut self, root: &Path) {
        if self.state.wallpapers_given {
            return;
        }
        if let Err(e) = crate::wallpaper::give(root) {
            eprintln!("slot: wallpapers: {e}");
            return;
        }
        self.state.wallpaper = match &self.state.wallpaper {
            WallpaperPick::Default => WallpaperPick::File(crate::wallpaper::SLOT_FILE.into()),
            WallpaperPick::Blur => WallpaperPick::File(crate::wallpaper::SLOT_BLUR_FILE.into()),
            other => other.clone(),
        };
        self.state.wallpapers_given = true;
        if let Err(e) = write_slot_state(root, &self.disk_state()) {
            eprintln!("slot: slot.state: {e}");
        }
    }

    pub fn wallpaper(&self) -> WallpaperPick {
        self.state.wallpaper.clone()
    }

    /// The wallpaper the shelf draws: the one picked, or in slotPlus Core its own per shelf.
    fn wallpaper_pick(&self) -> WallpaperPick {
        match crate::edition::is_core() {
            true => WallpaperPick::Shelf,
            false => self.state.wallpaper.clone(),
        }
    }

    pub fn resolved_wallpaper(&self) -> WallpaperPick {
        match &self.state.wallpaper {
            WallpaperPick::File(name) if !self.wallpaper_files().iter().any(|n| n == name) => {
                WallpaperPick::None
            }
            other => other.clone(),
        }
    }

    pub fn shown_wallpaper(&mut self) -> Option<String> {
        if crate::edition::is_core() {
            self.collection_wallpaper = None;
            self.shelf_wallpaper = self.shown_rack().and_then(|rack| self.core_wallpaper(rack));
            return self.shelf_wallpaper.clone();
        }
        self.collection_wallpaper = self.collection_wallpaper_here();
        if let Some(name) = &self.collection_wallpaper {
            return Some(name.clone());
        }
        match self.resolved_wallpaper() {
            WallpaperPick::File(name) => Some(name),
            WallpaperPick::Random => self.random_wallpaper(),
            WallpaperPick::Shelf => {
                self.shelf_wallpaper = self.wallpaper_for_shelf();
                self.shelf_wallpaper.clone()
            }
            _ => None,
        }
    }

    fn shown_rack(&self) -> Option<Rack> {
        match self.picked() {
            Some(crate::editing::Choice::Collection(i)) => Some(Rack::Collection(i)),
            Some(crate::editing::Choice::New) => None,
            None => Some(self.shelves[self.shelf_at].0),
        }
    }

    fn wallpaper_for_shelf(&self) -> Option<String> {
        wallpaper_of_rack(self.shown_rack()?, &self.wallpaper_files())
    }

    fn collection_wallpaper_here(&self) -> Option<String> {
        let Some(Rack::Collection(i)) = self.shown_rack() else {
            return None;
        };
        let name = &self.collections[i].name;
        self.collection_pngs
            .iter()
            .find(|file| {
                file.rsplit_once('.')
                    .is_some_and(|(stem, _)| stem.eq_ignore_ascii_case(name))
            })
            .map(|file| format!("Collections/{file}"))
    }

    /// slotPlus Core: its own wallpaper for a shelf, from `System/wallpapers/`, named as the
    /// wallpaper loader names files (from `Wallpapers/`). A shelf without one shows Core's
    /// default.
    fn core_wallpaper(&self, rack: Rack) -> Option<String> {
        let dir = self.root.as_ref()?.join("System").join(CORE_WALLPAPERS);
        std::iter::once(rack)
            .chain(rack.platform().map(|p| Rack::Of(p.hardware())))
            .map(|rack| rack.key())
            .chain(std::iter::once(SHELF_FALLBACK_WALLPAPER.to_owned()))
            .map(|key| format!("{key}.png"))
            .find(|file| dir.join(file).is_file())
            .map(|file| format!("../System/{CORE_WALLPAPERS}/{file}"))
    }

    pub fn wallpapers_preload(&self) -> bool {
        crate::edition::is_core()
            || self.state.wallpaper == WallpaperPick::Shelf
            || !self.collection_pngs.is_empty()
    }

    pub fn shelf_wallpapers(&self) -> Vec<String> {
        if crate::edition::is_core() {
            let mut names: Vec<String> = self
                .shelves
                .iter()
                .filter_map(|(rack, _)| self.core_wallpaper(*rack))
                .collect();
            names.sort();
            names.dedup();
            return names;
        }
        let files = self.wallpaper_files();
        let mut names: Vec<String> = match self.state.wallpaper {
            WallpaperPick::Shelf => self
                .shelves
                .iter()
                .filter(|(rack, _)| *rack != Rack::AllGames || self.kid_one_shelf())
                .filter_map(|(rack, _)| wallpaper_of_rack(*rack, &files))
                .collect(),
            WallpaperPick::File(_) => match self.resolved_wallpaper() {
                WallpaperPick::File(name) => vec![name],
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        names.extend(self.collection_pngs.iter().filter_map(|file| {
            let (stem, _) = file.rsplit_once('.')?;
            self.collections
                .iter()
                .any(|c| c.name.eq_ignore_ascii_case(stem))
                .then(|| format!("Collections/{file}"))
        }));
        names.sort();
        names.dedup();
        names
    }

    fn random_wallpaper(&mut self) -> Option<String> {
        if self.random_wallpaper.is_none() {
            let seed = self.wall_secs().unsigned_abs();
            let pick = self
                .root()
                .and_then(|root| crate::wallpaper::pick(root, seed))
                .and_then(|path| Some(path.file_name()?.to_str()?.to_owned()));
            self.random_wallpaper = Some(pick);
        }
        self.random_wallpaper.clone().flatten()
    }

    fn cycle_wallpaper(&mut self, right: bool) {
        let mut choices = vec![
            WallpaperPick::None,
            WallpaperPick::Random,
            WallpaperPick::Shelf,
        ];
        choices.extend(self.wallpaper_files().into_iter().map(WallpaperPick::File));
        let key = self.resolved_wallpaper().key();
        let at = choices.iter().position(|c| c.key() == key).unwrap_or(0);
        let n = choices.len();
        let next = if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        };
        self.state.wallpaper = choices[next].clone();
    }

    fn grounds(&self) -> [Option<(TexId, u32)>; 3] {
        let ground = self.ground.map(|t| (t, self.ground_w));
        let blur = self.blur.map(|t| (t, self.ground_w)).or(ground);
        let own = self.wallpaper.map(|t| (t, self.wallpaper_size().0));
        [ground, blur, own]
    }

    fn menu_ground(&self) -> Option<slot_ui::MenuGround> {
        let tint = match self.own_wallpaper_shown() {
            true => tint_alpha(self.state.wallpaper_tint),
            false => 0.0,
        };
        self.menu_backdrop()
            .map(|(tex, w)| slot_ui::MenuGround { tex, w, tint })
    }

    fn menu_backdrop(&self) -> Option<(TexId, u32)> {
        let [_, blur, own] = self.grounds();
        if self.collection_wallpaper.is_some() {
            return own;
        }
        match &self.wallpaper_pick() {
            WallpaperPick::None => None,
            WallpaperPick::Default | WallpaperPick::Blur => blur,
            WallpaperPick::Random if !self.random_drawn() => None,
            WallpaperPick::Shelf if self.shelf_wallpaper.is_none() => None,
            WallpaperPick::File(_) | WallpaperPick::Random | WallpaperPick::Shelf => own,
        }
    }

    /// slotPlus 3.4: a cart swap is under way, from the old cart coming out to the new one
    /// playing. It stays in the switcher's dark, with none of the shelf's own dressing.
    fn swapping(&self) -> bool {
        self.swap.is_some() || self.swap_home
    }

    fn draw_background(&self, out: &mut Vec<Draw>) {
        if self.swapping() {
            return out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: self.canvas().w,
                h: self.canvas().h,
                colour: [0.0, 0.0, 0.0, 1.0],
            });
        }
        let [ground, blur, own] = self.grounds();
        let face = match &self.wallpaper_pick() {
            _ if self.collection_wallpaper.is_some() => own,
            WallpaperPick::None => None,
            WallpaperPick::Default => ground,
            WallpaperPick::Random if !self.random_drawn() => None,
            WallpaperPick::Shelf if self.shelf_wallpaper.is_none() => None,
            WallpaperPick::Blur => blur,
            WallpaperPick::File(_) | WallpaperPick::Random | WallpaperPick::Shelf => own,
        };
        draw_ground(self.canvas(), face, out);
        let alpha = tint_alpha(self.state.wallpaper_tint);
        if alpha > 0.0 && self.own_wallpaper_shown() {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: self.canvas().w,
                h: self.canvas().h,
                colour: [0.0, 0.0, 0.0, alpha],
            });
        }
    }

    fn own_wallpaper_shown(&self) -> bool {
        if self.collection_wallpaper.is_some() {
            return self.wallpaper.is_some();
        }
        match self.wallpaper_pick() {
            WallpaperPick::File(_) => self.wallpaper.is_some(),
            WallpaperPick::Random => self.random_drawn() && self.wallpaper.is_some(),
            WallpaperPick::Shelf => self.shelf_wallpaper.is_some() && self.wallpaper.is_some(),
            _ => false,
        }
    }

    pub fn hidden_rows(&self) -> Vec<QuickRow> {
        let hidden = self.hidden_rows_any_panel();
        #[cfg(feature = "nds")]
        let hidden = {
            let mut hidden = hidden;
            if !self.two_panels {
                hidden.push(QuickRow::FetchBoxArt);
            }
            hidden
        };
        hidden
    }

    fn hidden_rows_any_panel(&self) -> Vec<QuickRow> {
        let own = matches!(
            self.state.wallpaper,
            WallpaperPick::File(_) | WallpaperPick::Random | WallpaperPick::Shelf
        );
        let mut hidden = Vec::new();
        self.play_list_hidden(&mut hidden);
        if self.pads == 0 {
            hidden.push(QuickRow::PadSwap);
        }
        if self.state.kid_mode != KidMode::OneShelf {
            hidden.push(QuickRow::KidShelf);
        }
        if self.state.kid_mode == KidMode::Off {
            hidden.push(QuickRow::KidAllowance);
            hidden.push(QuickRow::KidVolumeCap);
            hidden.push(QuickRow::KidBedtime);
        }
        if self.state.kid_mode == KidMode::Off || self.state.kid_bedtime.is_none() {
            hidden.push(QuickRow::KidWake);
        }
        if cfg!(feature = "nds") || self.kid_locked() {
            hidden.push(QuickRow::Nickname);
        }
        // slotPlus 3.4: a Language row only once the card has another language.
        if self.languages.is_empty() {
            hidden.push(QuickRow::Language);
        }
        // slotPlus 3.4: Match Refresh Rate only where BaseOS can set the panel's rate.
        if !self.panel_rate {
            hidden.push(QuickRow::MatchRefresh);
        }
        if !own {
            hidden.push(QuickRow::WallpaperTint);
        }
        if !self.framed_panel() {
            hidden.push(QuickRow::GbaBezel);
        }
        for (row, platform) in [
            (QuickRow::GbaOverlay, Platform::Gba),
            (QuickRow::GbOverlay, Platform::Gb),
            (QuickRow::GbcOverlay, Platform::Gbc),
        ] {
            if self.overlay_entries(platform).is_empty() {
                hidden.push(row);
            }
        }
        for (row, platform) in [
            (QuickRow::GbaScale, Platform::Gba),
            (QuickRow::GbScale, Platform::Gb),
            (QuickRow::GbcScale, Platform::Gbc),
            (QuickRow::WsScale, Platform::Ws),
            (QuickRow::LynxScale, Platform::Lynx),
            (QuickRow::NgpScale, Platform::Ngp),
            (QuickRow::NesScale, Platform::Nes),
            (QuickRow::SnesScale, Platform::Snes),
            (QuickRow::N64Scale, Platform::N64),
            (QuickRow::SmsScale, Platform::Sms),
            (QuickRow::MdScale, Platform::Md),
            (QuickRow::Sega32xScale, Platform::Sega32x),
            (QuickRow::Tg16Scale, Platform::Tg16),
        ] {
            if self.scale_choices(platform).len() < 2 {
                hidden.push(row);
            }
        }
        if !video_mode::gkd_whole(Platform::Nes) {
            hidden.push(QuickRow::NesAspect);
        }
        if !video_mode::gkd_whole(Platform::Snes) {
            hidden.push(QuickRow::SnesAspect);
        }
        for (row, platform) in [
            (QuickRow::GbStretch, Platform::Gb),
            (QuickRow::GbcStretch, Platform::Gbc),
        ] {
            if self.stretch_choices(platform).len() < 2 {
                hidden.push(row);
            }
        }
        if !self.left_stick {
            hidden.push(QuickRow::LeftStick);
        }
        if !self.server_allowed() {
            hidden.push(QuickRow::Server);
        }
        // A handheld with no Wi-Fi: Library keeps how games are arranged, and Online keeps
        // RetroAchievements and updates (from a file on the card).
        if self.wifi_probe.is_some() {
            hidden.extend([
                QuickRow::Wifi,
                QuickRow::Server,
                QuickRow::Romm,
                QuickRow::FetchArt,
                QuickRow::RetroShelf,
            ]);
            #[cfg(feature = "nds")]
            hidden.push(QuickRow::FetchBoxArt);
        }
        // slotPlus 3.1: a system's Screen page shows only when the card has games for it.
        for (row, system) in [
            (QuickRow::ScreenGba, Platform::Gba),
            (QuickRow::ScreenGbc, Platform::Gbc),
            (QuickRow::ScreenGb, Platform::Gb),
            (QuickRow::ScreenWs, Platform::Ws),
            (QuickRow::ScreenLynx, Platform::Lynx),
            (QuickRow::ScreenPm, Platform::Pm),
            (QuickRow::ScreenGg, Platform::Gg),
            (QuickRow::ScreenNgp, Platform::Ngp),
            (QuickRow::ScreenTg16, Platform::Tg16),
            (QuickRow::ScreenNds, Platform::Nds),
            (QuickRow::ScreenPico8, Platform::Pico8),
            (QuickRow::ScreenNes, Platform::Nes),
            (QuickRow::ScreenSnes, Platform::Snes),
            (QuickRow::ScreenN64, Platform::N64),
            (QuickRow::ScreenSms, Platform::Sms),
            (QuickRow::ScreenMd, Platform::Md),
            (QuickRow::ScreenSega32x, Platform::Sega32x),
        ] {
            if !self.has_games_for(system) {
                hidden.push(row);
            }
        }
        // slotPlus 3.1: likewise the shortcuts that only one system's games answer: the Game
        // Boy's palettes, the GBA's solar sensor, and colour correction, which only the
        // Game Boy family has.
        if !self.has_games_for(Platform::Gb) {
            hidden.extend([QuickRow::ScPaletteBack, QuickRow::ScPaletteNext]);
        }
        if !self.has_games_for(Platform::Gba) {
            hidden.extend([QuickRow::ScSunlightDown, QuickRow::ScSunlightUp]);
        }
        if ![Platform::Gba, Platform::Gbc, Platform::Gb]
            .into_iter()
            .any(|p| self.has_games_for(p))
        {
            hidden.push(QuickRow::ScColour);
        }
        if self.state.wifi_off {
            hidden.push(QuickRow::Networks);
        }
        if !cfg!(feature = "romm") {
            hidden.push(QuickRow::Romm);
        }
        match self.romm.paired() {
            true => hidden.extend(QuickRow::ROMM_SETUP),
            false => hidden.extend(QuickRow::ROMM_PAIRED),
        }
        if self.romm.protocol == crate::romm::Protocol::Http {
            hidden.push(QuickRow::RommSelfSigned);
        }
        self.shelf_hidden(&mut hidden);
        // slotPlus 3.4: badges aren't fetched by Download Achievement Sets any more.
        hidden.push(QuickRow::RaSetsBadges);
        match crate::edition::is_core() {
            true => {
                hidden.extend(CORE_HIDDEN);
                // The colour correction a Game Boy game's menu would show is out of Core.
                if self.playing_platform().hardware() == Platform::Gb {
                    hidden.push(QuickRow::ColourCorrection);
                }
            }
            false => hidden.push(QuickRow::ShelfLifeSwitch),
        }
        // slotPlus 3.3: Default Cores, from the shelf only (a game keeps its core till it's out),
        // a row for each system with games and more than one core to pick from.
        if matches!(self.phase, Phase::Playing { .. }) {
            hidden.push(QuickRow::DefaultCores);
        }
        for row in QuickRow::DEFAULT_CORES {
            let shown = row.default_core_system().is_some_and(|system| {
                self.carts().any(|c| c.platform == system)
                    && self.system_core_choices(system).len() > 1
            });
            if !shown {
                hidden.push(row);
            }
        }
        // A page with nothing left on it isn't offered either.
        for _ in 0..3 {
            for row in QuickRow::ALL {
                let empty = row
                    .child()
                    .is_some_and(|first| first.page().iter().all(|r| hidden.contains(r)));
                if empty && !hidden.contains(&row) {
                    hidden.push(row);
                }
            }
        }
        hidden
    }

    /// Whether the card has games whose picture a system's Screen page sets: its own, and
    /// GBA Video's for the GBA. PokeDaisy draws its own picture, so its games don't count.
    fn has_games_for(&self, system: Platform) -> bool {
        self.carts()
            .any(|c| !c.platform.is_pokedaisy() && c.platform.hardware() == system)
    }

    /// slotPlus Core: a system's Shader row's setting, the choices its system has here, and
    /// the system.
    fn core_shader_slot(&mut self, row: QuickRow) -> Option<(&mut Shader, Vec<Shader>, Platform)> {
        let gba = self.gba_shaders().to_vec();
        let s = &mut self.state;
        Some(match row {
            QuickRow::GbaShader => (&mut s.shader_gba, gba, Platform::Gba),
            QuickRow::GbShader => (&mut s.shader_gb, Shader::GB.to_vec(), Platform::Gb),
            QuickRow::GbcShader => (&mut s.shader_gbc, Shader::GB.to_vec(), Platform::Gbc),
            QuickRow::WsShader => (&mut s.shader_ws, Shader::WS.to_vec(), Platform::Ws),
            QuickRow::LynxShader => (&mut s.shader_lynx, Shader::LYNX.to_vec(), Platform::Lynx),
            QuickRow::GgShader => (&mut s.shader_gg, Shader::GG.to_vec(), Platform::Gg),
            QuickRow::NgpShader => (&mut s.shader_ngp, Shader::NGP.to_vec(), Platform::Ngp),
            QuickRow::Tg16Shader => (&mut s.shader_tg16, Shader::TG16.to_vec(), Platform::Tg16),
            QuickRow::NdsShader => (&mut s.shader_nds, Shader::NDS.to_vec(), Platform::Nds),
            QuickRow::PmShader => (&mut s.shader_pm, Shader::PM.to_vec(), Platform::Pm),
            _ => return None,
        })
    }

    /// slotPlus Core: what a row it shows differently says.
    fn core_value(&self, row: QuickRow) -> Option<QuickValue> {
        let s = &self.state;
        match row {
            QuickRow::FastForward => Some(QuickValue::flag(s.ff_speed > 0)),
            QuickRow::ShelfLifeSwitch => Some(QuickValue::flag(s.shrink_wrap || s.dust || s.wear)),
            _ => {
                let shader = match row {
                    QuickRow::GbaShader => s.shader_gba,
                    QuickRow::GbShader => s.shader_gb,
                    QuickRow::GbcShader => s.shader_gbc,
                    QuickRow::WsShader => s.shader_ws,
                    QuickRow::LynxShader => s.shader_lynx,
                    QuickRow::GgShader => s.shader_gg,
                    QuickRow::NgpShader => s.shader_ngp,
                    QuickRow::Tg16Shader => s.shader_tg16,
                    QuickRow::NdsShader => s.shader_nds,
                    QuickRow::PmShader => s.shader_pm,
                    _ => return None,
                };
                let system = match row {
                    QuickRow::GbShader => Platform::Gb,
                    QuickRow::GbcShader => Platform::Gbc,
                    QuickRow::PmShader => Platform::Pm,
                    _ => Platform::Gba,
                };
                Some(match shader == retro_shader(system) {
                    true => QuickValue::Retro,
                    false => QuickValue::Clean,
                })
            }
        }
    }

    /// slotPlus Core: the rows it makes simpler. Fast Forward is on (at 4×) or off, Kid Mode
    /// is off or one shelf, Shelf Life is one switch, and each system's Shader is Clean or
    /// Retro. Whether it handled the row.
    fn change_core_setting(&mut self, row: QuickRow) -> bool {
        let s = &mut self.state;
        match row {
            QuickRow::FastForward => {
                s.ff_speed = if s.ff_speed > 0 { 0 } else { CORE_FF_SPEED };
                s.ff_sound = false;
                true
            }
            QuickRow::KidMode => {
                s.kid_mode = match s.kid_mode {
                    KidMode::Off => KidMode::OneShelf,
                    _ => KidMode::Off,
                };
                true
            }
            QuickRow::ShelfLifeSwitch => {
                let on = !(s.shrink_wrap || s.dust || s.wear);
                (s.shrink_wrap, s.dust, s.wear) = (on, on, on);
                self.reface_all();
                true
            }
            _ => {
                let Some((shader, choices, system)) = self.core_shader_slot(row) else {
                    return false;
                };
                let retro = retro_shader(system);
                *shader = match *shader == retro {
                    true => clean_shader(&choices),
                    false => retro,
                };
                true
            }
        }
    }

    /// slotPlus Core: what it sets for you, every time it starts. A row it leaves out keeps
    /// the value it is set to here, and so does a shortcut it leaves out (none).
    fn pin_core(&mut self) {
        let s = &mut self.state;
        s.appearance = Default::default();
        s.wallpaper_tint = WallpaperTint::Off;
        s.shelf_mode = ShelfMode::All;
        s.show_recents = false;
        s.show_titles = true;
        s.bespoke_slot = true;
        s.clean_resets = CleanResets::Both;
        let life = s.shrink_wrap || s.dust || s.wear;
        (s.shrink_wrap, s.dust, s.wear) = (life, life, life);
        s.rumble = true;
        s.match_refresh = true;
        s.left_stick_dpad = true;
        (s.resume_insert, s.resume_power_on) = (true, true);
        s.ff_sound = false;
        if s.ff_speed > 0 {
            s.ff_speed = CORE_FF_SPEED;
        }
        (s.blue_light, s.saturation, s.contrast) = (0, 0, 0);
        (s.overlay_gba, s.overlay_gb, s.overlay_gbc) = (None, None, None);
        (s.blending_gba, s.blending_gb, s.blending_gbc) =
            (Blending::Off, Blending::Off, Blending::Off);
        for bezel in [
            &mut s.bezel_gba,
            &mut s.bezel_gb,
            &mut s.bezel_gbc,
            &mut s.bezel_ws,
            &mut s.bezel_lynx,
            &mut s.bezel_gg,
            &mut s.bezel_ngp,
            &mut s.bezel_tg16,
            &mut s.bezel_nds,
            &mut s.bezel_pm,
        ] {
            *bezel = BezelPick::None;
        }
        (s.scale_gba, s.scale_gb, s.scale_gbc) = (Scale::Fit, Scale::Fit, Scale::Fit);
        (s.stretch_gb, s.stretch_gbc) = (Stretch::FullScreen, Stretch::FullScreen);
        s.pm_full_screen = true;
        s.shader_pico8 = Shader::Shimmerless;
        s.shader_nes = Shader::Shimmerless;
        s.shader_snes = Shader::Shimmerless;
        s.shader_n64 = Shader::Shimmerless;
        s.shader_sms = Shader::Shimmerless;
        s.shader_md = Shader::Shimmerless;
        s.shader_32x = Shader::Shimmerless;
        s.colour_correction_gb = false;
        s.lid_off_min = Some(1);
        s.battery_display = BatteryDisplay::Icon;
        if s.kid_mode == KidMode::Shelves {
            s.kid_mode = KidMode::OneShelf;
        }
        for (shader, system) in [
            (&mut s.shader_gba, Platform::Gba),
            (&mut s.shader_gb, Platform::Gb),
            (&mut s.shader_gbc, Platform::Gbc),
            (&mut s.shader_ws, Platform::Ws),
            (&mut s.shader_lynx, Platform::Lynx),
            (&mut s.shader_gg, Platform::Gg),
            (&mut s.shader_ngp, Platform::Ngp),
            (&mut s.shader_tg16, Platform::Tg16),
            (&mut s.shader_nds, Platform::Nds),
            (&mut s.shader_pm, Platform::Pm),
        ] {
            if !matches!(*shader, Shader::Shimmerless | Shader::Off)
                && *shader != retro_shader(system)
            {
                *shader = retro_shader(system);
            }
        }
        // The shortcuts are Slot's own, less those Core leaves out.
        let mut keys = ShortcutKeys::default();
        for gone in [
            slot_store::Shortcut::Reset,
            slot_store::Shortcut::FastForwardToggle,
            slot_store::Shortcut::Guide,
            slot_store::Shortcut::BlueLightDown,
            slot_store::Shortcut::BlueLightUp,
            slot_store::Shortcut::ColorCorrection,
            slot_store::Shortcut::ShaderBack,
            slot_store::Shortcut::ShaderNext,
            slot_store::Shortcut::SunlightDown,
            slot_store::Shortcut::SunlightUp,
        ] {
            keys.set(gone, None);
        }
        self.shortcuts = keys;
        self.carousel = CarouselKeys::default();
    }

    /// slotPlus Core: a card that last ran Ultra (or nothing) starts on Core's own settings.
    /// The clock, Wi-Fi, brightness, volume, Nickname, favorites and the game in the slot
    /// carry over; every row Core shows starts where Core starts it.
    fn start_core_fresh(&mut self) {
        let d = SlotState::default();
        let s = &mut self.state;
        (s.shrink_wrap, s.dust, s.wear) = (true, true, true);
        s.ff_speed = CORE_FF_SPEED;
        s.rewind = d.rewind;
        for (shader, system) in [
            (&mut s.shader_gba, Platform::Gba),
            (&mut s.shader_gb, Platform::Gb),
            (&mut s.shader_gbc, Platform::Gbc),
            (&mut s.shader_ws, Platform::Ws),
            (&mut s.shader_lynx, Platform::Lynx),
            (&mut s.shader_gg, Platform::Gg),
            (&mut s.shader_ngp, Platform::Ngp),
            (&mut s.shader_tg16, Platform::Tg16),
            (&mut s.shader_nds, Platform::Nds),
            (&mut s.shader_pm, Platform::Pm),
        ] {
            *shader = retro_shader(system);
        }
        (s.colour_correction_gba, s.colour_correction_gbc) = (true, true);
        (s.gb_palettes, s.gb_palette) = (d.gb_palettes, d.gb_palette);
        s.kid_mode = KidMode::Off;
        s.kid_shelf = d.kid_shelf;
        s.kid_allowance = d.kid_allowance;
        (s.kid_volume_cap, s.kid_bedtime, s.kid_wake) =
            (d.kid_volume_cap, d.kid_bedtime, d.kid_wake);
        s.mono = d.mono;
        self.controls = Controls::default();
    }

    /// slotPlus: clear `row`'s new-in-this-version dot, for good: it has been pressed, or
    /// pointed at for `NEW_HOVER_MS`.
    fn see_new(&mut self, row: QuickRow, hidden: &[QuickRow]) {
        if !row.marked_new(hidden, &self.seen_new) {
            return;
        }
        self.seen_new.push(row);
        if let Some(root) = &self.root {
            let mut text = format!("{}\n", QuickRow::NEW_FOR);
            for r in &self.seen_new {
                text.push_str(&format!("{r:?}\n"));
            }
            let _ =
                slot_store::atomic_write(&root.join("Config").join(SEEN_NEW_FILE), text.as_bytes());
        }
    }

    /// slotPlus: a dotted row the pointer has rested on for `NEW_HOVER_MS` loses its dot.
    fn new_hover_tick(&mut self) {
        let (row, hidden) = match (&self.phase, self.in_game_menu_shown()) {
            (Phase::QuickMenu { row }, _) => (*row, self.hidden_rows()),
            (Phase::Playing { .. }, Some(row)) => (row, self.in_game_hidden()),
            _ => {
                self.new_hover = None;
                return;
            }
        };
        if !row.marked_new(&hidden, &self.seen_new) {
            self.new_hover = None;
            return;
        }
        let now = self.now();
        match self.new_hover {
            Some((r, since)) if r == row => {
                if now.saturating_sub(since) >= NEW_HOVER_MS {
                    self.new_hover = None;
                    self.see_new(row, &hidden);
                }
            }
            _ => self.new_hover = Some((row, now)),
        }
    }

    /// slotPlus: which edition last ran on the card, and Core's settings when it is Core.
    fn settle_edition(&mut self, root: &Path) {
        let mark = root.join("Config").join(crate::edition::MARK_FILE);
        let was = std::fs::read_to_string(&mark).unwrap_or_default();
        let now = match crate::edition::is_core() {
            true => "core",
            false => "ultra",
        };
        if !crate::edition::is_core() {
            if was.trim() != now {
                let _ = slot_store::atomic_write(&mark, now.as_bytes());
            }
            return;
        }
        let before = (
            self.state.clone(),
            self.controls,
            self.shortcuts.clone(),
            self.carousel.clone(),
        );
        if was.trim() != now {
            self.start_core_fresh();
        }
        self.pin_core();
        if self.state != before.0 {
            let _ = write_slot_state(root, &self.disk_state());
        }
        if self.controls != before.1 {
            let _ = write_controls(root, &self.controls);
        }
        if self.shortcuts != before.2 {
            let _ = write_shortcuts(root, &self.shortcuts);
        }
        if self.carousel != before.3 {
            let _ = write_carousel(root, &self.carousel);
        }
        if was.trim() != now {
            let _ = slot_store::atomic_write(&mark, now.as_bytes());
        }
    }

    pub fn lid_off_min(&self) -> u8 {
        match (self.state.lid_off_min, &self.power) {
            (Some(min), _) => min,
            (None, Some(power)) => (power.timeout().as_secs() / 60) as u8,
            (None, None) => 3,
        }
    }

    fn random_drawn(&self) -> bool {
        matches!(self.random_wallpaper, Some(Some(_)))
    }

    /// slotPlus: the credits shown under the About sticker.
    pub fn set_sticker_credits(&mut self, face: TexId, w: u32, h: u32) {
        self.sticker_credits = Some((face, w, h));
    }

    pub fn set_sticker_face(&mut self, face: TexId, w: u32, h: u32) {
        self.sticker_face = Some((face, w, h));
    }

    pub fn set_clock_faces(&mut self, faces: ClockFaces) {
        self.clock_faces = Some(faces);
    }

    pub fn set_clock_legend_faces(&mut self, legends: [[(TexId, u32); 6]; 2]) {
        self.clock_legends = Some(legends);
    }

    pub fn set_clock_title_face(&mut self, title: (TexId, u32, u32)) {
        self.clock_title = Some(title);
    }

    pub fn set_heart_face(&mut self, face: TexId, w: u32, h: u32) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_heart(face, w, h);
        }
    }

    /// slotPlus: the PokeDaisy sticker, for the PokeDaisy shelf's carts wherever they mix with
    /// other shelves' carts: Recents, Favorites, collections and All Games.
    pub fn set_daisy_face(&mut self, face: TexId, w: u32, h: u32) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_daisy(face, w, h);
        }
    }

    fn mark_hearts(&mut self) {
        let state = &self.state;
        for (rack, shelf) in &mut self.shelves {
            shelf.mark_hearted(|c| state.is_favorite(c.platform, &c.stem));
            shelf.mark_daisies(!matches!(rack, Rack::Of(_)));
        }
    }

    pub fn set_cart_shadow(&mut self, face: TexId) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_shadow(face);
        }
    }

    /// A slotPlus mould's shadow and the board its clear carts are drawn over.
    pub fn set_mould_textures(&mut self, mould: slot_ui::Mould, shadow: TexId, backing: TexId) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_mould_shadow(mould, shadow);
            shelf.set_mould_backing(mould, backing);
        }
    }

    pub fn set_gb_cart_shadows(&mut self, notched: TexId, rounded: TexId) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_gb_shadow(GbShell::Notched, notched);
            shelf.set_gb_shadow(GbShell::Rounded, rounded);
        }
    }

    pub fn set_cart_backing(&mut self, face: TexId) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_backing(face);
        }
    }

    pub fn set_gb_cart_backings(&mut self, notched: TexId, rounded: TexId) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_gb_backing(GbShell::Notched, notched);
            shelf.set_gb_backing(GbShell::Rounded, rounded);
        }
    }

    pub fn set_ground(&mut self, face: TexId) {
        self.ground = Some(face);
    }

    pub fn set_ground_width(&mut self, w: u32) {
        self.ground_w = w;
    }

    pub fn set_blur(&mut self, face: TexId) {
        self.blur = Some(face);
    }

    pub fn set_wallpaper(&mut self, face: TexId) {
        self.wallpaper = Some(face);
    }

    pub fn set_wifi_faces(&mut self, faces: [[slot_ui::NetFace; 4]; 2]) {
        self.wifi_faces = Some(faces);
    }

    pub fn set_achievement_sync(&mut self, icon: Option<slot_ui::SyncIndicator>) {
        self.achievement_sync = icon;
    }

    /// slotPlus: the ROMs with a downloaded RetroAchievements set.
    /// slotPlus: the beaten and mastered games, for the stamps on the shelf.
    pub fn set_achievement_awards(
        &mut self,
        awards: std::sync::Arc<std::collections::HashMap<PathBuf, slot_achievements::Award>>,
    ) {
        // Only the carts whose stamp changed are drawn again.
        let changed: Vec<String> = awards
            .iter()
            .filter(|(rom, a)| self.achievement_awards.get(*rom) != Some(*a))
            .map(|(rom, _)| rom)
            .chain(
                self.achievement_awards
                    .keys()
                    .filter(|rom| !awards.contains_key(*rom)),
            )
            .filter_map(|rom| rom.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .collect();
        self.achievement_awards = awards;
        for stem in changed {
            self.reface(&stem);
        }
    }

    /// slotPlus 3.4: the game in play has badges still to fetch.
    pub fn set_badges_wanted(&mut self, wanted: bool) {
        self.badges_wanted = wanted;
    }

    pub fn set_achievement_sets(
        &mut self,
        sets: std::sync::Arc<std::collections::HashSet<PathBuf>>,
    ) {
        self.achievement_sets = sets;
    }

    pub fn set_trophy_face(&mut self, face: (TexId, u32, u32)) {
        self.trophy_face = Some(face);
    }

    /// slotPlus: the cart under the shelf's pointer has a downloaded set.
    fn selected_has_set(&self) -> bool {
        crate::achievements_on()
            && self
                .shelf()
                .carts
                .get(self.shelf().index)
                .is_some_and(|c| self.achievement_sets.contains(&c.rom))
    }

    /// slotPlus: the gold trophy, at the left over the wallpaper, just above the slot.
    fn draw_trophy(&self, out: &mut Vec<Draw>) {
        let Some((tex, w, h)) = self.trophy_face.filter(|_| self.selected_has_set()) else {
            return;
        };
        let (x, y) = slot_ui::trophy_spot(self.canvas(), w, h);
        out.push(Draw::Tex {
            x,
            y,
            w: w as f32,
            h: h as f32,
            tex,
            alpha: 1.0,
        });
    }

    /// slotPlus: Download Achievement Sets is on screen.
    fn ra_scan_open(&self) -> bool {
        matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::ACHIEVEMENT_SETS)
    }

    pub fn set_ra_scan_report(&mut self, report: slot_achievements::ScanReport) {
        self.ra_scan = report;
    }

    /// slotPlus: this visit to Download Achievement Sets has asked the worker to start, so
    /// its report is this run's and not one left from before.
    pub fn ra_scan_started(&self) -> bool {
        self.ra_scan_started
    }

    /// slotPlus: start (true) or stop (false) Download Achievement Sets, for the session.
    pub fn take_ra_scan_command(&mut self) -> Option<RaScanCommand> {
        self.ra_scan_command.take()
    }

    pub fn set_ra_refresh_legend(&mut self, legend: [(TexId, u32); 2]) {
        self.ra_refresh_legend = Some(legend);
    }

    fn ra_scan_running(&self) -> bool {
        self.ra_scan.state.running()
            || matches!(
                self.ra_scan_command,
                Some(RaScanCommand::Start | RaScanCommand::Refresh)
            )
    }

    /// X asks for every set again; only once a run has been asked for (Wi-Fi is up) and none
    /// is going.
    fn ra_can_refresh(&self) -> bool {
        self.ra_scan_started && !self.ra_scan_running()
    }

    /// slotPlus: starts once Wi-Fi is up, and stops if the page is left any other way. A
    /// run that lost the connection picks up again by itself once Wi-Fi has been back for
    /// `RA_SCAN_RESUME_MS`: sets already saved count as already, so it carries on where it
    /// stopped.
    fn step_ra_scan(&mut self) {
        let open = self.ra_scan_open();
        if open && !self.ra_scan_started && self.wifi_up() {
            self.ra_scan_started = true;
            self.ra_scan_command = Some(RaScanCommand::Start);
        }
        if !open && self.ra_scan_running() {
            self.ra_scan_command = Some(RaScanCommand::Stop);
        }
        let lost = open
            && self.ra_scan_started
            && self.ra_scan_command.is_none()
            && self.ra_scan.state == slot_achievements::ScanState::Offline;
        if !lost || !self.wifi_up() {
            self.ra_scan_lost_at = None;
            return;
        }
        let now = self.now();
        let since = *self.ra_scan_lost_at.get_or_insert(now);
        if now.saturating_sub(since) < RA_SCAN_RESUME_MS {
            return;
        }
        self.ra_scan_lost_at = None;
        let r = &self.ra_scan;
        self.ra_scan_carry.0 += if r.refresh { 0 } else { r.new };
        self.ra_scan_carry.1 += r.badges;
        let refresh = r.refresh;
        self.ra_scan = slot_achievements::ScanReport {
            refresh,
            ..Default::default()
        };
        self.ra_scan_command = Some(match refresh {
            true => RaScanCommand::Refresh,
            false => RaScanCommand::Start,
        });
    }

    fn open_ra_scan(&mut self) {
        self.ra_scan = slot_achievements::ScanReport::default();
        self.ra_scan_started = false;
        self.ra_scan_command = None;
        self.ra_scan_lost_at = None;
        self.ra_scan_carry = (0, 0);
        self.phase = Phase::QuickMenu {
            row: QuickRow::ACHIEVEMENT_SETS[0],
        };
    }

    fn ra_scan_input(&mut self, action: Action) {
        if action == Action::GbaDown(Btn::X) && self.ra_can_refresh() {
            self.ra_scan = slot_achievements::ScanReport {
                refresh: true,
                ..Default::default()
            };
            self.ra_scan_carry = (0, 0);
            self.ra_scan_command = Some(RaScanCommand::Refresh);
            return;
        }
        if !matches!(action, Action::GbaDown(Btn::B) | Action::QuickMenu) {
            return;
        }
        if self.ra_scan_running() {
            // B stops it; the counts stay up so the player sees what was saved.
            self.ra_scan_command = Some(RaScanCommand::Stop);
            return;
        }
        self.phase = Phase::QuickMenu {
            row: QuickRow::RaDownload,
        };
    }

    /// The Download Achievement Sets values: Status, Systems, Sets, No Achievements, Badges.
    fn ra_scan_values(&self) -> [String; 5] {
        use slot_achievements::ScanState;
        let r = &self.ra_scan;
        let (new_before, badges_before) = self.ra_scan_carry;
        let status = match r.state {
            ScanState::Idle if !self.ra_scan_started => {
                match self.state.wifi_off || !self.wifi_configured() {
                    true => t("Wi-Fi Is Off").into(),
                    false => t("Connecting to Wi-Fi").into(),
                }
            }
            ScanState::Idle | ScanState::SigningIn => t("Signing In").into(),
            ScanState::Running => {
                let name = slot_ui::clean_label(&r.game);
                match name.chars().count() > 26 {
                    true => format!("{}…", name.chars().take(25).collect::<String>().trim_end()),
                    false => name,
                }
            }
            ScanState::Done => t("All Done").into(),
            ScanState::Stopped => t("Stopped").into(),
            ScanState::Offline if self.ra_scan_lost_at.is_some() => t("Trying Again Soon").into(),
            ScanState::Offline => t("Wi-Fi Lost").into(),
            ScanState::SignInFailed => t("Check Username and Password").into(),
            ScanState::NoAccount => t("Sign In First").into(),
            ScanState::CardError => t("Card Can't Be Written").into(),
        };
        let systems = match r.systems {
            0 if r.state == ScanState::Done => t("None on Card").into(),
            0 => "-".into(),
            n => tf(
                "{n} of {all}",
                &[("n", &r.system.max(1).min(n).to_string()), ("all", &n.to_string())],
            ),
        };
        [
            status,
            systems,
            // Sets an earlier run this visit saved count as already in a pick-up's report.
            match r.refresh {
                true => tf(
                    "{new} new, {old} refreshed",
                    &[("new", &r.new.to_string()), ("old", &r.refreshed.to_string())],
                ),
                false => tf(
                    "{new} new, {old} already",
                    &[
                        ("new", &(r.new + new_before).to_string()),
                        ("old", &r.already.saturating_sub(new_before).to_string()),
                    ],
                ),
            },
            r.none.to_string(),
            tf("{n} new", &[("n", &(r.badges + badges_before).to_string())]),
        ]
    }

    fn read_achievement_settings(&self) -> slot_achievements::Settings {
        self.root
            .as_deref()
            .map(slot_achievements::Settings::read)
            .unwrap_or_default()
    }

    /// Write a RetroAchievements change to the card, then have the service start again
    /// with it.
    fn save_achievements(&mut self, change: slot_achievements::Change) {
        let Some(root) = self.root.clone() else {
            return;
        };
        // A card that can't be written raises Slot's own card alarm.
        if slot_achievements::save(&root, change).is_err() {
            eprintln!("slot: could not write the RetroAchievements settings");
            return;
        }
        self.achievement_settings = slot_achievements::Settings::read(&root);
        self.achievements_changed = true;
    }

    fn set_encore(&mut self, on: bool) {
        self.save_achievements(slot_achievements::Change::Encore(on));
    }

    /// The RetroAchievements page's Username, Password and Cheevo Mode values, then Download
    /// Achievement Sets' five.
    pub fn achievements_values(&self) -> [String; 8] {
        let s = &self.achievement_settings;
        let name = match s.username.is_empty() {
            true => t("Not Set").to_string(),
            false => s.username.clone(),
        };
        let password = match (s.has_password, s.has_token) {
            (true, _) => t("Set"),
            (false, true) => t("Token"),
            (false, false) => t("Not Set"),
        };
        let [status, systems, sets, none, badges] = self.ra_scan_values();
        [
            name,
            password.into(),
            t("Casual").into(),
            status,
            systems,
            sets,
            none,
            badges,
        ]
    }

    pub fn set_quick_achievement_faces(&mut self, faces: [Option<[(TexId, u32, u32); 2]>; 8]) {
        self.quick_achievement_faces = faces;
    }

    /// slotPlus: menu rows shown greyed out, reached but not opened.
    pub fn disabled_rows(&self) -> &'static [QuickRow] {
        match crate::achievements_on() {
            true => &[],
            false => &[QuickRow::Achievements],
        }
    }

    /// Settings changed the RetroAchievements file since last asked.
    pub fn take_achievements_changed(&mut self) -> bool {
        std::mem::take(&mut self.achievements_changed)
    }

    fn wifi_face(&self) -> Option<slot_ui::NetFace> {
        let faces = self.wifi_faces?;
        // The band's ink, so the mark shows on a light Bespoke slot too.
        Some(faces[usize::from(self.band_light())][usize::from(self.wifi_bars.min(3))])
    }

    pub fn set_bolt_face(&mut self, bolt: TexId) {
        self.bolt = Some(bolt);
    }

    pub fn set_hud_bolt_face(&mut self, bolt: TexId) {
        self.hud_bolt = Some(bolt);
    }

    /// A system's own cart slot, shown on its shelf when Cart Slot is Bespoke.
    pub fn set_bespoke_slot(
        &mut self,
        platform: Platform,
        back: TexId,
        front: TexId,
        plugged: TexId,
        light: bool,
    ) {
        self.bespoke_slots.retain(|(p, ..)| *p != platform);
        self.bespoke_slots
            .push((platform, [back, front, plugged], light));
    }

    // ---- slotPlus 3.4: the cart switcher ----

    /// Whether a double tap of MENU in a game opens the switcher: on Ultra, unless Shortcuts
    /// says States.
    fn switcher_on_double_tap(&self) -> bool {
        !crate::edition::is_core() && !self.state.double_tap_states
    }

    pub fn switcher_open(&self) -> bool {
        self.switcher.is_some()
    }

    /// The recent games with the cart playing first, as they are once a game is in, and the
    /// last of the six after it that the switcher offers. None when there's no other game.
    fn switcher_row(&self) -> Option<usize> {
        let playing = self.seated_cart()?;
        let recents = self.recent_carts();
        let first = recents.first()?;
        let first_is_playing = first.platform == playing.platform && first.stem == playing.stem;
        (first_is_playing && recents.len() > 1).then(|| (recents.len() - 1).min(SWITCHER_SHOWN))
    }

    /// Whether the switcher can open: in play, with another recent game, and not during a
    /// link, on Core, or in a locked Kid Mode (where MENU takes the cart out).
    fn may_switch(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
            && self.swap.is_none()
            && !self.link_active()
            && !crate::edition::is_core()
            && !self.kid_locked()
            && self.switcher_row().is_some()
    }

    /// Open the switcher over the game, paused: the Recents shelf, the cart playing gone
    /// from its place at the far left (it's in the slot), and the next most recent chosen.
    pub fn open_switcher(&mut self) {
        let Some(last) = self.switcher_row().filter(|_| self.may_switch()) else {
            return self.refuse();
        };
        self.in_game_menu = None;
        // The Recents shelf, filled for the switcher even when it isn't shown on the shelf.
        if !self.state.show_recents {
            let carts = self.recent_carts();
            self.restock(RECENTS_AT, carts);
        }
        let recents = &mut self.shelves[RECENTS_AT].1;
        let before = recents.index;
        recents.set_linear(Some(last));
        recents.select(1);
        self.switcher = Some(CartSwitcher {
            before,
            hover: (1, self.now()),
            peek: None,
        });
    }

    fn close_switcher(&mut self) {
        if let Some(sw) = self.switcher.take() {
            let recents = &mut self.shelves[RECENTS_AT].1;
            recents.set_linear(None);
            recents.select(sw.before.min(recents.carts.len().saturating_sub(1)));
            if !self.state.show_recents {
                self.restock_recents();
            }
        }
    }

    fn switcher_input(&mut self, action: Action) {
        let recents = &mut self.shelves[RECENTS_AT].1;
        match action {
            // The far left is the cart playing's own place: nothing to choose there.
            Action::GbaDown(Btn::Left) | Action::ShelfLeft if recents.index > 1 => recents.left(),
            Action::GbaDown(Btn::Right) | Action::ShelfRight => recents.right(),
            Action::GbaDown(Btn::A) => self.swap_cart(),
            Action::GbaDown(Btn::B) | Action::QuickMenu | Action::Polaroids | Action::GameMenu => {
                self.close_switcher()
            }
            Action::Eject => {
                self.close_switcher();
                self.eject();
            }
            _ => {}
        }
        // A newly chosen cart starts its wait for the picture again.
        let (index, now) = (self.shelves[RECENTS_AT].1.index, self.now());
        if let Some(sw) = self.switcher.as_mut().filter(|sw| sw.hover.0 != index) {
            sw.hover = (index, now);
            sw.peek = None;
        }
    }

    /// Once a cart has been chosen long enough, find the picture of the state it would
    /// pick up from: only when a cart going in resumes, on the core it would open on.
    fn peek_tick(&mut self) {
        let (Some(sw), Some(root)) = (&self.switcher, &self.root) else {
            return;
        };
        let (at, since) = sw.hover;
        if sw.peek.is_some() || self.now().saturating_sub(since) < PEEK_AFTER_MS {
            return;
        }
        let file = self.shelves[RECENTS_AT]
            .1
            .carts
            .get(at)
            .filter(|_| self.state.resume_insert)
            .filter(|c| !slot_store::music::is_music(c))
            .and_then(|c| {
                let core = slot_store::core_for_platform(root, &c.stem, c.platform, self.gb_core());
                persist::current_resume_thumb(root, c.platform, core, &c.stem)
            });
        if let Some(sw) = self.switcher.as_mut() {
            sw.peek = Some((at, file));
        }
    }

    /// The picture to fade in behind the switcher's shelf, for the frontend to load.
    pub fn switcher_peek_path(&self) -> Option<std::path::PathBuf> {
        self.switcher.as_ref()?.peek.as_ref()?.1.clone()
    }

    pub fn set_switcher_peek_face(&mut self, face: Option<(TexId, u32, u32)>) {
        self.switcher_peek = face;
    }

    /// How far the picture has faded in, 0 to 1.
    fn peek_alpha(&self) -> f32 {
        let Some(sw) = &self.switcher else {
            return 0.0;
        };
        let shown = self.now().saturating_sub(sw.hover.1 + PEEK_AFTER_MS);
        (shown as f32 / PEEK_FADE_MS as f32).clamp(0.0, 1.0)
    }

    /// The chosen game: Recents becomes the shelf, back at the far left where the cart
    /// playing goes; that cart saves and ejects into its place, the shelf glides to the
    /// chosen one, and it goes in.
    fn swap_cart(&mut self) {
        if self.switcher.take().is_none() {
            return;
        }
        let (Some(from), Some(to)) = (
            self.seated_cart().map(|c| c.platform),
            self.shelves[RECENTS_AT]
                .1
                .carts
                .get(self.shelves[RECENTS_AT].1.index),
        ) else {
            return self.refuse();
        };
        let (to_platform, to) = (to.platform, self.shelves[RECENTS_AT].1.index);
        if self.shelf_at != RECENTS_AT {
            self.land_on(RECENTS_AT);
        }
        self.shelves[RECENTS_AT].1.select(0);
        self.swap = Some(Swap {
            to,
            from_platform: from.shelf(),
            to_platform: to_platform.shelf(),
            landed: None,
        });
        self.eject();
        if !matches!(self.phase, Phase::Ejecting { .. }) {
            self.swap = None;
            self.shelves[RECENTS_AT].1.set_linear(None);
        }
    }

    /// Once the shelf has glided to the chosen cart, it goes in.
    fn swap_tick(&mut self) {
        let Some(landed) = self.swap.as_ref().and_then(|s| s.landed) else {
            return;
        };
        if !matches!(self.phase, Phase::Shelf) {
            self.swap = None;
            self.shelves[RECENTS_AT].1.set_linear(None);
            return;
        }
        if self.now().saturating_sub(landed) >= SWAP_GLIDE_MS {
            self.swap = None;
            self.shelves[RECENTS_AT].1.set_linear(None);
            // Set before it goes in, so the cart's going in leaves Recents as it is.
            self.swap_home = true;
            self.insert(!self.state.resume_insert);
            self.swap_home = matches!(self.phase, Phase::Inserting { .. });
        }
    }

    /// Once the swapped-in game plays, the shelf behind it is its own system's again, as if
    /// it had gone in from there, and a Recents that isn't shown is emptied again.
    fn swap_home_tick(&mut self) {
        if !self.swap_home {
            return;
        }
        match &self.phase {
            Phase::Inserting { .. } => return,
            Phase::Playing { .. } => {}
            _ => {
                self.swap_home = false;
                return self.restock_recents();
            }
        }
        self.swap_home = false;
        let Some(cart) = self.seated_cart().cloned() else {
            return;
        };
        let home = self
            .rack_at(Rack::Of(cart.platform.shelf()))
            .and_then(|at| {
                let shelf = &self.shelves[at].1;
                let i = shelf
                    .carts
                    .iter()
                    .position(|c| c.platform == cart.platform && c.stem == cart.stem)?;
                Some((at, i))
            });
        if let Some((at, i)) = home {
            self.land_on(at);
            self.shelves[at].1.select(i);
        }
        // Recents, held as it was through the swap, is put in play order (or emptied, when
        // it isn't shown) once the game is on its own shelf.
        self.restock_recents();
    }

    /// A system's own slot when Cart Slot is Bespoke and it has one, Slot's otherwise.
    fn slot_of(&self, platform: Platform) -> Option<(TexId, TexId)> {
        let own = self.bespoke_slots.iter().find(|(p, ..)| *p == platform);
        match own.filter(|_| self.state.bespoke_slot) {
            Some((_, [back, front, _], _)) => Some((*back, *front)),
            None => self.slot_faces,
        }
    }

    /// During a swap, once the old cart is out: the old slot and the new, and how far the
    /// old has slid down and the new up, 0 to 1. None when the two are the same slot.
    fn swap_slide(&self) -> Option<(Option<(TexId, TexId)>, Option<(TexId, TexId)>, f32)> {
        let swap = self.swap.as_ref()?;
        let landed = swap.landed?;
        let (from, to) = (
            self.slot_of(swap.from_platform),
            self.slot_of(swap.to_platform),
        );
        if from == to {
            return None;
        }
        let u = self.now().saturating_sub(landed) as f32 / SWAP_GLIDE_MS as f32;
        Some((from, to, u.clamp(0.0, 1.0)))
    }

    /// The slot under the shelf while a swap's carts change: the old one sliding down off
    /// the screen and the new one sliding up in its place.
    fn draw_swap_slot(&self, out: &mut Vec<Draw>) -> bool {
        let Some((from, to, u)) = self.swap_slide() else {
            return false;
        };
        let canvas = self.canvas();
        let away = canvas.h - slot_ui::band_y(canvas) + 4.0;
        let k = ease(u);
        let start = out.len();
        draw_empty_slot(canvas, from, out);
        shift_down(&mut out[start..], away * k);
        let start = out.len();
        draw_empty_slot(canvas, to, out);
        shift_down(&mut out[start..], away * (1.0 - k));
        true
    }

    /// The chosen game's name, for the frontend to print over the slot, as the shelf's is.
    pub fn switcher_title(&self) -> Option<String> {
        self.switcher.as_ref()?;
        let recents = &self.shelves[RECENTS_AT].1;
        recents.carts.get(recents.index).map(slot_ui::label_text)
    }

    pub fn set_switcher_title_face(&mut self, face: Option<(TexId, u32, u32)>) {
        self.switcher_title = face;
    }

    pub fn set_switcher_legend_faces(&mut self, faces: [[(TexId, u32); 2]; 2]) {
        self.switcher_legends = Some(faces);
    }

    /// The Recents shelf over the dimmed game, as the shelf itself looks: its carts above the
    /// empty slot, the chosen one's name, and B Back and A Swap on the slot.
    fn draw_switcher(&self, out: &mut Vec<Draw>) {
        if self.switcher.is_none() {
            return;
        }
        let canvas = self.canvas();
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: canvas.h,
            colour: [0.0, 0.0, 0.0, 0.72],
        });
        // Where the chosen cart would pick up, once it has been chosen a moment: the cart
        // fades out and the picture fades in in its place, as big as the cart.
        let playing = self.seated_cart().map(|c| c.stem.as_str());
        let recents = &self.shelves[RECENTS_AT].1;
        let fade = match self.switcher_peek {
            Some(_) => self.peek_alpha(),
            None => 0.0,
        };
        recents.draw_row_fading_chosen(canvas, playing, 1.0 - fade, out);
        if let (Some((tex, w, h)), Some([x, y, cw, ch]), true) =
            (self.switcher_peek, recents.chosen_rect(canvas), fade > 0.0)
        {
            let k = (cw / w as f32).min(ch / h as f32);
            let (w, h) = (w as f32 * k, h as f32 * k);
            out.push(Draw::Tex {
                x: (x + (cw - w) / 2.0).round(),
                y: (y + (ch - h) / 2.0).round(),
                w,
                h,
                tex,
                alpha: fade,
            });
        }
        draw_empty_slot(canvas, self.slot_now(), out);
        if let Some((tex, w, _)) = self.switcher_title {
            slot_ui::draw_slot_title(canvas, slot_ui::Printed::new(tex, w), 1.0, out);
        }
        if let Some(faces) = self.switcher_legends {
            let ink = usize::from(self.band_light());
            self.draw_spread_legends(&faces[ink], self.legend_y(), 1.0, out);
        }
    }

    // ---- slotPlus: a game's own screen settings ----

    pub fn set_scope_faces(&mut self, faces: [(TexId, u32, u32); 2]) {
        self.scope_faces = Some(faces);
    }

    /// Whether the game being played has screen settings of its own.
    pub fn game_screen_on(&self) -> bool {
        self.game_screen.is_some()
    }

    /// The state as the card keeps it: the shelf's screen settings, never a game's.
    fn disk_state(&self) -> SlotState {
        match &self.game_screen {
            Some(own) => slot_store::with_state_lines(&self.state, &own.shelf),
            None => self.state.clone(),
        }
    }

    /// A game is starting: if it has screen settings of its own they go into `state`, and
    /// the shelf's are set aside.
    pub fn enter_game_screen(&mut self, platform: Platform, stem: &str) {
        self.leave_game_screen();
        // slotPlus 3.4: Ultra only; Core plays every game as its shelf is set.
        if crate::edition::is_core() {
            return;
        }
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(lines) = slot_store::game_screen::read(&root, platform, stem) else {
            return;
        };
        let keys = slot_store::screen_keys(platform);
        let lines: Vec<_> = lines
            .into_iter()
            .filter(|(k, _)| keys.contains(k))
            .collect();
        self.game_screen = Some(GameScreen {
            platform,
            stem: stem.to_string(),
            shelf: slot_store::state_lines(&self.state, &keys),
        });
        self.state = slot_store::with_state_lines(&self.state, &lines);
    }

    /// The game has stopped: the shelf's screen settings go back.
    fn leave_game_screen(&mut self) {
        if let Some(own) = self.game_screen.take() {
            self.state = slot_store::with_state_lines(&self.state, &own.shelf);
        }
    }

    /// Keep the game's own screen settings on the card, as they stand.
    fn save_game_screen(&self) {
        let (Some(own), Some(root)) = (&self.game_screen, &self.root) else {
            return;
        };
        let lines = slot_store::state_lines(&self.state, &slot_store::screen_keys(own.platform));
        if let Err(e) = slot_store::game_screen::write(root, own.platform, &own.stem, &lines) {
            eprintln!("slot: game screen: not saved: {e}");
        }
    }

    /// The 3-second hold of SELECT on the in-game Screen page: from the whole shelf to this
    /// game only, starting from the shelf's values; or back, dropping the game's own.
    pub fn toggle_game_screen(&mut self) {
        let Some((platform, stem)) = self.seated_cart().map(|c| (c.platform, c.stem.clone()))
        else {
            return;
        };
        match self.game_screen.take() {
            Some(own) => {
                self.state = slot_store::with_state_lines(&self.state, &own.shelf);
                if let Some(root) = &self.root {
                    slot_store::game_screen::forget(root, own.platform, &own.stem);
                }
                // What the core itself draws follows the shelf again at once.
                self.colour_pending = Some(self.colour_correction());
                if matches!(platform.hardware(), Platform::Gb) {
                    self.palette_pending = Some(self.shown_gb_colors());
                }
            }
            None => {
                let keys = slot_store::screen_keys(platform);
                if keys.is_empty() {
                    return;
                }
                self.game_screen = Some(GameScreen {
                    platform,
                    stem,
                    shelf: slot_store::state_lines(&self.state, &keys),
                });
                self.save_game_screen();
            }
        }
        self.persist();
    }

    /// SELECT went down or came up, as the buttons themselves report it.
    pub fn select_raw(&mut self, down: bool) {
        self.select_held = down.then(|| self.now());
    }

    fn on_play_screen_page(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
            && self
                .in_game_menu_shown()
                .is_some_and(|r| r.page() == &QuickRow::PLAY_SCREEN[..])
    }

    /// How much of the 3-second hold is done, 0 to 1, on the in-game Screen page.
    fn scope_hold(&self) -> f32 {
        if crate::edition::is_core() {
            return 0.0;
        }
        match self.select_held {
            Some(at) if self.on_play_screen_page() => {
                (self.now().saturating_sub(at) as f32 / SCOPE_HOLD_MS).min(1.0)
            }
            _ => 0.0,
        }
    }

    fn game_screen_tick(&mut self) {
        // A game's own settings leave `state` with the game.
        let seated = self.seated_cart().map(|c| (c.platform, c.stem.clone()));
        if let Some(own) = &self.game_screen {
            if seated.as_ref() != Some(&(own.platform, own.stem.clone())) {
                self.leave_game_screen();
            }
        }
        if self.scope_hold() >= 1.0 {
            self.select_held = None;
            self.toggle_game_screen();
        }
    }

    /// The note along the top of the in-game Screen page: which games a change reaches, and
    /// how to switch; under it a bar fills as SELECT is held.
    fn draw_scope_note(&self, out: &mut Vec<Draw>) {
        let Some(faces) = self.scope_faces.filter(|_| !crate::edition::is_core()) else {
            return;
        };
        let (tex, w, h) = faces[usize::from(self.game_screen.is_some())];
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


    // ---- slotPlus: turbo, a button at a time ----

    /// The core's buttons whose turbo is on, as `ButtonMask` bits.
    pub fn turbo_bits(&self) -> u16 {
        self.turbo_bits
    }

    fn turbo_waiting(&self) -> bool {
        self.turbo_pick
            .is_some_and(|at| self.now().saturating_sub(at) < TURBO_PICK_MS)
            && self.in_game_menu().is_none()
    }

    /// The button pressed after the Turbo shortcut: the game button it is set to, if that is
    /// A, B, X, Y, L or R, has its turbo turned on or off.
    fn pick_turbo(&mut self, btn: Btn) {
        use slot_retro::ButtonMask;
        self.turbo_pick = None;
        let platform = self.playing_platform();
        let bound = GameButton::of(platform).iter().copied().find(|g| {
            self.controls
                .game(*g)
                .is_some_and(|x| x.modifier.is_none() && crate::input::device_btn(x.button) == btn)
        });
        let picked = match bound {
            Some(GameButton::A) => Some((0, ButtonMask::A)),
            Some(GameButton::B) => Some((1, ButtonMask::B)),
            Some(GameButton::TurboA) => Some((2, ButtonMask::X)),
            Some(GameButton::TurboB) => Some((3, ButtonMask::Y)),
            Some(GameButton::L) => Some((4, ButtonMask::L)),
            Some(GameButton::R) => Some((5, ButtonMask::R)),
            _ => None,
        };
        let Some((at, bit)) = picked else {
            return self.refuse();
        };
        self.turbo_swallow = Some(btn);
        self.turbo_bits ^= bit;
        self.turbo_game = self.seated_cart().map(|c| c.stem.clone());
        let on = self.turbo_bits & bit != 0;
        self.hud
            .toast(Toast::Turbo(at * 2 + u8::from(on)), self.now());
    }

    /// Turbo is the game's while it plays: another game starts with none.
    fn turbo_tick(&mut self) {
        let seated = self.seated_cart().map(|c| c.stem.clone());
        if self.turbo_bits != 0 && seated != self.turbo_game {
            self.turbo_bits = 0;
            self.turbo_game = None;
        }
    }

    /// slotPlus (GKD): the Disk System drive that rises over the NES slot for a disk card.
    pub fn set_bsx_adapter(&mut self, tex: TexId) {
        self.bsx_adapter = Some(tex);
    }

    /// slotPlus (GKD): the 32X a 32X cart docks in.
    pub fn set_x32_adapter(&mut self, tex: TexId) {
        self.x32_adapter = Some(tex);
    }

    /// slotPlus (GKD): whether a cart docks in something to go in: a Satellaview memory
    /// pack in its adapter cart, a 32X cart in the 32X.
    fn docks(cart: &Cart) -> bool {
        Self::dock_kind(cart).is_some()
    }

    fn dock_kind(cart: &Cart) -> Option<slot_ui::Dock> {
        match slot_ui::mould_of(cart) {
            slot_ui::Mould::Pack => Some(slot_ui::Dock::Satellaview),
            slot_ui::Mould::X32 => Some(slot_ui::Dock::Sega32x),
            _ => None,
        }
    }

    /// The adapter a cart docks in, when it docks and the adapter's art is loaded.
    fn adapter_of(&self, cart: &Cart) -> Option<(TexId, slot_ui::Dock)> {
        let kind = Self::dock_kind(cart)?;
        let tex = match kind {
            slot_ui::Dock::Satellaview => self.bsx_adapter,
            slot_ui::Dock::Sega32x => self.x32_adapter,
        };
        tex.map(|tex| (tex, kind))
    }

    /// slotPlus (GKD): how far the seated memory pack has docked in its adapter: 0 on the
    /// shelf, 1 from just before it goes in until just after it comes out.
    pub fn dock(&self) -> f32 {
        if !self.seated_cart().is_some_and(Self::docks) {
            return 0.0;
        }
        match &self.phase {
            Phase::Shelf => 0.0,
            Phase::Inserting { resumed: true, .. } => 1.0,
            Phase::Inserting { t, .. } => ((t + DOCK_S) / DOCK_S).clamp(0.0, 1.0),
            Phase::Ejecting { t, .. } => 1.0 - ((t - EJECT_S) / DOCK_S).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// The adapter and how far the pack has docked in it, for a memory pack.
    fn dock_for(&self, cart: &Cart, dock: f32) -> Option<(f32, TexId, slot_ui::Dock)> {
        self.adapter_of(cart).map(|(tex, kind)| (dock, tex, kind))
    }

    pub fn set_drive_slot(&mut self, back: TexId, front: TexId, plugged: TexId) {
        self.drive_slot = Some([back, front, plugged]);
    }

    /// Whether a cart is a Disk System disk card.
    fn is_disk(cart: &Cart) -> bool {
        slot_ui::mould_of(cart) == slot_ui::Mould::Disk
    }

    /// Whether the drive should be up: the NES's own slot is showing, and the cart in it,
    /// or else the one under the hand on the shelf, is a disk card.
    fn drive_wanted(&self) -> bool {
        if self.drive_slot.is_none() || !self.nes_slot_shown() {
            return false;
        }
        match self.seated_cart() {
            Some(cart) => Self::is_disk(cart),
            None => self.selected_cart().is_some_and(Self::is_disk),
        }
    }

    /// How far up the drive is now, 0 hidden to 1 over the NES's bay.
    pub fn drive_rise(&self) -> f32 {
        let (up, since, from) = self.drive_move;
        let moved = (self.now().saturating_sub(since)) as f32 / DRIVE_SLIDE_MS;
        match up {
            true => (from + moved).min(1.0),
            false => (from - moved).max(0.0),
        }
    }

    /// Start the drive up or down when what it is wanted for changes; it stays where it is
    /// from one disk card to the next.
    fn drive_tick(&mut self) {
        let want = self.drive_wanted();
        if want != self.drive_move.0 {
            self.drive_move = (want, self.now(), self.drive_rise());
        }
    }

    /// The drive on the shelf, empty, as far up as it has come.
    fn draw_drive(&self, out: &mut Vec<Draw>) {
        if let Some([back, front, _]) = self.drive_slot {
            slot_ui::draw_disk_drive(self.canvas(), (back, front), self.drive_rise(), out);
        }
    }

    /// The slot a cart goes into and the one drawn under it: for a disk card the drive, over
    /// the NES's own; for any other cart its slot alone.
    fn slots_for(&self, cart: &Cart) -> (Option<(TexId, TexId)>, Option<(TexId, TexId)>) {
        let own = self.slot_faces_for(&cart.stem);
        match self.drive_slot {
            Some([back, front, _]) if Self::is_disk(cart) && self.nes_slot_shown() => {
                (Some((back, front)), own)
            }
            _ => (own, None),
        }
    }

    /// The charging bolt in each theme's ink, dark first.
    pub fn set_bolt_faces(&mut self, bolts: [TexId; 2]) {
        self.bolts = Some(bolts);
    }

    /// The cart slot for the system in play, or on the shelf being looked at:
    /// its own when Cart Slot is Bespoke and it has one, Slot's otherwise.
    /// The menus' legends sit on the band, so on a pale Bespoke slot they take its dark
    /// ink, as the battery and clock do. In a game they keep the theme's, but for the in-game
    /// menu, which sits on the plugged strip (slotPlus: white was lost on the pale NES and
    /// SNES strips).
    pub fn legends_light(&self) -> bool {
        match self.phase {
            Phase::Playing { .. } if self.in_game_menu().is_some() => self.band_light(),
            Phase::Playing { .. } | Phase::Polaroids { .. } => self.light(),
            _ => self.band_light(),
        }
    }

    fn bespoke_now(&self) -> Option<([TexId; 3], bool)> {
        if !self.state.bespoke_slot {
            return None;
        }
        // A seated cart's own system; on the shelf, the shelf's. Recents and
        // Favorites mix systems, so they keep Slot's slot.
        let platform = match (self.seated_cart(), &self.swap) {
            (Some(cart), _) => cart.platform.shelf(),
            // slotPlus 3.4: between a swap's carts, the slot is already the new one's.
            (None, Some(swap)) if swap.landed.is_some() => swap.to_platform,
            (None, _) => self.shelves[self.shelf_at].0.platform()?.shelf(),
        };
        self.bespoke_slots
            .iter()
            .find(|(p, ..)| *p == platform)
            .map(|(_, faces, light)| (*faces, *light))
    }

    /// Whether the band the battery and clock sit on is pale: the slot of the
    /// system's own when there is one, the theme's otherwise.
    pub fn band_light(&self) -> bool {
        self.bespoke_now()
            .map_or_else(|| self.light(), |(_, light)| light)
    }

    fn bolt_now(&self) -> Option<TexId> {
        match (self.bolts, self.bespoke_now()) {
            (Some(bolts), Some((_, light))) => Some(bolts[usize::from(light)]),
            _ => self.bolt,
        }
    }

    fn slot_now(&self) -> Option<(TexId, TexId)> {
        match self.bespoke_now() {
            Some(([back, front, _], _)) => Some((back, front)),
            None => self.slot_faces,
        }
    }

    fn plugged_now(&self) -> Option<TexId> {
        // slotPlus (GKD): with a disk card in, the drive's own strip.
        if let (Some([_, _, plugged]), true) = (self.drive_slot, self.drive_wanted()) {
            return Some(plugged);
        }
        self.bespoke_now()
            .map(|([_, _, plugged], _)| plugged)
            .or(self.plugged_face)
    }

    pub fn set_slot_faces(&mut self, back: TexId, front: TexId) {
        self.slot_faces = Some((back, front));
    }

    pub fn set_ds_slot_faces(&mut self, back: TexId, front: TexId) {
        self.ds_slot_faces = Some((back, front));
    }

    fn top_slot_faces(&self) -> Option<(TexId, TexId)> {
        match self.two_panels {
            true => self.ds_slot_faces.or(self.slot_faces),
            false => self.slot_faces,
        }
    }

    fn slot_faces_for(&self, stem: &str) -> Option<(TexId, TexId)> {
        #[cfg(feature = "nds")]
        if self
            .shelf()
            .find(stem)
            .is_some_and(|(c, _)| c.platform == Platform::Nds)
        {
            return self.top_slot_faces();
        }
        let _ = stem;
        self.slot_now()
    }

    pub fn set_shelf_platform_face(&mut self, face: TexId, w: u32) {
        self.shelf_platform = slot_ui::Printed::new(face, w);
    }

    pub fn shelf_platform_missing(&self) -> bool {
        self.shelf_platform.face.is_none()
    }

    pub fn clear_shelf_platform(&mut self) {
        self.shelf_platform = slot_ui::Printed::default();
    }

    pub fn slot_text(&self) -> Option<String> {
        match self.slot_letter {
            Some(letter) => Some(letter.to_string()),
            None => self.shelf_platform_name().map(str::to_string),
        }
    }

    pub fn title_text(&self) -> Option<String> {
        // slotPlus 3.4: on the reel of games to add to PokeDaisy, each one's size and shelf.
        if self.daisy_picking() {
            return self.daisy_title();
        }
        if !self.state.show_titles {
            return None;
        }
        let shelf = self.shelf();
        shelf.carts.get(shelf.index).map(slot_ui::label_text)
    }

    pub fn set_shelf_title_face(&mut self, face: TexId, w: u32) {
        self.shelf_title = slot_ui::Printed::new(face, w);
    }

    pub fn clear_shelf_title(&mut self) {
        self.shelf_title = slot_ui::Printed::default();
    }

    fn title_alpha(&self) -> f32 {
        // slotPlus 3.4: "Delete <name>?" is printed there instead.
        if self.delete_asking() || self.daisy_asking() {
            return 0.0;
        }
        if !self.state.show_titles || (self.name_pending && self.slot_text().is_some()) {
            return 0.0;
        }
        let named = self.shelf_named.map(|at| self.now().saturating_sub(at));
        if named.is_some_and(|t| t < SLOT_NAME_IN_MS + SLOT_NAME_HOLD_MS) {
            return 0.0;
        }
        (1.0 - self.slot_name_alpha() / SLOT_NAME_ALPHA) * (1.0 - self.edit_dim())
    }

    fn edit_dim(&self) -> f32 {
        use crate::editing::{ease_in_out, progress, Edit, ENTER_MOVE_MS};
        match &self.edit {
            Some(Edit::Choosing { since, .. }) | Some(Edit::Removing { since, .. }) => {
                ease_in_out(progress(self.now(), *since, ENTER_MOVE_MS))
            }
            _ => 0.0,
        }
    }

    pub fn shelf_platform_name(&self) -> Option<&str> {
        self.next_shelf(1)?;
        Some(self.rack_name(self.shelves[self.shelf_at].0))
    }

    pub fn set_battery_percent_face(&mut self, face: TexId, w: u32) {
        self.battery_percent = slot_ui::Printed::new(face, w);
    }

    fn gauge(&self) -> slot_ui::Gauge {
        slot_ui::Gauge {
            battery: self.battery,
            percent: self.battery_percent,
            display: self.state.battery_display,
        }
    }

    pub fn set_shelf_clock_face(&mut self, face: TexId, w: u32) {
        self.shelf_clock = slot_ui::Printed::new(face, w);
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn carts(&self) -> impl Iterator<Item = &Cart> {
        self.shelves
            .iter()
            .filter(|(r, _)| r.platform().is_some())
            .flat_map(|(_, shelf)| shelf.carts.iter())
            .filter(|c| !slot_store::pokedaisy_add::is_add_cart(c))
    }

    pub fn seated_cart(&self) -> Option<&Cart> {
        let stem = match &self.phase {
            Phase::Inserting { cart, .. }
            | Phase::Playing { cart }
            | Phase::Ejecting { cart, .. }
            | Phase::Polaroids { cart } => cart,
            Phase::Doze { cart: Some(cart) } => cart,
            _ => return None,
        };
        self.shelf()
            .carts
            .iter()
            .find(|c| c.stem == *stem && self.seated_platform.is_none_or(|p| c.platform == p))
    }

    pub fn single_cart(&self) -> bool {
        // slotPlus 3.3: Splore alone isn't a single cart to start in: slot steps aside for it,
        // and would only start it again on coming back.
        let mut carts = self.carts();
        carts
            .next()
            .is_some_and(|c| !slot_store::pico8::is_splore(c))
            && carts.next().is_none()
    }

    pub fn set_faces(&mut self, faces: Vec<TexId>) {
        let mut faces = faces.into_iter();
        for (_, shelf) in &mut self.shelves {
            let n = shelf.carts.len();
            shelf.set_faces(faces.by_ref().take(n).collect());
        }
    }

    pub fn face_wants(&self) -> Vec<FaceWant> {
        let here = self.shelf();
        let screen = here.on_screen();
        let mut wants: Vec<(usize, usize)> = screen.iter().map(|i| (self.shelf_at, *i)).collect();
        for at in self.neighbour_shelves() {
            wants.extend(self.shelves[at].1.on_screen().into_iter().map(|i| (at, i)));
        }
        wants.extend(
            here.around(FACE_AHEAD)
                .into_iter()
                .filter(|i| !screen.contains(i))
                .map(|i| (self.shelf_at, i)),
        );
        wants.extend(self.bundle_seats());
        // slotPlus 3.4: the cart switcher shows Recents over a game, whatever shelf is behind.
        let switching = self.switcher.is_some();
        if switching {
            let recents = &self.shelves[RECENTS_AT].1;
            wants.extend(recents.on_screen().into_iter().map(|i| (RECENTS_AT, i)));
        }
        // slotPlus 3.4: Pick for Me's reel, all of it, before it passes.
        let path = self.spin_path();
        wants.splice(0..0, path.iter().map(|i| (self.shelf_at, *i)));
        let mut seen = std::collections::HashSet::new();
        wants.retain(|w| seen.insert(*w));
        wants
            .into_iter()
            .filter(|(at, i)| self.shelves[*at].1.face(*i).is_none())
            .map(|(shelf, index)| FaceWant {
                shelf,
                index,
                on_screen: (shelf == self.shelf_at
                    && (screen.contains(&index) || path.contains(&index)))
                    || (switching && shelf == RECENTS_AT),
            })
            .collect()
    }

    pub fn face_cart(&self, shelf: usize, index: usize) -> Option<&Cart> {
        self.shelves.get(shelf)?.1.carts.get(index)
    }

    fn unix_now(&self) -> u64 {
        self.utc_secs().max(0) as u64
    }

    /// slotPlus Shelf Life: how a cart has been kept, as its face should show it. A cart asked
    /// to come wrapped still comes unwrapped when the card holds a save for it.
    pub fn face_look(&self, cart: &Cart) -> slot_ui::shelf_life::Look {
        use slot_ui::shelf_life::{dust_level, wear_level, Look};
        // slotPlus 3.3: Splore isn't a game: never wrapped, dusty, worn or stamped. 3.4: nor
        // is "Add Game to PokeDaisy".
        if slot_store::pico8::is_splore(cart) || slot_store::pokedaisy_add::is_add_cart(cart) {
            return Look::default();
        }
        let record = self.play_log.get(cart.platform, &cart.stem);
        let recent = self
            .state
            .recents
            .iter()
            .any(|r| r.platform == cart.platform && r.stem == cart.stem);
        let played = recent || record.is_some_and(|r| r.unwrapped());
        let dust = match (self.state.dust, record.and_then(|r| r.idle_since())) {
            (true, Some(since)) if self.state.clock_set => {
                dust_level(self.unix_now().saturating_sub(since))
            }
            _ => 0,
        };
        let wear = match (self.state.wear, record) {
            (true, Some(r)) => wear_level(r.worn_seconds()),
            _ => 0,
        };
        // slotPlus: the stamp for a game beaten or mastered (RetroAchievements).
        let stamp = match self.state.stamps && crate::achievements_on() {
            true => self.achievement_awards.get(&cart.rom).map(|a| match a {
                slot_achievements::Award::Beaten => slot_ui::shelf_life::Stamp::Beaten,
                slot_achievements::Award::Mastered => slot_ui::shelf_life::Stamp::Mastered,
            }),
            false => None,
        };
        Look {
            wrap: self.state.shrink_wrap && !played,
            dust,
            wear,
            stamp,
        }
    }

    /// slotPlus: seconds the game has been played on this card, if it has been.
    pub fn play_seconds(&self, cart: &Cart) -> Option<u64> {
        self.play_log
            .get(cart.platform, &cart.stem)
            .filter(|r| r.seconds >= 60)
            .map(|r| r.seconds)
    }

    /// slotPlus: write the play log off the main thread. Writes can't land out of order: a
    /// write older than the last one written is dropped.
    fn save_play_log(&self) {
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::sync::Mutex;
        static ISSUED: AtomicU64 = AtomicU64::new(0);
        static WRITTEN: Mutex<u64> = Mutex::new(0);
        let Some(root) = self.root.clone() else {
            return;
        };
        let log = self.play_log.clone();
        let n = ISSUED.fetch_add(1, Ordering::SeqCst) + 1;
        let write = move || {
            let mut last = WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
            if *last > n {
                return;
            }
            if let Err(e) = slot_store::write_play_log(&root, &log) {
                eprintln!("slot: play log: {e}");
            }
            *last = n;
        };
        if std::thread::Builder::new()
            .name("slot-play-log".into())
            .spawn(write)
            .is_err()
        {
            eprintln!("slot: play log: writer thread failed to start");
        }
    }

    /// Note when each game on the card first sat on a shelf, so its dust starts from then.
    /// slotPlus 3.3: a game the card hasn't seen before has just arrived (from RomM,
    /// Gamebit or a computer), and its achievement set is fetched for it quietly. Not on a
    /// card with no log yet, where every game would look new.
    fn see_carts(&mut self) {
        if !self.state.clock_set || self.root.is_none() {
            return;
        }
        let now = self.unix_now();
        let games: Vec<(Platform, String)> =
            self.carts().map(|c| (c.platform, c.stem.clone())).collect();
        if !self.play_log.is_empty() {
            let arrived: Vec<PathBuf> = self
                .carts()
                .filter(|c| {
                    self.play_log
                        .get(c.platform, &c.stem)
                        .is_none_or(|r| r.seen.is_none())
                })
                // slotPlus 3.3: RetroAchievements has no PICO-8 sets.
                .filter(|c| c.platform != Platform::Pico8)
                .map(|c| c.rom.clone())
                .collect();
            for rom in arrived {
                if !self.arrivals.contains(&rom) {
                    self.arrivals.push(rom);
                }
            }
        }
        if self
            .play_log
            .see(games.iter().map(|(p, s)| (*p, s.as_str())), now)
        {
            self.save_play_log();
        }
    }

    fn reface_if(
        &mut self,
        platform: Platform,
        stem: &str,
        before: Option<slot_ui::shelf_life::Look>,
    ) {
        let cart = self
            .carts()
            .find(|c| c.platform == platform && c.stem == stem)
            .cloned();
        if let Some(cart) = cart {
            if before != Some(self.face_look(&cart)) {
                self.reface(stem);
            }
        }
    }

    fn look_of(&self, platform: Platform, stem: &str) -> Option<slot_ui::shelf_life::Look> {
        self.carts()
            .find(|c| c.platform == platform && c.stem == stem)
            .map(|c| self.face_look(c))
    }

    /// A cart going into the slot: its shrink wrap comes off, and its dust starts again.
    /// Its face is redrawn whenever either changes, so a dusty cart comes back out clean.
    fn note_inserted(&mut self, platform: Platform, stem: &str) {
        if !self.state.clock_set {
            return;
        }
        let before = self.look_of(platform, stem);
        let now = self.unix_now();
        self.play_log.add_play(platform, stem, 0, now);
        self.reface_if(platform, stem, before);
    }

    /// slotPlus: the day's play a locked Kid Mode allows, in seconds.
    fn kid_limit(&self) -> Option<u32> {
        (self.kid_locked() && self.state.kid_allowance > 0)
            .then(|| u32::from(self.state.kid_allowance) * 60)
    }

    /// A new day starts the allowance again.
    fn kid_roll_day(&mut self) {
        let today = self.wall_secs().div_euclid(86_400);
        if self.state.kid_day != today {
            self.state.kid_day = today;
            self.state.kid_used = 0;
            self.kid_frac = 0.0;
            self.kid_warned = false;
            self.persist_soon();
        }
    }

    /// slotPlus 3.4: a locked Kid Mode's bedtime has come (and wake-up hasn't). Needs the
    /// clock set, as a handheld that doesn't know the time can't know it's late.
    pub fn kid_bedtime_now(&self) -> bool {
        let Some(bedtime) = self.state.kid_bedtime.filter(|_| self.kid_locked()) else {
            return false;
        };
        if !self.state.clock_set {
            return false;
        }
        let minute = (self.wall_secs().rem_euclid(86_400) / 60) as u16;
        in_bedtime(minute, bedtime, self.state.kid_wake)
    }

    /// slotPlus 3.4: whole minutes until a locked Kid Mode's bedtime, if one is set and it
    /// isn't bedtime already.
    fn kid_minutes_to_bed(&self) -> Option<u16> {
        let bedtime = self.state.kid_bedtime.filter(|_| self.kid_locked())?;
        if !self.state.clock_set || self.kid_bedtime_now() {
            return None;
        }
        let minute = (self.wall_secs().rem_euclid(86_400) / 60) as u16;
        Some((bedtime + 24 * 60 - minute) % (24 * 60))
    }

    /// The day's allowance is used up.
    pub fn kid_time_up(&mut self) -> bool {
        let Some(limit) = self.kid_limit() else {
            return false;
        };
        self.kid_roll_day();
        self.state.kid_used >= limit
    }

    /// slotPlus: a moment of play in a locked Kid Mode, counted against the day's
    /// allowance. A warning five minutes before the end; at the end the game saves and the
    /// cart comes out, as a parent would take the Game Boy away.
    pub fn kid_tick(&mut self, dt: f32) {
        // slotPlus 3.4: bedtime, as the allowance's end: a warning five minutes before, and
        // at bedtime the game saves and the cart comes out.
        if matches!(self.phase, Phase::Playing { .. }) {
            if self.kid_bedtime_now() {
                self.hud.toast(Toast::KidBedtime, self.now());
                self.persist_soon();
                return self.eject();
            }
            match self.kid_minutes_to_bed() {
                Some(left) if left <= 5 && !self.kid_bed_warned => {
                    self.kid_bed_warned = true;
                    self.hud.toast(Toast::KidBedtimeSoon, self.now());
                }
                Some(left) if left > 5 => self.kid_bed_warned = false,
                _ => {}
            }
        }
        let Some(limit) = self.kid_limit() else {
            return;
        };
        self.kid_roll_day();
        self.kid_frac += dt.clamp(0.0, 0.5);
        let whole = self.kid_frac.floor();
        self.kid_frac -= whole;
        self.state.kid_used = self.state.kid_used.saturating_add(whole as u32);
        let left = limit.saturating_sub(self.state.kid_used);
        if left == 0 {
            if matches!(self.phase, Phase::Playing { .. }) {
                self.hud.toast(Toast::KidTimeUp, self.now());
                self.persist_soon();
                self.eject();
            }
        } else if left <= 300 && !self.kid_warned {
            self.kid_warned = true;
            self.hud.toast(Toast::KidTimeLow, self.now());
        } else if left > 300 {
            self.kid_warned = false;
        }
    }

    /// slotPlus: time spent playing a game, counted by the session while it runs.
    pub fn add_play_time(&mut self, platform: Platform, stem: &str, seconds: u64) {
        if seconds == 0 {
            return;
        }
        let before = self.look_of(platform, stem);
        let now = self.unix_now();
        self.play_log.add_play(platform, stem, seconds, now);
        // slotPlus 3.4: and toward the session RetroShelf will be sent.
        self.shelf_played(platform, stem, seconds);
        // slotPlus: and toward this month, for the monthly summary, once the clock is set.
        if self.state.clock_set {
            let month = slot_store::month_key(self.wall_secs());
            self.play_log.add_month(platform, stem, &month, seconds);
        }
        self.save_play_log();
        if self.kid_limit().is_some() {
            self.persist_soon();
        }
        self.reface_if(platform, stem, before);
    }

    /// slotPlus Shelf Life: wipe the selected cart. True when there was anything to wipe.
    pub fn clean_selected(&mut self) -> bool {
        let Some(cart) = self.selected_cart().cloned() else {
            return false;
        };
        // Clean Button Resets says what a wipe takes off; with none of that on the cart
        // there's nothing to wipe.
        let resets = self.state.clean_resets;
        let look = self.face_look(&cart);
        let (dust, wear) = (
            resets.dust() && look.dust > 0,
            resets.wear() && look.wear > 0,
        );
        if !dust && !wear {
            return false;
        }
        let now = self.unix_now();
        self.play_log
            .clean_only(cart.platform, &cart.stem, now, resets.dust(), resets.wear());
        self.save_play_log();
        self.reface(&cart.stem);
        true
    }

    pub fn set_cart_face(&mut self, shelf: usize, index: usize, tex: TexId) -> Option<TexId> {
        self.shelves.get_mut(shelf)?.1.set_face(index, tex)
    }

    pub fn set_cart_interior(&mut self, shelf: usize, index: usize, tex: TexId) -> Option<TexId> {
        self.shelves.get_mut(shelf)?.1.set_interior(index, tex)
    }

    pub fn shed_faces(&mut self) -> Vec<TexId> {
        let neighbours = self.neighbour_shelves();
        let bundle = self.bundle_seats();
        let spin_path = self.spin_path();
        let mut shed = std::mem::take(&mut self.orphaned);
        for (at, (_, shelf)) in self.shelves.iter_mut().enumerate() {
            let mut keep = if at == self.shelf_at {
                shelf.around(FACE_KEEP)
            } else if neighbours.contains(&at) {
                shelf.on_screen()
            } else {
                Vec::new()
            };
            keep.extend(bundle.iter().filter(|(s, _)| *s == at).map(|(_, i)| *i));
            if at == self.shelf_at {
                keep.extend(spin_path.iter().copied());
            }
            // slotPlus 3.4: the cart switcher's carts are kept while it shows. They were
            // shed every frame, so their pictures were handed to other carts as it drew.
            if at == RECENTS_AT && self.switcher.is_some() {
                keep.extend(shelf.on_screen());
            }
            for i in 0..shelf.carts.len() {
                if !keep.contains(&i) {
                    shed.extend(shelf.take_face(i));
                    shed.extend(shelf.take_interior(i));
                }
            }
        }
        shed
    }

    fn neighbour_shelves(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for by in [1, -1] {
            if let Some(at) = self.next_shelf(by) {
                if !out.contains(&at) {
                    out.push(at);
                }
            }
        }
        out
    }

    pub fn set_snapshot(&mut self, snapshot: Box<dyn Snapshot>) {
        self.snapshot = Some(snapshot);
    }

    pub fn set_core(&mut self, core: Core) {
        self.core = core;
    }

    pub fn set_platform(&mut self, platform: Platform) {
        self.platform = platform;
    }

    pub fn set_named_core(&mut self, named: bool) {
        self.named_core = named;
    }

    pub fn set_video_mode(&mut self, mode: VideoMode) {
        self.video_mode = mode;
        // The Pokémon mini's L1 and R1 are its Shake and C, so its picture is a setting
        // of its own rather than each game's.
        if self.playing_platform() == Platform::Pm {
            self.video_mode = self.pm_picture();
        }
        // The GKD's Game Boy and Game Boy Color have no Stretch: always the whole screen.
        if gkd_game_boy(self.playing_platform()) {
            self.video_mode = VideoMode::Actual;
        }
    }

    /// slotPlus 3.4: whether a PICO-8 game is playing (its Fill row is then the game's own).
    fn playing_pico8(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. }) && self.playing_platform() == Platform::Pico8
    }

    /// slotPlus 3.4: PICO-8's Fill row: the playing game's picture, or from the shelf, how a
    /// game not yet sized starts.
    fn pico8_filled(&self) -> bool {
        match self.playing_pico8() {
            true => self.video_mode == VideoMode::Stretch,
            false => self.state.pico8_fill,
        }
    }

    /// slotPlus 3.4: how a game sized with neither L1 nor R1 starts: PICO-8 as its Fill
    /// says, anything else at actual size.
    pub fn first_picture(&self, platform: Platform) -> VideoMode {
        match platform == Platform::Pico8 && self.state.pico8_fill {
            true => VideoMode::Stretch,
            false => VideoMode::Actual,
        }
    }

    fn pm_picture(&self) -> VideoMode {
        match self.state.pm_full_screen {
            true => VideoMode::Stretch,
            false => VideoMode::Actual,
        }
    }

    /// A DS game's view of its screens, as it was last left.
    pub fn set_ds_view(&mut self, view: DsView) {
        self.ds_view = view;
    }

    pub fn ds_view(&self) -> DsView {
        self.ds_view
    }

    /// The view drawn: while the stylus is out, the bottom screen it touches
    /// is the main one, unless both are already shown full size.
    fn ds_view_shown(&self) -> DsView {
        match (self.ds_view.layout, self.stylus.is_some()) {
            (DsLayout::Stacked, _) | (_, false) => self.ds_view,
            (layout, true) => DsView {
                main: DsScreen::Bottom,
                layout,
            },
        }
    }

    /// The DS screens drawn, the main one and maybe the other over it, in the canvas's pixels.
    pub fn ds_parts(&self) -> (DsPart, Option<DsPart>) {
        let c = self.canvas();
        self.ds_view_shown().parts_on((c.w, c.h))
    }

    /// A place on the canvas in the 720x480 units a game's layout is given in, which span the
    /// whole canvas.
    fn out_units(&self, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        let c = self.canvas();
        let (sx, sy) = (slot_gfx::OUT_W as f32 / c.w, slot_gfx::OUT_H as f32 / c.h);
        [x * sx, y * sy, w * sx, h * sy]
    }

    /// The DS's other screen, where its layout draws one over the main one:
    /// the part of the buffer, and where on the canvas.
    pub fn game_inset(&self) -> Option<([f32; 4], [f32; 4])> {
        if self.playing_platform() != Platform::Nds {
            return None;
        }
        self.ds_parts().1.map(|p| (p.src, self.out_units(p.dst)))
    }

    /// Whether the game is drawn sharp bilinear: a DS game, whose layouts
    /// put its screens at 1.25x and 2.5x as well as 2x.
    pub fn game_sharp(&self) -> bool {
        self.playing_platform() == Platform::Nds
    }

    /// The PNG a DS bezel set draws for the layout on screen, while a DS
    /// game plays.
    pub fn ds_bezel_file(&self) -> Option<&'static str> {
        (self.playing_platform() == Platform::Nds).then(|| self.ds_view.layout.bezel_file())
    }

    /// Swap which of a DS game's screens is the main one, L2's job.
    pub fn swap_ds_screens(&mut self) {
        self.ds_view = self.ds_view.swapped();
        self.keep_ds_view();
    }

    /// Step a DS game to its next layout, SELECT + L2's job, and say which.
    pub fn next_ds_layout(&mut self) {
        self.ds_view = self.ds_view.next_layout();
        self.keep_ds_view();
        let at = self.ds_view.layout.index() as u8;
        self.hud.toast(Toast::DsLayout(at), self.now());
    }

    fn keep_ds_view(&mut self) {
        let (Some(root), Phase::Playing { cart }) = (self.root.clone(), &self.phase) else {
            return;
        };
        let written = video_mode::write_ds_view(&root, cart, self.ds_view);
        if let Err(e) = &written {
            eprintln!("slot: video: could not write nds_view.txt: {e}");
        }
        self.card_writes.wrote("nds_view.txt", &written);
    }

    /// Take out the DS stylus (R2 down) or put it away (R2 up).
    pub fn stylus_out(&mut self, out: bool) {
        match (out, self.stylus) {
            (true, None) => self.stylus = Some(Stylus::at(self.stylus_at)),
            (false, Some(s)) => {
                self.stylus_at = (s.x, s.y);
                self.stylus = None;
            }
            _ => {}
        }
    }

    /// Whether the stylus, being out, takes the button from the game.
    pub fn stylus_takes(&self, btn: Btn) -> bool {
        self.stylus.is_some() && Stylus::takes(btn)
    }

    pub fn stylus_press(&mut self, btn: Btn, down: bool) {
        if let Some(s) = &mut self.stylus {
            s.press(btn, down);
        }
    }

    /// What the DS core's touch screen reads: the stylus, or nothing.
    pub fn pointer(&self) -> Option<slot_retro::Pointer> {
        self.stylus.map(|s| s.pointer())
    }

    /// The stylus moves with the D-pad, and goes away with the DS controls,
    /// when a menu opens over the game or it ends.
    fn tick_stylus(&mut self, dt: f32) {
        if !self.ds_controls() {
            self.stylus_out(false);
        }
        if let Some(s) = &mut self.stylus {
            s.tick(dt);
        }
    }

    /// The stylus's cursor over the bottom screen: a cross, and a dot in its
    /// middle while it touches.
    fn draw_stylus(&self, out: &mut Vec<Draw>) {
        let Some(s) = self.stylus else {
            return;
        };
        // Over the bottom screen, wherever the layout draws it.
        let (main, other) = self.ds_parts();
        let Some(bottom) = [Some(main), other]
            .into_iter()
            .flatten()
            .find(|p| p.screen == DsScreen::Bottom)
        else {
            return;
        };
        let [dx, dy, dw, dh] = bottom.dst;
        let x = dx + s.x / crate::stylus::SCREEN_W * dw;
        let y = dy + s.y / crate::stylus::SCREEN_H * dh;
        let (arm, thick) = (11.0, 3.0);
        let bar = |out: &mut Vec<Draw>, w: f32, h: f32, pad: f32, colour: [f32; 4]| {
            out.push(Draw::Rect {
                x: x - w / 2.0 - pad,
                y: y - h / 2.0 - pad,
                w: w + pad * 2.0,
                h: h + pad * 2.0,
                colour,
            });
        };
        let (dark, light) = ([0.0, 0.0, 0.0, 0.8], [1.0, 1.0, 1.0, 1.0]);
        for (pad, colour) in [(1.5, dark), (0.0, light)] {
            bar(out, arm * 2.0, thick, pad, colour);
            bar(out, thick, arm * 2.0, pad, colour);
        }
        if s.touching {
            bar(out, 7.0, 7.0, 1.5, dark);
            bar(out, 7.0, 7.0, 0.0, [1.0, 0.85, 0.2, 1.0]);
        }
    }

    /// Whether the DS's own controls are live: a DS game is playing, shown,
    /// and no menu is over it.
    /// slotPlus (GKD): whether the stick is the game's own: an N64 game on screen, with no
    /// menu over it. Then it steers the N64's control stick, not the d-pad.
    pub fn stick_is_the_games(&self) -> bool {
        self.playing_platform() == Platform::N64
            && matches!(self.phase, Phase::Playing { .. })
            && self.in_game_menu.is_none()
            && self.game_visible()
    }

    /// slotPlus (GKD): set by the frontend from the handheld's stick each frame.
    pub fn set_stick(&mut self, at: (i16, i16)) {
        self.stick = at;
    }

    /// slotPlus (GKD): the stick for the core, centred unless it is the game's.
    pub fn analog(&self) -> (i16, i16) {
        match self.stick_is_the_games() {
            true => self.stick,
            false => (0, 0),
        }
    }

    /// slotPlus 3.4: whether a PokeDaisy DS game is being played (its own controls take some of
    /// slot's shortcuts' buttons: `session::pokedaisy_ds_takes`).
    pub fn pokedaisy_ds_playing(&self) -> bool {
        self.playing_platform() == Platform::PdNds && matches!(self.phase, Phase::Playing { .. })
    }

    pub fn ds_controls(&self) -> bool {
        self.playing_platform() == Platform::Nds
            && matches!(self.phase, Phase::Playing { .. })
            && self.in_game_menu.is_none()
            && self.game_visible()
    }

    pub fn source_rect(&self) -> [f32; 4] {
        // slotPlus 3.4: PokeDaisy lays out its own DS screens: its frame, as `picture` crops it,
        // not the window DSperate's stacked pair is cut from.
        if self.playing_platform().is_pokedaisy() {
            return self.picture().1;
        }
        match self.playing_platform().hardware() {
            // slotPlus 3.3: PICO-8's square, as `picture` lays it out.
            Platform::Gba | Platform::Gb | Platform::Gbc | Platform::Pico8 => self.picture().1,
            Platform::Nds => self.ds_parts().0.src,
            // slotPlus (GKD): the game's own picture, sized by its Scale.
            _ if video_mode::gkd_whole(self.platform) => video_mode::source_rect_shown(
                self.platform,
                VideoMode::Stretch,
                self.portrait(),
                self.shown,
            ),
            _ => video_mode::source_rect_shown(
                self.platform,
                self.video_mode,
                self.portrait(),
                self.shown,
            ),
        }
    }

    /// Tell the app the size of the picture the core last drew. Only a
    /// WonderSwan or Lynx game turned on its side makes it taller than wide,
    /// and a TurboGrafx-16 game changes its width as it goes.
    pub fn set_frame_shape(&mut self, shown: (u32, u32)) {
        self.portrait = shown.1 > shown.0;
        self.shown = shown;
    }

    /// slotPlus 3.3: where PokeDaisy's core says its game is in the frame (`set_frame_shape`'s).
    pub fn set_game_rect(&mut self, rect: Option<[u32; 4]>) {
        self.pd_game_rect = rect;
    }

    /// slotPlus 3.3: a PokeDaisy Game Boy game's shader: the Game Boy's (or Game Boy Color's),
    /// while PokeDaisy says its frame shows the game and not its companion or quick menu, and
    /// only the LCD ones (`Shader::POKEDAISY_GB`). The whole canvas is shaded: the black around
    /// the game stays black under each of them.
    fn pokedaisy_gb_shader(&self, platform: Platform) -> Shader {
        let chosen = match platform {
            Platform::PdGbc => self.state.shader_gbc,
            _ => self.state.shader_gb,
        };
        match self.pd_game_rect.is_some() && Shader::POKEDAISY_GB.contains(&chosen) {
            true => chosen,
            false => Shader::Off,
        }
    }

    /// The Game Boy's Shader choices: PokeDaisy's own short list while one of its Game Boy
    /// games is playing, which the row steps through and shows.
    fn gb_shader_choices(&self) -> &'static [Shader] {
        match self.playing_platform() {
            Platform::PdGb | Platform::PdGbc => &Shader::POKEDAISY_GB,
            _ => &Shader::GB,
        }
    }

    /// A Game Boy Shader row's setting as the playing game takes it: one PokeDaisy has no use
    /// for (a screen texture) shows as Off there.
    fn gb_shader_shown(&self, chosen: Shader) -> Shader {
        match self.gb_shader_choices().contains(&chosen) {
            true => chosen,
            false => Shader::Off,
        }
    }

    /// slotPlus: PokeDaisy's frame, centred in its buffer: 240x160 in play, 360x240 for its
    /// companion and 480x320 for its quick menu, all 3:2, each filling the screen.
    fn pokedaisy_frame(&self, platform: Platform) -> (u32, u32) {
        let (bw, bh) = platform.source_size();
        match self.shown {
            (w, h) if w > 0 && h > 0 => (w.min(bw), h.min(bh)),
            _ => platform.picture(),
        }
    }

    /// Whether the core is drawing a frame taller than wide.
    pub fn frame_is_tall(&self) -> bool {
        self.portrait
    }

    fn portrait(&self) -> bool {
        self.portrait && self.platform.turns()
    }

    /// Size of the video buffer the running platform's frames are in.
    pub fn source_size(&self) -> (u32, u32) {
        self.platform.source_size()
    }

    /// slotPlus 3.4: a Super Game Boy game on a TV, drawing its border round the Game Boy's
    /// picture: its frames are the Super Game Boy's whole 256x224.
    pub fn sgb_bordered(&self) -> bool {
        matches!(self.playing_platform(), Platform::Gb | Platform::Gbc)
            && self.shown == crate::core::SGB_FRAME
    }

    fn picture(&self) -> (Sizing, [f32; 4]) {
        let platform = self.playing_platform();
        // slotPlus 3.4: the border and all, at a whole scale, as a Super Game Boy drew it.
        if self.sgb_bordered() {
            return (Sizing::Integer, WHOLE_TEXTURE);
        }
        if platform.is_pokedaisy() {
            let (bw, bh) = platform.source_size();
            let (w, h) = self.pokedaisy_frame(platform);
            let (x, y) = ((bw - w) / 2, (bh - h) / 2);
            let (bw, bh) = (bw as f32, bh as f32);
            return (
                Sizing::Fit,
                [x as f32 / bw, y as f32 / bh, w as f32 / bw, h as f32 / bh],
            );
        }
        video_mode::picture_for(
            platform,
            self.video_mode,
            self.drawn_scale(platform),
            self.resolved_stretch(platform),
        )
    }

    fn scale_of(&self, platform: Platform) -> Scale {
        if crate::edition::is_core() && matches!(platform, Platform::Gb | Platform::Gbc) {
            return Scale::Fit;
        }
        match platform {
            Platform::Gba | Platform::Gbav => self.state.scale_gba,
            #[cfg(feature = "nds")]
            Platform::Nds => self.state.scale_gba,
            Platform::Gb => gkd_gb_scale(self.state.scale_gb),
            Platform::Gbc => gkd_gb_scale(self.state.scale_gbc),
            Platform::Ws => self.state.scale_ws,
            Platform::Lynx => self.state.scale_lynx,
            Platform::Ngp => self.state.scale_ngp,
            Platform::Nes => self.state.scale_nes,
            Platform::Snes => self.state.scale_snes,
            Platform::N64 => self.state.scale_n64,
            Platform::Sms => self.state.scale_sms,
            Platform::Md => self.state.scale_md,
            Platform::Sega32x => self.state.scale_32x,
            Platform::Tg16 => self.state.scale_tg16,
            Platform::Gg => Scale::Integer,
            _ => Scale::default(),
        }
    }

    fn stretch_of(&self, platform: Platform) -> Stretch {
        if crate::edition::is_core() && matches!(platform, Platform::Gb | Platform::Gbc) {
            return Stretch::FullScreen;
        }
        match platform {
            Platform::Gb => self.state.stretch_gb,
            Platform::Gbc => self.state.stretch_gbc,
            _ => Stretch::Classic,
        }
    }

    pub fn game_layout(&self) -> GameLayout {
        if self.playing_platform() == Platform::Nds {
            return GameLayout {
                panel: false,
                rect: self.out_units(self.ds_parts().0.dst),
            };
        }
        let (sizing, source) = self.picture();
        self.layout_of(self.playing_platform(), sizing, source)
    }

    fn layout_of(&self, platform: Platform, sizing: Sizing, source: [f32; 4]) -> GameLayout {
        if platform.is_pokedaisy() {
            return slot_gfx::game_layout(self.panel, self.pokedaisy_frame(platform), sizing);
        }
        #[cfg(feature = "nds")]
        if platform == Platform::Nds {
            return slot_gfx::game_layout(self.panel, platform.picture(), sizing);
        }
        let picture = match source == WHOLE_TEXTURE {
            true if self.sgb_bordered() => crate::core::SGB_FRAME,
            true => (slot_gfx::SRC_W, slot_gfx::SRC_H),
            // slotPlus (GKD): a TurboGrafx-16 game's picture changes width as it goes.
            false if video_mode::gkd_whole(platform) => {
                video_mode::picture_of(platform, self.shown)
            }
            false => platform.picture(),
        };
        // slotPlus (GKD): an NES picture in a TV's 4:3 where Aspect asks for it.
        // slotPlus (GKD): an SNES game's high resolution frames (512 wide, 448 or 478 lines
        // interlaced) have half-width or half-height pixels: sized as the picture they show.
        let picture = match platform {
            Platform::Snes => (
                if picture.0 >= 512 {
                    picture.0 / 2
                } else {
                    picture.0
                },
                if picture.1 >= 400 {
                    picture.1 / 2
                } else {
                    picture.1
                },
            ),
            // slotPlus (GKD): an N64 game's 640x480 frames are its 320x240 drawn finer.
            Platform::N64 if picture.0 >= 480 => (picture.0 / 2, picture.1 / 2),
            _ => picture,
        };
        let tv = match platform {
            Platform::Nes => self.state.nes_tv_aspect,
            Platform::Snes => self.state.snes_tv_aspect,
            _ => false,
        };
        let shape = (tv && video_mode::gkd_whole(platform)).then_some((4, 3));
        slot_gfx::game_layout_shaped(self.panel, picture, sizing, shape)
    }

    fn shown_as(
        &self,
        platform: Platform,
        mode: VideoMode,
        scale: Scale,
        stretch: Stretch,
    ) -> (bool, [i32; 4]) {
        let (sizing, source) = video_mode::picture_for(platform, mode, scale, stretch);
        let layout = self.layout_of(platform, sizing, source);
        let (_, crop) =
            video_mode::picture_for(platform, VideoMode::Actual, Scale::Integer, stretch);
        let [rx, ry, rw, rh] = layout.rect;
        let at = |from: f32, len: f32, off: f32, src: f32, size: f32| {
            ((from + (off - src) / len * size) * 100.0).round() as i32
        };
        (
            layout.panel,
            [
                at(rx, source[2], crop[0], source[0], rw),
                at(ry, source[3], crop[1], source[1], rh),
                (crop[2] / source[2] * rw * 100.0).round() as i32,
                (crop[3] / source[3] * rh * 100.0).round() as i32,
            ],
        )
    }

    fn scale_candidates(platform: Platform) -> &'static [Scale] {
        match platform.hardware() {
            Platform::Gba if video_mode::gba_scales_square() => GKD_GBA_SCALES,
            Platform::Gb | Platform::Gbc if video_mode::gba_scales_square() => GKD_GB_SCALES,
            // The Game Gear fills the GKD exactly at 10x: no other size (the user, 2026-12-11).
            Platform::Gg if video_mode::gba_scales_square() => &[Scale::Integer],
            Platform::Ws
            | Platform::Lynx
            | Platform::Ngp
            | Platform::Tg16
            | Platform::Nes
            | Platform::Snes
            | Platform::N64
            | Platform::Sms
            | Platform::Md
            | Platform::Sega32x
                if video_mode::gba_scales_square() =>
            {
                GKD_GBA_SCALES
            }
            Platform::Gba => &[Scale::Fit, Scale::Integer, Scale::FullScreen],
            _ => &[Scale::SpFrame, Scale::Integer, Scale::Fit],
        }
    }

    /// slotPlus (GKD): the NES Aspect setting, 4:3 (`true`) or Uncorrected.
    pub fn set_nes_tv_aspect(&mut self, on: bool) {
        self.state.nes_tv_aspect = on;
    }

    pub fn scale_choices(&self, platform: Platform) -> Vec<Scale> {
        let mut seen = Vec::new();
        let mut choices = Vec::new();
        for &scale in Self::scale_candidates(platform) {
            let shown = self.shown_as(platform, VideoMode::Actual, scale, Stretch::Classic);
            match seen.iter().position(|s| *s == shown) {
                Some(at) if choices[at] == Scale::SpFrame => choices[at] = scale,
                Some(_) => {}
                None => {
                    seen.push(shown);
                    choices.push(scale);
                }
            }
        }
        choices
    }

    pub fn stretch_choices(&self, platform: Platform) -> Vec<Stretch> {
        if platform.hardware() == Platform::Gba || gkd_game_boy(platform) {
            return Vec::new();
        }
        let mut seen = Vec::new();
        let mut choices = Vec::new();
        for stretch in [Stretch::Classic, Stretch::FullScreen] {
            let shown = self.shown_as(platform, VideoMode::Stretch, Scale::SpFrame, stretch);
            if !seen.contains(&shown) {
                seen.push(shown);
                choices.push(stretch);
            }
        }
        choices
    }

    pub fn resolved_scale(&self, platform: Platform) -> Scale {
        let stored = self.scale_of(platform);
        let shown = self.shown_as(platform, VideoMode::Actual, stored, Stretch::Classic);
        self.scale_choices(platform)
            .into_iter()
            .find(|&c| {
                c == stored
                    || self.shown_as(platform, VideoMode::Actual, c, Stretch::Classic) == shown
            })
            .or_else(|| self.scale_choices(platform).first().copied())
            .unwrap_or_default()
    }

    fn drawn_scale(&self, platform: Platform) -> Scale {
        let stored = self.scale_of(platform);
        let shown = self.shown_as(platform, VideoMode::Actual, stored, Stretch::Classic);
        Self::scale_candidates(platform)
            .iter()
            .copied()
            .find(|&c| self.shown_as(platform, VideoMode::Actual, c, Stretch::Classic) == shown)
            .unwrap_or(stored)
    }

    pub fn resolved_stretch(&self, platform: Platform) -> Stretch {
        let stored = self.stretch_of(platform);
        let shown = self.shown_as(platform, VideoMode::Stretch, Scale::SpFrame, stored);
        self.stretch_choices(platform)
            .into_iter()
            .find(|&c| {
                c == stored
                    || self.shown_as(platform, VideoMode::Stretch, Scale::SpFrame, c) == shown
            })
            .unwrap_or_default()
    }

    fn cycle_scale(&mut self, platform: Platform, right: bool) {
        let choices = self.scale_choices(platform);
        let at = choices
            .iter()
            .position(|&c| c == self.resolved_scale(platform))
            .unwrap_or(0);
        let n = choices.len();
        let to = choices[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }];
        match platform {
            Platform::Gba | Platform::Gbav => self.state.scale_gba = to,
            #[cfg(feature = "nds")]
            Platform::Nds => self.state.scale_gba = to,
            Platform::Gb => self.state.scale_gb = to,
            Platform::Gbc => self.state.scale_gbc = to,
            Platform::Ws => self.state.scale_ws = to,
            Platform::Lynx => self.state.scale_lynx = to,
            Platform::Ngp => self.state.scale_ngp = to,
            Platform::Nes => self.state.scale_nes = to,
            Platform::Snes => self.state.scale_snes = to,
            Platform::N64 => self.state.scale_n64 = to,
            Platform::Sms => self.state.scale_sms = to,
            Platform::Md => self.state.scale_md = to,
            Platform::Sega32x => self.state.scale_32x = to,
            Platform::Tg16 => self.state.scale_tg16 = to,
            _ => {}
        }
    }

    fn cycle_stretch(&mut self, platform: Platform, right: bool) {
        let choices = self.stretch_choices(platform);
        let Some(at) = choices
            .iter()
            .position(|&c| c == self.resolved_stretch(platform))
        else {
            return;
        };
        let n = choices.len();
        let to = choices[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }];
        match platform {
            Platform::Gbc => self.state.stretch_gbc = to,
            _ => self.state.stretch_gb = to,
        }
    }

    pub fn picture_fills(&self) -> bool {
        match self.playing_platform().hardware() {
            _ if self.playing_platform().is_pokedaisy() => {
                self.picture().0 == Sizing::Panel && self.game_layout().panel
            }
            Platform::Gba => self.picture().0 == Sizing::Panel && self.game_layout().panel,
            _ => self.video_mode == VideoMode::Stretch,
        }
    }

    fn slot_owns_the_shoulders(&self) -> bool {
        // The GKD's Game Boy has no Stretch for L1 and R1 to switch to.
        matches!(self.phase, Phase::Playing { .. })
            && !gkd_game_boy(self.platform)
            && !video_mode::gkd_whole(self.platform)
            && matches!(
                self.platform.hardware(),
                Platform::Gb
                    | Platform::Gbc
                    | Platform::Gg
                    | Platform::Ngp
                    | Platform::Tg16
                    | Platform::Pico8
            )
            && !self.platform.is_pokedaisy()
    }

    pub fn taken_buttons(&self) -> Vec<Btn> {
        // slotPlus: Play-On keeps every button, Up and Down included, even while a song plays:
        // its volume is the handheld's own volume buttons.
        if !self.slot_owns_the_shoulders() {
            return Vec::new();
        }
        [Btn::L1, Btn::R1]
            .into_iter()
            .filter(|b| !self.bound_to_game(*b))
            .collect()
    }

    fn bound_to_game(&self, b: Btn) -> bool {
        GameButton::of(self.platform).iter().any(|g| {
            self.controls
                .game(*g)
                .is_some_and(|x| x.modifier.is_none() && crate::input::device_btn(x.button) == b)
        })
    }

    pub fn controls(&self) -> Controls {
        self.controls
    }

    pub fn shortcuts(&self) -> ShortcutKeys {
        self.shortcuts
    }

    pub fn set_printer_face(&mut self, tex: TexId) {
        self.studio_printer = Some(tex);
    }

    pub fn set_plugged_face(&mut self, tex: TexId) {
        self.plugged_face = Some(tex);
    }

    pub fn capturing(&self) -> bool {
        self.capture.is_some()
    }

    pub fn capture_row(&self) -> Option<QuickRow> {
        self.capture.map(|c| c.row)
    }

    fn start_capture(&mut self, row: QuickRow) {
        self.capture = Some(BindCapture {
            row,
            menu: false,
            first: None,
        });
    }

    pub fn capture_input(&mut self, ev: RawEvent) {
        let Some(mut c) = self.capture else {
            return;
        };
        let pairs = c.row.game_button().is_none();
        match ev {
            RawEvent::Down(Btn::Menu) if c.first.is_none() => c.menu = true,
            RawEvent::Up(Btn::Menu) => c.menu = false,
            RawEvent::Down(b) => {
                if let Some(button) = crate::input::btn_device(b) {
                    let binding = match (c.menu, c.first) {
                        (true, _) => Binding::with(Modifier::Menu, button),
                        (false, Some(first)) => Binding::pair(first, button),
                        (false, None) if pairs => {
                            c.first = Some(button);
                            self.capture = Some(c);
                            return;
                        }
                        (false, None) => Binding::plain(button),
                    };
                    return self.bind(c.row, binding);
                }
            }
            RawEvent::Up(b) => {
                if let Some(first) = c.first.filter(|f| crate::input::btn_device(b) == Some(*f)) {
                    return self.bind(c.row, Binding::plain(first));
                }
            }
        }
        self.capture = Some(c);
    }

    fn bind(&mut self, row: QuickRow, binding: Option<Binding>) {
        self.capture = None;
        self.set_binding(row, binding);
        if let Some(other) = self.clash(row) {
            let now = self.now();
            self.hud.toast(Toast::Duplicate(other), now);
        }
    }

    pub fn clash(&self, row: QuickRow) -> Option<QuickRow> {
        self.binding_table().clash(row)
    }

    pub fn binding_table(&self) -> crate::input::Table {
        if self.kid_locked() {
            return crate::input::Table::kid(
                &self.controls,
                &self.shortcuts,
                &self.carousel,
                self.state.kid_mode,
            );
        }
        crate::input::Table::new(&self.controls, &self.shortcuts, &self.carousel)
    }

    pub fn input_context(&self) -> slot_input::Context {
        let overlaid = self.game_menu_open()
            || self.in_game_menu().is_some()
            || self.repair_prompt()
            || self.shutting_down();
        let shelf = matches!(self.phase, Phase::Shelf)
            && !self.picker_open()
            && !self.repair_prompt
            && self.reset_prompt.is_none()
            && self.default_core_prompt.is_none()
            && self.firmware_prompt.is_none()
            && self.studio.is_none()
            && self.fetch_art.is_none();
        match self.phase {
            Phase::Playing { .. } if !overlaid => slot_input::Context::Game,
            _ if shelf => slot_input::Context::Shelf,
            _ => slot_input::Context::Menu,
        }
    }

    fn binding_of(&self, row: QuickRow) -> Option<Binding> {
        if let Some(g) = row.game_button() {
            return self.controls.game(g);
        }
        if let Some(s) = row.shortcut() {
            return self.shortcuts.get(s);
        }
        row.carousel_action().and_then(|a| self.carousel.get(a))
    }

    fn reset_page(&mut self, row: QuickRow) {
        self.reset_prompt = None;
        let (what, written) = if row.game_button().is_some() {
            self.controls = Controls::default();
            let Some(root) = &self.root else {
                return;
            };
            ("controls", write_controls(root, &self.controls))
        } else if row.shortcut().is_some() {
            self.shortcuts = ShortcutKeys::default();
            let Some(root) = &self.root else {
                return;
            };
            ("shortcuts", write_shortcuts(root, &self.shortcuts))
        } else {
            let fresh = CarouselKeys::default();
            for &a in Self::carousel_page(row) {
                self.carousel.set(a, fresh.get(a));
            }
            let Some(root) = &self.root else {
                return;
            };
            ("carousel", write_carousel(root, &self.carousel))
        };
        if let Err(e) = &written {
            eprintln!("slot: {what}: {e}");
        }
        self.card_writes.wrote(what, &written);
    }

    fn page_is_default(&self, row: QuickRow) -> bool {
        if row.game_button().is_some() {
            self.controls == Controls::default()
        } else if row.shortcut().is_some() {
            self.shortcuts == ShortcutKeys::default()
        } else {
            let fresh = CarouselKeys::default();
            Self::carousel_page(row)
                .iter()
                .all(|a| self.carousel.get(*a) == fresh.get(*a))
        }
    }

    fn carousel_page(row: QuickRow) -> &'static [slot_store::CarouselAction] {
        match row.page() == &QuickRow::COLLECTION_KEYS[..] {
            true => &slot_store::COLLECTION_ACTIONS,
            false => &slot_store::SHELF_ACTIONS,
        }
    }

    pub fn reset_prompt(&self) -> bool {
        self.reset_prompt.is_some()
    }

    fn reset_prompt_faces(&self, row: QuickRow) -> Vec<(TexId, u32, u32)> {
        let at = if row.game_button().is_some() {
            0
        } else if row.shortcut().is_some() {
            2
        } else {
            4
        };
        match self.reset_faces[..] {
            [_, _, _, _, _, _, cancel, reset] => {
                vec![
                    self.reset_faces[at],
                    self.reset_faces[at + 1],
                    cancel,
                    reset,
                ]
            }
            _ => Vec::new(),
        }
    }

    fn set_binding(&mut self, row: QuickRow, binding: Option<Binding>) {
        if let Some(g) = row.game_button() {
            self.controls.set_game(g, binding);
            if let Some(root) = &self.root {
                let written = write_controls(root, &self.controls);
                if let Err(e) = &written {
                    eprintln!("slot: controls: {e}");
                }
                self.card_writes.wrote("controls", &written);
            }
        } else if let Some(s) = row.shortcut() {
            self.shortcuts.set(s, binding);
            if let Some(root) = &self.root {
                let written = write_shortcuts(root, &self.shortcuts);
                if let Err(e) = &written {
                    eprintln!("slot: shortcuts: {e}");
                }
                self.card_writes.wrote("shortcuts", &written);
            }
        } else if let Some(a) = row.carousel_action() {
            self.carousel.set(a, binding);
            if let Some(root) = &self.root {
                let written = write_carousel(root, &self.carousel);
                if let Err(e) = &written {
                    eprintln!("slot: carousel: {e}");
                }
                self.card_writes.wrote("carousel", &written);
            }
        }
    }

    pub fn binding_texts(&self) -> Vec<String> {
        let mut texts: Vec<String> = QuickRow::ALL
            .iter()
            .filter(|r| r.binds())
            .map(|r| self.bound_text(*r))
            .collect();
        texts.push(t(RECORDING).to_string());
        texts.sort();
        texts.dedup();
        texts
    }

    pub fn has_binding_face(&self, text: &str) -> bool {
        self.binding_faces.contains_key(text)
    }

    pub fn add_binding_face(&mut self, text: String, faces: [(TexId, u32, u32); 2]) {
        self.binding_faces.insert(text, faces);
    }

    fn bound_faces(&self) -> Vec<Option<[(TexId, u32, u32); 2]>> {
        QuickRow::ALL
            .iter()
            .map(|r| {
                if !r.binds() {
                    return None;
                }
                let text = match self.capture_row() == Some(*r) {
                    true => t(RECORDING).to_string(),
                    false => self.bound_text(*r),
                };
                self.binding_faces.get(&text).copied()
            })
            .collect()
    }

    fn bound_text(&self, row: QuickRow) -> String {
        let text = Binding::text(self.binding_of(row));
        match self.clash(row) {
            Some(_) => format!("{CLASH_MARK}{text}"),
            None => text,
        }
    }

    /// The line just above the slot: while a button is being set, which buttons it takes;
    /// otherwise, slotPlus's help for the row.
    fn description(&self, row: QuickRow) -> Option<(TexId, u32, u32)> {
        let faces = self.quick_menu_faces.as_ref()?;
        if self.capture_row() == Some(row) {
            if row.shortcut().is_some() || row.carousel_action().is_some() {
                return Some(faces.descriptions[1]);
            } else if row.binds() {
                return Some(faces.descriptions[0]);
            }
        }
        // slotPlus: where X and Y are the game's own buttons, the turbo rows' help (presses A
        // over and over) would be wrong; they have none.
        if self.ws_buttons() && matches!(row, QuickRow::GameTurboA | QuickRow::GameTurboB) {
            return None;
        }
        faces.help.get(row.index()).copied()
    }

    pub fn carousel(&self) -> CarouselKeys {
        self.carousel
    }

    pub fn takes_from_the_game(&self, action: Action) -> bool {
        match action {
            // slotPlus: the press that picked a button's turbo is the shortcut's, not the game's.
            Action::GbaDown(btn) if self.turbo_swallow == Some(btn) => true,
            Action::GbaDown(btn) | Action::GbaUp(btn) => self.taken_buttons().contains(&btn),
            _ => false,
        }
    }

    fn set_picture(&mut self, mode: VideoMode) {
        if self.video_mode == mode {
            return;
        }
        self.video_mode = mode;
        let (Some(root), Phase::Playing { cart }) = (self.root.clone(), &self.phase) else {
            return;
        };
        let written = video_mode::write_video_mode(&root, cart, mode);
        if let Err(e) = &written {
            eprintln!("slot: video: could not write video_mode.txt: {e}");
        }
        self.card_writes.wrote("video_mode.txt", &written);
    }

    pub fn set_link_loaded(&mut self, serial: &'static str) {
        self.link_loaded = Some(serial);
    }

    pub fn link_mode(&self, stem: &str) -> (LinkKind, &'static str) {
        let Some((cart, auto)) = self.auto_link(stem) else {
            return (LinkKind::Cable, "auto");
        };
        let chosen = self
            .link_kind_once
            .or_else(|| self.link_choices.get(stem).copied())
            .unwrap_or(auto);
        (chosen, serial_option(chosen, auto, &cart.code, &cart.title))
    }

    pub fn link_active(&self) -> bool {
        self.link.is_some()
    }

    pub fn begin_link(&mut self, client_id: u16) {
        self.link = Some(LinkSession {
            client_id,
            lost_at: None,
        });
        self.sync_link_badge();
        if self.link_core.is_some() {
            self.joined_link = true;
            self.retire_switched_resume();
        }
    }

    fn retire_switched_resume(&mut self) {
        // slotPlus 3.3: armGBA's link too: the session plays on, and saves to, the core it
        // switched to.
        let switched = matches!(self.link_core, Some(Core::Gpsp | Core::Armgba));
        if !switched || self.link_core != Some(self.core) {
            return;
        }
        let (Some(root), Some(cart)) = (self.root.clone(), self.seated_cart()) else {
            return;
        };
        let (stem, platform) = (cart.stem.clone(), cart.platform);
        let own = slot_store::core_for_platform(&root, &stem, platform, self.gb_core());
        if own == self.core {
            return;
        }
        if let Some(h) = self.pending_save.take() {
            let _ = h.join();
        }
        let ring = StateRing::new(&root, platform, own, &stem);
        match ring.retire_resume(&format_stamp(self.wall_secs())) {
            Ok(Some(to)) => eprintln!(
                "slot: link: {} keeps its own save, moved the {} resume to {}",
                self.core.as_str(),
                own.as_str(),
                to.display()
            ),
            Ok(None) => {}
            Err(e) => eprintln!("slot: link: could not move the resume aside: {e}"),
        }
    }

    pub fn link_client_id(&self) -> Option<u16> {
        self.link.as_ref().map(|s| s.client_id)
    }

    fn turbo_off_moves_to_controls(&mut self, root: &Path) {
        self.controls.set_game(GameButton::TurboA, None);
        self.controls.set_game(GameButton::TurboB, None);
        let written = write_controls(root, &self.controls);
        self.card_writes.wrote("controls", &written);
        if let Err(e) = written {
            eprintln!("slot: turbo off: controls: {e}");
            return;
        }
        let written = write_slot_state(root, &self.disk_state());
        self.card_writes.wrote("state", &written);
        match written {
            Ok(()) => eprintln!("slot: turbo off moved to unbound Turbo A and Turbo B"),
            Err(e) => eprintln!("slot: turbo off: state: {e}"),
        }
    }

    /// slotPlus (GKD): the playing system's Play settings (Settings → Play → the system).
    fn playing_play(&self) -> slot_store::PlayPrefs {
        self.state.play_for(self.playing_platform())
    }

    /// slotPlus (GKD): the Play settings of the cart chosen on the shelf.
    fn selected_play(&self) -> slot_store::PlayPrefs {
        self.state
            .play_for(self.selected_cart().map_or(Platform::Gba, |c| c.platform))
    }

    pub fn may_rewind(&self) -> bool {
        self.playing_play().rewind && !self.link_active()
    }

    /// Whether rewind is recorded. Not for a DS game: its states are about
    /// 6 MB, and taking one as often as rewind does costs the 3D games the
    /// time they have to spare on the H700. Nor for PICO-8 (slotPlus 3.3):
    /// fake-08 saves the whole Lua heap, several frames' work for a big cart,
    /// so taking one every other frame held Forlorn Shores to about 35 fps.
    pub fn records_rewind(&self) -> bool {
        self.playing_play().rewind
            // slotPlus (GKD): nor the N64, whose states are 5.5 to 10 MB.
            && !matches!(
                self.playing_platform().hardware(),
                Platform::Nds | Platform::Pico8 | Platform::N64
            )
    }

    pub fn picture_rect(&self) -> [f32; 4] {
        let picture = video_mode::picture_of(self.platform, self.shown);
        let (w, h) = match self.portrait() {
            true => (picture.1, picture.0),
            false if self.platform.is_pokedaisy() => self.pokedaisy_frame(self.platform),
            false => picture,
        };
        let (sw, sh) = self.platform.source_size();
        let (sw, sh) = (sw as f32, sh as f32);
        let (x, y) = ((sw - w as f32) / 2.0, (sh - h as f32) / 2.0);
        [x / sw, y / sh, (x + w as f32) / sw, (y + h as f32) / sh]
    }

    pub fn may_load_state(&self) -> bool {
        !self.link_active()
    }

    pub fn may_fast_forward(&self) -> bool {
        #[cfg(feature = "nds")]
        if self.playing_platform() == Platform::Nds {
            return false;
        }
        self.playing_play().ff_speed != 0 && !self.link_active()
    }

    pub fn end_link(&mut self) {
        let live = self.link.is_some();
        self.ble_off();
        self.end_switch();
        self.join_target = None;
        self.link = None;
        self.link_player = None;
        self.sync_link_badge();
        self.radio_bye = Some(self.now() + RADIO_BYE_MS);
        if !live {
            self.radio_down();
        }
    }

    fn radio_down(&mut self) {
        if self.radio_bye.take().is_none() {
            return;
        }
        self.radio.ask(RadioJob::Down);
        self.radio.ask(RadioJob::Cool);
        if self.state.wifi_off {
            self.wifi_send(crate::wifi::Cmd::PowerOff);
        }
    }

    pub fn peer_lost(&mut self) {
        if matches!(self.game_menu, Some(GameMenu::Linked { .. })) {
            self.game_menu = None;
        }
        let now = self.now();
        if let Some(session) = &mut self.link {
            session.lost_at.get_or_insert(now);
        }
        self.sync_link_badge();
    }

    pub fn bios_mismatch(&mut self) {
        if !self.link_active() {
            return;
        }
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::BiosMismatch, self.now());
        self.unplug(role);
    }

    pub fn peer_ended(&mut self) {
        if !self.link_active() {
            return;
        }
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::PeerEnded, self.now());
        self.unplug(role);
    }

    pub fn link_badge(&self) -> LinkBadge {
        self.hud.link()
    }

    pub fn set_link_badge_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_link_faces(faces);
    }

    fn sync_link_badge(&mut self) {
        let badge = match &self.link {
            None => LinkBadge::Off,
            Some(s) => match (s.client_id == 0, s.lost_at.is_some()) {
                (true, false) => LinkBadge::Hosting,
                (false, false) => LinkBadge::Joined,
                (true, true) => LinkBadge::HostingLost,
                (false, true) => LinkBadge::JoinedLost,
            },
        };
        self.hud.set_link(badge);
    }

    pub fn take_sfx(&mut self) -> Option<Sfx> {
        self.sfx.take()
    }

    pub fn set_power(&mut self, mut power: Power) {
        power.set_backlight(self.state.brightness + 1);
        // slotPlus 3.4: the motor as strong as Rumble says.
        if power.rumble_levels() {
            power.set_rumble_level(self.state.rumble_level);
        }
        self.headphones = power.headphones();
        self.hud.set_headphones(self.headphones);
        let secs = power.now();
        if matches!(self.phase, Phase::SetClock { .. }) || secs < CLOCK_FLOOR {
            self.phase = clock_screen(secs, &self.state, self.has_saved(), false);
        }
        self.copy_card_log(&power);
        power.set_network_time(self.state.network_time);
        if let Some(result) = power.take_repair_result() {
            let toast = match result {
                RepairResult::Repaired | RepairResult::Clean => Toast::CardRepaired,
                RepairResult::Failed => Toast::CardRepairFailed,
            };
            self.hud.toast(toast, self.now());
        }
        self.power = Some(power);
        self.battery_at = self.now();
        self.charge_at = self.now();
        self.last_led = None;
    }

    fn copy_card_log(&self, power: &Power) {
        let (Some(log), Some(root)) = (power.card_log(), &self.root) else {
            return;
        };
        if let Err(e) = crate::card_log::copy_to_card(&log, root) {
            eprintln!("slot: card log: {e}");
        }
    }

    fn log_card(&self, alarm: bool) {
        let Some(power) = &self.power else {
            return;
        };
        let Some(log) = power.card_log() else {
            return;
        };
        let kernel = if alarm {
            power.card_kernel_lines()
        } else {
            Vec::new()
        };
        let write_error = self.card_writes.last_error();
        let entry = crate::card_log::entry(&crate::card_log::CardEvent {
            secs: power.now(),
            alarm,
            read_only: self.card_read_only,
            write_error: write_error.as_deref(),
            cart: self.seated(),
            kernel: &kernel,
        });
        if let Err(e) = crate::card_log::append(&log, &entry) {
            eprintln!("slot: card log: {e}");
        }
    }

    pub fn set_rumble(&mut self, strength: u16) {
        if let Some(power) = &mut self.power {
            power.set_rumble(strength);
        }
    }

    pub fn rumble_enabled(&self) -> bool {
        self.playing_play().rumble
    }

    /// slotPlus 3.4: whether Rumble has strengths to pick (BaseOS 1.6's pulsed motor).
    pub fn rumble_levels(&self) -> bool {
        self.power.as_ref().is_some_and(|p| p.rumble_levels())
    }

    pub fn set_left_stick(&mut self, present: bool) {
        self.left_stick = present;
    }

    /// slotPlus 3.4: whether BaseOS can set the panel's refresh rate here.
    pub fn set_panel_rate(&mut self, present: bool) {
        self.panel_rate = present;
    }

    /// slotPlus 3.4: Match Refresh Rate is on, and BaseOS can do it.
    pub fn matches_refresh(&self) -> bool {
        self.panel_rate && self.state.match_refresh
    }

    pub fn left_stick_dpad(&self) -> bool {
        self.left_stick && self.playing_play().left_stick_dpad && !self.stick_is_the_games()
    }

    pub fn ff_speed(&self) -> u8 {
        self.playing_play().ff_speed
    }

    pub fn ff_sound(&self) -> bool {
        self.playing_play().ff_sound
    }

    /// slotPlus (GKD): Settings → Play is a list of systems, each with its own settings.
    fn play_by_system(&self) -> bool {
        crate::baseos::is_gkd()
    }

    /// slotPlus (GKD): the system a Play page row acts on: the playing game's in a game, else
    /// the one whose page was opened from the shelf.
    fn page_system(&self) -> Platform {
        match self.phase {
            Phase::Playing { .. } => self.playing_platform(),
            _ => self.play_system.unwrap_or(Platform::Gba),
        }
    }

    /// slotPlus (GKD): the rows of a system's Play page that don't apply to it.
    fn play_page_hidden(&self, system: Platform, hidden: &mut Vec<QuickRow>) {
        // States too big to record often (see `records_rewind`).
        if matches!(system, Platform::Nds | Platform::Pico8 | Platform::N64) {
            hidden.push(QuickRow::SysRewind);
        }
        // The systems with carts that rumble: the Game Boy family's rumble carts, the
        // Pokémon mini's motor, the DS's and the N64's Rumble Paks.
        if !matches!(
            system,
            Platform::Gba
                | Platform::Gb
                | Platform::Gbc
                | Platform::Pm
                | Platform::PdGb
                | Platform::PdGbc
                | Platform::Nds
                | Platform::N64
        ) {
            hidden.push(QuickRow::SysRumble);
        }
        // The N64 takes the stick as its own.
        if !self.left_stick || system == Platform::N64 {
            hidden.push(QuickRow::SysLeftStick);
        }
        // A game keeps its core till it's out; a system with one core has nothing to pick.
        if matches!(self.phase, Phase::Playing { .. }) || self.system_core_choices(system).len() < 2
        {
            hidden.push(QuickRow::SysDefaultCore);
        }
        if system != Platform::N64 {
            hidden.push(QuickRow::N64Overclock);
            hidden.push(QuickRow::N64FrameSkip);
        }
    }

    /// slotPlus (GKD): the Play list: the systems with games on the card, or (elsewhere) the
    /// card-wide rows.
    fn play_list_hidden(&self, hidden: &mut Vec<QuickRow>) {
        if !self.play_by_system() {
            hidden.extend(&QuickRow::GAME[6..]);
            hidden.extend(QuickRow::PLAY_SYSTEM);
            return;
        }
        hidden.extend(&QuickRow::GAME[..6]);
        for row in &QuickRow::GAME[6..] {
            let has = row
                .play_system()
                .is_some_and(|system| self.carts().any(|c| c.platform == system));
            if !has {
                hidden.push(*row);
            }
        }
        self.play_page_hidden(self.page_system(), hidden);
    }

    /// slotPlus (GKD): changes a row on a system's Play page. Whether it was one.
    fn change_play(&mut self, row: QuickRow, right: bool) -> bool {
        let system = self.page_system();
        let mut p = self.state.play_for(system);
        match row {
            QuickRow::SysFastForward => {
                let to = ff_next_with(p.ff_speed, p.ff_sound, right);
                if to == (p.ff_speed, p.ff_sound) {
                    return true;
                }
                (p.ff_speed, p.ff_sound) = to;
            }
            QuickRow::SysRewind => p.rewind = !p.rewind,
            QuickRow::SysRumble => p.rumble = !p.rumble,
            QuickRow::SysLeftStick => p.left_stick_dpad = !p.left_stick_dpad,
            QuickRow::SysResume => {
                // Off, Insert, Power On, Both.
                let at = usize::from(p.resume_insert) + 2 * usize::from(p.resume_power_on);
                let to = if right { (at + 1) % 4 } else { (at + 3) % 4 };
                p.resume_insert = to & 1 != 0;
                p.resume_power_on = to & 2 != 0;
            }
            QuickRow::SysDefaultCore => {
                let choices = self.system_core_choices(system);
                let at = self.system_core(system);
                let n = choices.len();
                if let (Some(i), true) = (choices.iter().position(|c| *c == at), n > 1) {
                    let to = choices[if right { (i + 1) % n } else { (i + n - 1) % n }];
                    self.default_core_prompt = Some((system, to));
                }
                return true;
            }
            _ => return false,
        }
        self.state.set_play(system, p);
        self.persist();
        true
    }

    fn gba_shaders(&self) -> &'static [Shader] {
        let (w, h) = self.panel;
        if w > 0 && w * 2 == h * 3 {
            &Shader::GBA_3_2
        } else {
            &Shader::GBA
        }
    }

    fn gba_shader(&self) -> Shader {
        match self.gba_shaders().contains(&self.state.shader_gba) {
            true => self.state.shader_gba,
            false => Shader::Off,
        }
    }

    pub fn screen_shader(&self) -> Shader {
        match self.playing_platform() {
            Platform::Gba | Platform::Gbav => self.gba_shader(),
            #[cfg(feature = "nds")]
            Platform::Nds => Shader::Off,
            Platform::Gb => self.state.shader_gb,
            Platform::Gbc => self.state.shader_gbc,
            Platform::Ws => self.state.shader_ws,
            Platform::Lynx => self.state.shader_lynx,
            Platform::Gg => self.state.shader_gg,
            Platform::Ngp => self.state.shader_ngp,
            Platform::Tg16 => self.state.shader_tg16,
            Platform::Nds => self.state.shader_nds,
            Platform::Pm => self.state.shader_pm,
            // slotPlus 3.3: a PokeDaisy GBA game takes the GBA's shader while its frame is the
            // game's own 240x160 (PokeDaisy's gameplay canvas), never over its companion's
            // 360x240 or its quick menu's 480x320.
            Platform::PdGba if self.pokedaisy_frame(Platform::PdGba) == (240, 160) => {
                self.gba_shader()
            }
            // slotPlus 3.3: a PokeDaisy Game Boy game takes the Game Boy's LCD shaders while
            // PokeDaisy says the game is on screen.
            platform @ (Platform::PdGb | Platform::PdGbc) => self.pokedaisy_gb_shader(platform),
            // slotPlus: otherwise PokeDaisy's canvas holds its companion's text: no shader. Its DS
            // stage mixes the two screens with its own windows, so it has none either (3.4).
            Platform::PdGba | Platform::PdNds => Shader::Off,
            // slotPlus 3.3: PICO-8: Off or Shimmerless (and LCD from 3.4).
            Platform::Pico8 => self.state.shader_pico8,
            Platform::Nes => self.state.shader_nes,
            Platform::Snes => self.state.shader_snes,
            Platform::N64 => self.state.shader_n64,
            Platform::Sms => self.state.shader_sms,
            Platform::Md => self.state.shader_md,
            Platform::Sega32x => self.state.shader_32x,
        }
    }

    /// The shader drawn over the game: a DS game's wherever its main screen
    /// is drawn big enough for it, from 2x.
    pub fn drawn_shader(&self) -> Shader {
        match self.playing_platform() {
            // slotPlus 3.4: a Super Game Boy on a TV had no LCD to look like; only Shimmerless,
            // which smooths an uneven scale, stays.
            _ if self.sgb_bordered() && self.screen_shader() != Shader::Shimmerless => Shader::Off,
            Platform::Nds if !self.ds_view_shown().shaded() => Shader::Off,
            _ => self.screen_shader(),
        }
    }

    pub fn screen_effect(&self) -> slot_gfx::ScreenEffect {
        use slot_gfx::ScreenEffect;
        match self.drawn_shader() {
            Shader::Off => ScreenEffect::None,
            Shader::Lcd3x => ScreenEffect::lcd_for(self.panel),
            Shader::Grid => ScreenEffect::Grid,
            Shader::Dot => ScreenEffect::Dot,
            Shader::Simpletex => ScreenEffect::Simpletex,
            Shader::Shimmerless => ScreenEffect::Shimmerless,
            Shader::Transparent => ScreenEffect::Transparent,
            Shader::Scanlines => ScreenEffect::Scanlines,
            Shader::Crt => ScreenEffect::Crt,
            Shader::CurvedCrt => ScreenEffect::CurvedCrt,
        }
    }

    pub fn colour_correction(&self) -> bool {
        self.colour_correction_for(self.playing_platform())
    }

    /// A WonderSwan game is in the slot, so the In-Game controls page names
    /// the turbo rows after the X and Y buttons, which it uses for more than
    /// turbo.
    /// Whether the game's X and Y are buttons of its own, not Turbo A and B:
    /// a WonderSwan's, or a DS's; slotPlus (GKD): or an SNES's.
    pub fn ws_buttons(&self) -> bool {
        self.seated_cart().is_some_and(|c| {
            matches!(
                c.platform,
                Platform::Ws
                    | Platform::Nds
                    | Platform::Snes
                    | Platform::N64
                    // slotPlus (GKD): a six-button Genesis pad's X and Y.
                    | Platform::Md
                    | Platform::Sega32x
            )
        })
    }

    pub fn playing_platform(&self) -> Platform {
        self.seated_cart().map_or(self.platform, |c| c.platform)
    }

    pub fn colour_correction_for(&self, platform: Platform) -> bool {
        match platform {
            // slotPlus 3.3: PokeDaisy's GBA games follow the GBA's.
            Platform::Gba | Platform::Gbav | Platform::PdGba => self.state.colour_correction_gba,
            #[cfg(feature = "nds")]
            Platform::Nds => false,
            Platform::Gb => self.state.colour_correction_gb,
            Platform::Gbc => self.state.colour_correction_gbc,
            // None of these cores has colour correction.
            Platform::Ws
            | Platform::Lynx
            | Platform::Gg
            | Platform::Ngp
            | Platform::Tg16
            | Platform::Nds
            | Platform::Pm
            | Platform::Nes
            | Platform::Snes
            | Platform::N64
            | Platform::Sms
            | Platform::Md
            | Platform::Sega32x
            | Platform::Pico8 => false,
            // slotPlus 3.3: PokeDaisy's Game Boy games follow the Game Boy's and the Color's.
            Platform::PdGb => self.state.colour_correction_gb,
            Platform::PdGbc => self.state.colour_correction_gbc,
            // slotPlus 3.4: DSperate has no colour correction option.
            Platform::PdNds => false,
        }
    }

    pub fn blending_for(&self, platform: Platform) -> Blending {
        match platform {
            Platform::Gba | Platform::Gbav => self.state.blending_gba,
            #[cfg(feature = "nds")]
            Platform::Nds => Blending::Off,
            Platform::Gb => self.state.blending_gb,
            Platform::Gbc => self.state.blending_gbc,
            // No frame blending on slotPlus's other systems' cores.
            _ => Blending::Off,
        }
    }

    pub fn blending_in_play(&self) -> Blending {
        self.blending_for(self.playing_platform())
    }

    pub fn frame_blend(&self) -> slot_gfx::FrameBlend {
        match self.blending_in_play() {
            Blending::Off => slot_gfx::FrameBlend::Off,
            Blending::Mix => slot_gfx::FrameBlend::Mix,
            Blending::Ghosting => slot_gfx::FrameBlend::Ghosting,
        }
    }

    pub fn lcd(&self) -> slot_gfx::Lcd {
        match self.playing_platform().hardware() {
            Platform::Gb => slot_gfx::Lcd::Dmg,
            Platform::Gbc => slot_gfx::Lcd::Gbc,
            _ => slot_gfx::Lcd::Gba,
        }
    }

    pub fn light(&self) -> bool {
        self.state.appearance.light()
    }

    pub fn status_ink(&self) -> [u8; 3] {
        match self.phase {
            Phase::Playing { .. } | Phase::Polaroids { .. } => footer_ink(false),
            _ => footer_ink(self.band_light()),
        }
    }

    pub fn powering_off(&self) -> bool {
        self.powering_off
    }

    pub fn ready_to_power_off(&self) -> bool {
        self.powering_off && self.server.is_none() && self.now() >= self.act_at
    }

    pub fn ready_to_repair(&self) -> bool {
        self.repairing && self.now() >= self.act_at
    }

    pub fn repair_offered(&self) -> bool {
        !self.kid_locked() && self.repair_possible() && self.charged_to_repair()
    }

    fn repair_possible(&self) -> bool {
        self.card_read_only
            && !self.repair_prompt
            && !self.shutting_down()
            && matches!(self.phase, Phase::Shelf | Phase::Playing { .. })
    }

    fn charged_to_repair(&self) -> bool {
        self.battery.is_none_or(|b| {
            b.percent >= REPAIR_BATTERY_MIN || matches!(b.charge, Charge::Charging | Charge::Full)
        })
    }

    pub fn repair_prompt(&self) -> bool {
        self.repair_prompt
    }

    pub fn repair(&mut self) {
        self.settle_saves();
        if let Some(power) = &mut self.power {
            power.repair_card();
        }
    }

    pub fn ready_to_restart(&self) -> bool {
        self.restarting && self.now() >= self.act_at
    }

    pub fn shutting_down(&self) -> bool {
        self.powering_off || self.restarting || self.repairing
    }

    pub fn restarting(&self) -> bool {
        self.restarting
    }

    pub fn relaunching(&self) -> bool {
        self.relaunching
    }

    /// slotPlus 3.3: the PICO-8 cart all the way into the slot when it plays on the player's
    /// own PICO-8, which slot then steps aside for: its file.
    pub fn native_pico8_seated(&self) -> Option<PathBuf> {
        let cart = self.seated_cart()?;
        let root = self.root.as_deref()?;
        let seated = matches!(self.phase, Phase::Inserting { t, .. } if t >= INSERT_S);
        let native = cart.platform == Platform::Pico8
            && !slot_store::pico8::is_splore(cart)
            && slot_store::core_for_platform(root, &cart.stem, cart.platform, self.state.gb_core)
                == Core::Pico8;
        (seated && native).then(|| cart.rom.clone())
    }

    /// slotPlus 3.3: whether Splore is all the way into the slot, so slot can step aside for
    /// the player's own PICO-8.
    pub fn splore_seated(&self) -> bool {
        matches!(self.phase, Phase::Inserting { t, .. } if t >= INSERT_S)
            && self.seated_cart().is_some_and(slot_store::pico8::is_splore)
    }

    /// slotPlus 3.3: whether slot can step aside for Splore now: it's all the way in, and Wi-Fi
    /// is up, or won't come (switched off, nothing saved), or hasn't in `SPLORE_WIFI_WAIT_MS`.
    /// Slot leaves Wi-Fi as it is when it steps aside, and PICO-8 can't bring it up itself.
    pub fn splore_ready(&mut self) -> bool {
        if !self.splore_seated() {
            self.splore_since = None;
            return false;
        }
        let now = self.now();
        let since = *self.splore_since.get_or_insert(now);
        self.wifi_up() || !self.wifi_wanted() || now.saturating_sub(since) >= SPLORE_WIFI_WAIT_MS
    }

    /// slotPlus 3.3: step aside for another program. The cart stays in the slot on screen, all
    /// the way in, under the box saying what loads, but is saved as out, so slot comes back to
    /// the shelf afterwards rather than starting the program again.
    pub fn begin_hand_off(&mut self, to: HandOff) {
        eprintln!("slot: handing off to {to:?} (wifi up: {})", self.wifi_up());
        self.splore_since = None;
        let stem = self.seated_cart().map(|c| c.stem.clone());
        if let (Some(root), Some(stem)) = (&self.root, stem) {
            slot_store::pico8::mark_started(root, self.unix_now(), &stem);
        }
        self.state.cart = None;
        self.state.cart_platform = None;
        self.persist();
        self.hand_off = Some(to);
    }

    pub fn take_hand_off(&mut self) -> Option<HandOff> {
        self.hand_off.take()
    }

    /// slotPlus 3.3: whether slot is about to step aside (the box saying so is on screen).
    pub fn hand_off_pending(&self) -> bool {
        self.hand_off.is_some()
    }

    /// slotPlus 3.3: PICO-8 takes a few seconds to start and the screen keeps slot's last
    /// picture meanwhile, so that picture is the cart all the way in, dimmed, under a box saying
    /// what loads.
    fn draw_hand_off(&self, out: &mut Vec<Draw>) {
        let text = match &self.hand_off {
            // PICO-8's own lettering, which has only these letters: stays in English.
            Some(HandOff::Splore { .. }) => "Loading Splore...",
            Some(HandOff::Cart { .. }) => "Loading PICO-8...",
            None => return,
        };
        self.draw_dim_at(1.0, out);
        slot_ui::loading_box::draw(self.canvas(), text, out);
    }

    pub fn restart(&mut self) {
        self.settle_saves();
        self.drop_ble();
        if let Some(power) = &mut self.power {
            power.restart();
        }
    }

    pub fn core_picker(&self) -> Option<Core> {
        self.core_picker.and_then(|p| match p.seat() {
            Seat::Core(core) => Some(core),
            Seat::Splore(_) => None,
        })
    }

    /// slotPlus 3.3: where the chip sits on the Splore cart's board, while it is open.
    pub fn splore_picker(&self) -> Option<slot_store::pico8::SploreScreen> {
        self.core_picker.and_then(|p| match p.seat() {
            Seat::Splore(screen) => Some(screen),
            Seat::Core(_) => None,
        })
    }

    /// slotPlus 3.3: how Splore draws PICO-8's screen.
    pub fn splore_fill(&self) -> bool {
        self.state.splore_fill
    }

    pub fn core_picker_chip(&self) -> Option<Chip<Seat>> {
        self.core_picker.map(|p| p.chip(self.now()))
    }

    pub fn game_menu_open(&self) -> bool {
        self.game_menu.is_some()
    }

    pub fn game_menu(&self) -> Option<GameMenu> {
        self.game_menu
    }

    pub fn take_link_transport(&mut self) -> Option<(u16, Box<dyn LinkChannel>)> {
        self.link_transport.take()
    }

    pub fn take_link_reload(&mut self) -> Option<(String, &'static str)> {
        self.link_reload.take()
    }

    pub fn link_player(&self) -> Option<u8> {
        self.link_player
    }

    pub fn take_colour_correction(&mut self) -> Option<bool> {
        self.colour_pending.take()
    }

    pub fn sunlight(&self) -> Option<u8> {
        if self.core != Core::Mgba
            || self.seated_cart().is_none()
            || self.playing_platform() != Platform::Gba
        {
            return None;
        }
        // slotPlus Core: the solar sensor stays in full sun.
        if crate::edition::is_core() {
            return Some(SUNLIGHT_MAX);
        }
        Some(
            self.sunlight_manual
                .unwrap_or_else(|| crate::core::sunlight_at(self.wall_secs())),
        )
    }

    fn step_sunlight(&mut self, brighter: bool) {
        if self.seated_cart().is_none() || self.playing_platform() != Platform::Gba {
            return;
        }
        let Some(now) = self.sunlight() else {
            self.hud.toast(Toast::NeedsMgba, self.now());
            return;
        };
        let to = match brighter {
            true => up(now, 1, SUNLIGHT_MAX),
            false => now.saturating_sub(1),
        };
        self.sunlight_manual = Some(to);
        self.hud.show(HudKind::Sunlight, to, false, self.now());
    }

    pub fn gb_colors(&self) -> GbColors {
        self.state.gb_colors()
    }

    pub fn card_read(
        &self,
        what: &str,
        read: std::io::Result<Option<Vec<u8>>>,
    ) -> Option<Option<Vec<u8>>> {
        match read {
            Ok(bytes) => Some(bytes),
            Err(e) => {
                eprintln!("slot: {what} read: {e}");
                self.card_writes.failed(what, &e);
                None
            }
        }
    }

    pub fn set_resume_unread(&mut self, unread: bool) {
        self.resume_unread = unread;
    }

    pub fn set_palette_live(&mut self, live: bool) {
        self.palette_live = live;
        self.palette_started_coloured = crate::core::armgba_colours_it(self.state.gb_colors());
        self.set_palette_takes_sgb(false);
    }

    /// slotPlus 3.3: whether the game in play can run on mGBA's Super Game Boy
    /// (`core::takes_sgb`); it did if the palette is the Super Game Boy.
    pub fn set_palette_takes_sgb(&mut self, takes: bool) {
        self.palette_takes_sgb = takes;
        self.palette_started_sgb = takes && self.state.gb_colors() == GbColors::Sgb;
    }

    pub fn palette_live(&self) -> bool {
        self.palette_live
    }

    pub fn take_gb_colors(&mut self) -> Option<GbColors> {
        self.palette_pending.take()
    }

    pub fn core(&self) -> Core {
        self.core
    }

    pub fn set_join_target(&mut self, ap: Option<HostAp>) {
        self.join_target = ap;
    }

    pub fn join_target(&self) -> Option<HostAp> {
        self.join_target
    }

    pub fn joining_early(&self) -> Option<HostAp> {
        self.prejoin.as_ref().map(|p| p.ap)
    }

    pub fn set_ble(&mut self, ble: Box<dyn Ble>) {
        self.ble = ble;
        self.ble_on = false;
        self.ble_warm = false;
        self.ble_warm_at = None;
        self.kid_listening = false;
    }

    pub fn set_link_spawn(&mut self, spawn: LinkSpawn) {
        self.link_spawn = spawn;
    }

    fn start_role(&mut self, role: LinkRow, since: Millis) {
        match role {
            LinkRow::Host => {
                eprintln!(
                    "slot: invite: host radio asked at {:.0} ms",
                    crate::boot_time::ms()
                );
                self.radio_down();
                let starter = (self.link_spawn)(RadioRole::Host, link_port(), false);
                self.start_link_from(starter, role.client_id(), since);
                if self.starting.is_some() {
                    self.learn_game();
                    self.ble.set(BleWant::Ready);
                    self.ble_on = true;
                }
            }
            LinkRow::Join => self.listen_for_host(since),
        }
    }

    fn listen_for_host(&mut self, since: Millis) {
        if self.art_busy() {
            return self.refuse();
        }
        self.learn_game();
        self.join_target = None;
        self.ble.set(BleWant::Listen);
        self.ble_on = true;
        self.join_wait = Some(self.now());
        self.game_menu = Some(GameMenu::Working {
            role: LinkRow::Join,
            step: LinkStep::Waiting,
            since,
        });
    }

    pub fn link_core(&self) -> Option<Core> {
        self.link_core
    }

    fn join_host(&mut self, heard: Heard) {
        let ap = HostAp {
            freq_mhz: heard.advert.freq_mhz,
            bssid: heard.advert.bssid,
        };
        self.ble_off();
        self.join_target = Some(ap);
        self.link_core = Some(heard.advert.core);
        self.link_kind_once = Some(heard.advert.kind);
        self.link_hardware = heard.advert.kind;
        if self.seated().is_none() {
            if heard.advert.core == Core::Mgba {
                self.link_player = Some(LinkRow::Join.client_id() as u8);
            }
            self.join_later = Some(heard);
            return;
        }
        self.pick_link_for(LinkRow::Join, Some(ap));
    }

    fn start_join(&mut self, ap: HostAp, since: Millis) {
        let starter = match self.prejoin.take() {
            Some(Prejoin {
                starter: Some(starter),
                ap: early,
                ..
            }) if early == ap => {
                eprintln!(
                    "slot: invite: join released at {:.0} ms",
                    crate::boot_time::ms()
                );
                starter.go();
                starter
            }
            Some(mut p) if p.ap == ap => {
                eprintln!(
                    "slot: invite: join waits for home Wi-Fi to let go at {:.0} ms",
                    crate::boot_time::ms()
                );
                p.go_since = Some(since);
                self.prejoin = Some(p);
                self.game_menu = Some(GameMenu::Working {
                    role: LinkRow::Join,
                    step: LinkStep::Radio,
                    since,
                });
                self.ble_off();
                return;
            }
            _ => {
                self.radio_down();
                (self.link_spawn)(RadioRole::Join(ap), link_port(), false)
            }
        };
        self.start_link_from(starter, LinkRow::Join.client_id(), since);
        self.ble_off();
        if self.starting.is_none() {
            self.close_game_menu();
        }
    }

    fn end_switch(&mut self) {
        let core = self.link_core.take();
        let kind = self.link_kind_once.take();
        self.join_later = None;
        if core.is_some() || kind.is_some() {
            self.switch_back = true;
        }
    }

    fn drop_pending_switch(&mut self) {
        self.join_later = None;
        self.link_core = None;
        self.link_kind_once = None;
        self.link_player = None;
        self.join_target = None;
        self.switch_back = false;
        self.joined_link = false;
        if matches!(self.phase, Phase::Ejecting { .. }) {
            return;
        }
        if let Some(seat) = self.invite_return.take() {
            self.sit(seat);
        }
    }

    fn settle_switch(&mut self) {
        if self.join_later.is_some() && !matches!(self.phase, Phase::Inserting { .. }) {
            self.drop_pending_switch();
        }
        let busy = self.link_active()
            || self.starting.is_some()
            || self.reload.is_some()
            || self.link_reload.is_some()
            || self.game_menu.is_some()
            || self.join_later.is_some();
        if busy {
            return;
        }
        let joined = std::mem::take(&mut self.joined_link);
        self.end_switch();
        if !std::mem::take(&mut self.switch_back) {
            return;
        }
        if self.seated().is_none() {
            self.link_player = None;
            return;
        }
        let (Some(root), Some(cart)) = (self.root.clone(), self.seated_cart()) else {
            return;
        };
        let (stem, platform) = (cart.stem.clone(), cart.platform);
        let own = slot_store::core_for_platform(&root, &stem, platform, self.gb_core());
        let (_, serial) = self.link_mode(&stem);
        let moved = own != self.core
            || (own == Core::Gpsp && self.link_loaded.is_some_and(|loaded| loaded != serial))
            || (own == Core::Armgba && self.link_loaded.is_some_and(|l| l.starts_with("armgba_")))
            || (joined && self.core == Core::Mgba);
        if moved {
            self.link_player = None;
            self.link_reload = Some((stem, serial));
            self.reloading_back = true;
        }
    }

    fn invite_seat(&self, stem: &str, platform: Platform) -> Option<crate::editing::Seat> {
        let holds = |at: usize| {
            self.shelves[at]
                .1
                .carts
                .iter()
                .position(|c| c.stem == stem && c.platform.hardware() == platform)
                .map(|index| crate::editing::Seat { shelf: at, index })
        };
        std::iter::once(self.shelf_at)
            .chain(0..self.shelves.len())
            .find_map(holds)
    }

    fn drop_ble(&mut self) {
        self.ble_off();
        self.ble = Box::new(crate::ble::NoBle);
    }

    fn ble_off(&mut self) {
        self.session = None;
        self.hosted = None;
        self.join_wait = None;
        if std::mem::take(&mut self.ble_on) {
            self.ble.set(self.ble_rest());
        }
    }

    fn ble_rest(&self) -> BleWant {
        if self.ble_warm {
            BleWant::Ready
        } else {
            BleWant::Off
        }
    }

    fn keep_ble_warm(&mut self) {
        if self.shutting_down() || matches!(self.phase, Phase::Doze { .. }) {
            self.ble_warm_at = None;
            if std::mem::take(&mut self.ble_warm) && !self.ble_on {
                self.ble.set(BleWant::Off);
            }
            return;
        }
        if self.ble_warm || !matches!(self.phase, Phase::Shelf | Phase::Playing { .. }) {
            return;
        }
        let at = *self.ble_warm_at.get_or_insert(self.now() + BLE_WARM_MS);
        if self.now() >= at {
            self.ble_warm = true;
            if !self.ble_on {
                self.ble.set(BleWant::Ready);
            }
        }
    }

    fn learn_game(&mut self) {
        let (Some(root), Some(cart)) = (self.root.clone(), self.seated_cart()) else {
            return;
        };
        if self.facts.as_ref().is_some_and(|f| f.rom == cart.rom) {
            return;
        }
        let (rom, platform) = (cart.rom.clone(), cart.platform);
        let path = rom.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let known = match crate::art::rom::cached_crc(&root, &path) {
                Ok(crc) => Some((
                    crc,
                    [Core::Mgba, Core::Gpsp, Core::Gambatte]
                        .into_iter()
                        .map(|c| (c, crate::root::bios_crc(&root, platform, c)))
                        .collect(),
                )),
                Err(e) => {
                    eprintln!("slot: invite: could not hash {}: {e}", path.display());
                    None
                }
            };
            let _ = tx.send(known);
        });
        self.facts = Some(GameFacts {
            rom,
            rx,
            known: None,
        });
    }

    fn game_known(&self) -> Option<&GameKnown> {
        let cart = self.seated_cart()?;
        self.facts
            .as_ref()
            .filter(|f| f.rom == cart.rom)?
            .known
            .as_ref()
    }

    fn local_advert(&self, ap: HostAp) -> Option<Advert> {
        let cart = self.seated_cart()?;
        let (crc, bios) = self.game_known()?;
        // slotPlus 3.3: on armGBA a Pokémon game invites its whole generation, and no BIOS
        // needs to match.
        let family = Family::of(cart.platform, &cart.code, &cart.title)
            .filter(|_| self.core == Core::Armgba);
        Some(Advert {
            session: self.session?,
            game_crc: family.map_or(*crc, Family::tag),
            core: self.core,
            bios_crc: match self.core {
                Core::Armgba => 0,
                core => bios_of(bios, core),
            },
            kind: self.link_mode(&cart.stem).0,
            freq_mhz: ap.freq_mhz,
            bssid: ap.bssid,
            platform: cart.platform.hardware(),
        })
    }

    fn advertise(&mut self) {
        let Some(ap) = self.hosted else {
            return;
        };
        let Some(advert) = self.local_advert(ap) else {
            return;
        };
        self.hosted = None;
        let nickname = self.nickname();
        eprintln!(
            "slot: invite: host advert {:04x} sent to the driver at {:.0} ms, nickname {nickname:?}",
            advert.session,
            crate::boot_time::ms()
        );
        self.ble.set(BleWant::Advertise {
            advert: crate::invite::encode(&advert),
            scan: crate::invite::scan_response(&nickname),
        });
        self.ble_on = true;
    }

    fn matching_host(&self, now: Millis) -> Option<Heard> {
        let cart = self.seated_cart()?;
        let (crc, bios) = self.game_known()?;
        let (family, wireless) = self.seated_link_family();
        let spot = Spot::Playing {
            platform: cart.platform.hardware(),
            crc: *crc,
            family,
            wireless,
        };
        let ignored = std::collections::HashSet::new();
        best_host(
            &self.heard,
            |a| worth_a_look(a, &spot, &ignored, bios_of(bios, a.core)),
            now,
        )
        .cloned()
    }

    fn poll_ble(&mut self) {
        let clock = crate::ble::clock();
        for mut heard in self.ble.heard() {
            let session = heard.advert.session;
            match self.heard.get(&session) {
                Some(old) if heard.nickname.is_none() => heard.nickname = old.nickname.clone(),
                Some(_) => {}
                None => eprintln!(
                    "slot: invite: heard session {session:04x} at {:.0} ms, {}",
                    crate::boot_time::ms(),
                    match &heard.nickname {
                        Some(name) => format!("nickname {name:?}"),
                        None => "no nickname yet".to_string(),
                    }
                ),
            }
            self.first_heard.entry(session).or_insert(heard.at);
            self.heard.insert(session, heard);
        }
        self.heard
            .retain(|_, h| clock.saturating_sub(h.at) <= crate::invite::FRESH_MS);
        let heard = &self.heard;
        self.first_heard.retain(|s, _| heard.contains_key(s));
        if let Some(facts) = &mut self.facts {
            if facts.known.is_none() {
                if let Ok(Some(known)) = facts.rx.try_recv() {
                    facts.known = Some(known);
                }
            }
        }
        self.advertise();
        let Some(waited) = self.join_wait else {
            return;
        };
        if let Some(heard) = self.matching_host(clock) {
            return self.join_host(heard);
        }
        if self.now().saturating_sub(waited) >= crate::link_net::HOST_BOUND.as_millis() as Millis {
            self.ble_off();
            let (role, worked) = self.working_role(LinkRow::Join.client_id());
            self.game_menu = Some(GameMenu::Failed {
                role,
                fail: LinkFail::NobodyCame,
                worked,
                since: self.now(),
            });
        }
    }

    pub fn invite_card(&self) -> Option<&InviteCard> {
        self.invite.as_ref()
    }

    pub fn set_invite_faces(&mut self, faces: InviteFaces) {
        self.invite_faces = Some(faces);
    }

    fn kid_listens(&self) -> bool {
        self.kid_locked()
            && matches!(self.phase, Phase::Shelf | Phase::Playing { .. })
            && !self.link_active()
            && self.starting.is_none()
            && self.game_menu.is_none()
            && !self.shutting_down()
            && !self.relaunching()
    }

    fn poll_invites(&mut self) {
        if !self.kid_locked() || self.shutting_down() || self.relaunching() {
            self.invite = None;
        }
        let listen = self.kid_listens();
        if listen && !(self.ble_on && self.kid_listening) {
            self.ble.set(BleWant::Listen);
            self.ble_on = true;
            self.kid_listening = true;
        } else if !listen && self.kid_listening {
            self.kid_listening = false;
            self.ble_off();
        }
        if let Some(card) = &mut self.invite {
            match self.heard.get(&card.session()) {
                None => self.invite = None,
                Some(h) if h.nickname.is_some() && h.nickname != card.heard.nickname => {
                    eprintln!(
                        "slot: invite: card nickname {:?} arrived at {:.0} ms",
                        h.nickname.as_deref().unwrap_or_default(),
                        crate::boot_time::ms()
                    );
                    card.heard.nickname = h.nickname.clone();
                }
                Some(_) => {}
            }
        }
        if !listen {
            return;
        }
        self.learn_bios();
        self.take_found();
        if self.invite.is_some() {
            return;
        }
        match self.phase {
            Phase::Playing { .. } => self.invite_in_game(),
            Phase::Shelf => self.invite_on_shelf(),
            _ => {}
        }
    }

    fn learn_bios(&mut self) {
        if let Some(bios) = &mut self.kid_bios {
            if bios.known.is_none() {
                if let Ok(list) = bios.rx.try_recv() {
                    bios.known = Some(list);
                }
            }
            return;
        }
        let Some(root) = self.root.clone() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut list = Vec::new();
            for platform in [Platform::Gba, Platform::Gb, Platform::Gbc] {
                for core in [Core::Mgba, Core::Gpsp, Core::Gambatte] {
                    list.push((platform, core, crate::root::bios_crc(&root, platform, core)));
                }
            }
            let _ = tx.send(list);
        });
        self.kid_bios = Some(KidBios { rx, known: None });
    }

    fn kid_bios_of(&self, platform: Platform, core: Core) -> Option<u32> {
        self.kid_bios
            .as_ref()?
            .known
            .as_ref()?
            .iter()
            .find(|(p, c, _)| *p == platform && *c == core)
            .map(|(_, _, crc)| *crc)
    }

    fn named_or_waited(&self, heard: &Heard, clock: Millis) -> bool {
        if heard.nickname.is_some() {
            return true;
        }
        match self.first_heard.get(&heard.advert.session) {
            Some(at) => clock.saturating_sub(*at) >= crate::invite::NAME_WAIT_MS,
            None => true,
        }
    }

    fn open_invite(&mut self, heard: Heard, stem: String) {
        let title = slot_ui::clean_label(&stem);
        self.shelf_mut().release_hold();
        self.play_held = None;
        eprintln!(
            "slot: invite: card opened for session {:04x} at {:.0} ms, {} ms after first heard, {}",
            heard.advert.session,
            crate::boot_time::ms(),
            self.first_heard
                .get(&heard.advert.session)
                .map_or(0, |at| crate::ble::clock().saturating_sub(*at)),
            match &heard.nickname {
                Some(name) => format!("nickname {name:?}"),
                None => "no nickname, showing the fallback".to_string(),
            }
        );
        let (session, ap) = (
            heard.advert.session,
            HostAp {
                freq_mhz: heard.advert.freq_mhz,
                bssid: heard.advert.bssid,
            },
        );
        self.invite = Some(InviteCard {
            heard,
            stem,
            title,
            shown_at: self.now(),
        });
        self.start_prejoin(session, ap);
    }

    fn start_prejoin(&mut self, session: u16, ap: HostAp) {
        if self.art_busy() {
            return;
        }
        self.drop_prejoin();
        self.radio_down();
        self.stop_romm();
        self.release_radio();
        self.prejoin = Some(Prejoin {
            session,
            ap,
            starter: None,
            accepted_at: None,
            go_since: None,
        });
        self.spawn_prejoin();
    }

    fn spawn_prejoin(&mut self) {
        let quiet = match &self.wifi {
            Some((w, _, _)) => !w.busy() && !w.snapshot().held,
            None => true,
        };
        let Some(p) = self.prejoin.as_mut().filter(|p| p.starter.is_none()) else {
            return;
        };
        if !quiet {
            return;
        }
        let (ap, go_since) = (p.ap, p.go_since);
        eprintln!(
            "slot: invite: joining the hotspot early at {:.0} ms",
            crate::boot_time::ms()
        );
        let held = go_since.is_none();
        let starter = (self.link_spawn)(RadioRole::Join(ap), link_port(), held);
        match go_since {
            None => p.starter = Some(starter),
            Some(since) => {
                self.prejoin = None;
                self.start_link_from(starter, LinkRow::Join.client_id(), since);
                if self.starting.is_none() {
                    self.close_game_menu();
                }
            }
        }
    }

    fn drop_prejoin(&mut self) {
        if self.prejoin.take().is_some() && !self.link_active() && self.starting.is_none() {
            self.radio.ask(RadioJob::Cool);
        }
    }

    fn sync_prejoin(&mut self) {
        let Some(p) = &self.prejoin else {
            return;
        };
        let carded = self
            .invite
            .as_ref()
            .is_some_and(|c| c.session() == p.session);
        let pending = p.accepted_at.is_some_and(|at| {
            self.now().saturating_sub(at) < crate::link_net::HOST_BOUND.as_millis() as Millis
        });
        let away = self.shutting_down() || matches!(self.phase, Phase::Doze { .. });
        if away || !(carded || pending) {
            return self.drop_prejoin();
        }
        self.spawn_prejoin();
    }

    fn invite_in_game(&mut self) {
        self.learn_game();
        let Some(cart) = self.seated_cart() else {
            return;
        };
        let stem = cart.stem.clone();
        let platform = cart.platform.hardware();
        let Some((crc, bios)) = self.game_known() else {
            return;
        };
        let (family, wireless) = self.seated_link_family();
        let spot = Spot::Playing {
            platform,
            crc: *crc,
            family,
            wireless,
        };
        let found = best_host(
            &self.heard,
            |a| worth_a_look(a, &spot, &self.ignored, bios_of(bios, a.core)),
            crate::ble::clock(),
        )
        .cloned();
        if let Some(heard) = found {
            if self.named_or_waited(&heard, crate::ble::clock()) {
                self.open_invite(heard, stem);
            }
        }
    }

    fn invite_on_shelf(&mut self) {
        let clock = crate::ble::clock();
        let mut fresh: Vec<&Heard> = self
            .heard
            .values()
            .filter(|h| clock.saturating_sub(h.at) <= crate::invite::FRESH_MS)
            .filter(|h| {
                let bios = match h.advert.core {
                    Core::Armgba => Some(0),
                    core => self.kid_bios_of(h.advert.platform, core),
                };
                bios.is_some_and(|bios| worth_a_look(&h.advert, &Spot::Shelf, &self.ignored, bios))
            })
            .collect();
        fresh.sort_by_key(|h| std::cmp::Reverse(h.rssi));
        let (mut ask, mut found) = (None, None);
        for heard in fresh {
            match self.looked.get(&heard.advert.session) {
                Some(Some(stem)) => {
                    found = Some((heard.clone(), stem.clone()));
                    break;
                }
                Some(None) => {}
                None if ask.is_none() => ask = Some(heard.advert),
                None => {}
            }
        }
        if let Some((heard, stem)) = found {
            if self.named_or_waited(&heard, clock) {
                self.open_invite(heard, stem);
            }
            return;
        }
        if let (Some(advert), None) = (ask, self.finding) {
            self.ask_finder(advert);
        }
    }

    fn ask_finder(&mut self, advert: Advert) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let finder = self
            .finder
            .get_or_insert_with(|| crate::invite_find::GameFinder::spawn(root));
        finder.ask_for(advert.platform, advert.game_crc, advert.kind);
        eprintln!(
            "slot: invite: finder asked for {:08x} at {:.0} ms",
            advert.game_crc,
            crate::boot_time::ms()
        );
        self.finding = Some((advert.session, advert.game_crc));
    }

    fn take_found(&mut self) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        while let Some((crc, stem)) = finder.answer() {
            if let Some((session, asked)) = self.finding {
                if asked == crc {
                    self.finding = None;
                    self.looked.insert(session, stem);
                }
            }
        }
    }

    fn invite_input(&mut self, action: Action) {
        match action {
            Action::GbaDown(Btn::B) => {
                if let Some(card) = self.invite.take() {
                    self.ignored.insert(card.session());
                }
            }
            Action::GbaDown(Btn::A) => self.accept_invite(),
            Action::VolumeUp | Action::VolumeDown | Action::MuteToggle => {
                self.adjust(action);
            }
            _ => {}
        }
    }

    fn accept_invite(&mut self) {
        let Some(card) = self.invite.take() else {
            return;
        };
        eprintln!(
            "slot: invite: card accepted at {:.0} ms",
            crate::boot_time::ms()
        );
        self.ignored.insert(card.session());
        let now = self.now();
        if let Some(p) = self
            .prejoin
            .as_mut()
            .filter(|p| p.session == card.session())
        {
            p.accepted_at = Some(now);
        }
        if self.seated().is_some() {
            self.flush_resume();
        } else if self.on_shelf() {
            let Some(seat) = self.invite_seat(&card.stem, card.heard.advert.platform) else {
                return;
            };
            self.invite_return = Some(self.here());
            self.sit(seat);
            self.insert(false);
        }
        self.join_host(card.heard);
    }

    pub fn link_reload_done(&mut self) {
        self.reloading_back = false;
        let Some(reload) = self.reload.take() else {
            return;
        };
        if reload.fallback && reload.join.is_some() {
            let worked = self.working_role(LinkRow::Join.client_id()).1;
            self.game_menu = Some(GameMenu::Failed {
                role: LinkRow::Join,
                fail: LinkFail::NobodyCame,
                worked,
                since: self.now(),
            });
            return;
        }
        if reload.fallback {
            self.link_choices.insert(reload.stem, reload.from);
            self.close_game_menu();
            return self.refuse();
        }
        if reload.cancelled {
            return self.close_game_menu();
        }
        let since = match self.game_menu {
            Some(GameMenu::Working { since, .. }) => since,
            _ => self.now(),
        };
        self.begin_role(reload.role, reload.join, since);
    }

    pub fn link_reload_failed(&mut self) {
        let Some(mut reload) = self.reload.take() else {
            if std::mem::take(&mut self.reloading_back) {
                self.refuse_seated();
            }
            return;
        };
        if !reload.fallback {
            if reload.join.is_some() {
                self.link_core = None;
                self.link_kind_once = None;
                self.link_player = None;
            }
            self.link_reload = Some((reload.stem.clone(), reload.from_serial));
            reload.fallback = true;
            self.reload = Some(reload);
            return;
        }
        if reload.join.is_none() {
            self.link_choices.insert(reload.stem, reload.from);
        }
        self.refuse_seated();
    }

    pub fn selected_cart(&self) -> Option<&Cart> {
        self.shelf().carts.get(self.shelf().index)
    }

    pub fn selected_stem(&self) -> Option<&str> {
        self.shelf()
            .carts
            .get(self.shelf().index)
            .map(|c| c.stem.as_str())
    }

    pub fn battery(&self) -> Option<Battery> {
        self.battery
    }

    pub fn poweroff(&mut self) {
        self.settle_saves();
        self.drop_ble();
        if let Some(power) = &mut self.power {
            power.poweroff();
        }
    }

    /// The picture is on a TV over HDMI. Closing the lid then leaves the game
    /// running, as the handheld is being used as a controller.
    pub fn set_external_display(&mut self, on: bool) {
        self.external_display = on;
    }

    pub fn external_display(&self) -> bool {
        self.external_display
    }

    pub fn apply(&mut self, action: Action) {
        if self.external_display && matches!(action, Action::LidClose | Action::LidOpen) {
            return;
        }
        self.rested_at = self.now();
        self.track_held_dir(action);
        // slotPlus: with the lid shut on the music cart, only the screen is off. The lid
        // lights it again, and the volume buttons still work; nothing else is in reach.
        if self.music_dark {
            match action {
                Action::LidOpen => return self.light_music(),
                Action::LidClose => return,
                Action::VolumeUp | Action::VolumeDown => {}
                Action::PowerPress | Action::PowerTap => {
                    self.light_music();
                    return self.doze();
                }
                _ => return,
            }
        }
        match action {
            Action::LidClose if self.music_plays_on() => return self.darken_for_music(),
            Action::LidClose => return self.doze(),
            Action::LidOpen => return self.wake(),
            Action::PowerPress => {
                if self.link_active() {
                    return;
                }
                self.woke_on_press = matches!(self.phase, Phase::Doze { .. });
                if self.woke_on_press {
                    self.wake();
                }
                return self.flush_resume();
            }
            Action::PowerTap if self.link_active() => return,
            Action::PowerTap => return self.power_press(),
            Action::PowerHold => return self.hold_power(),
            Action::PowerOff => return,
            _ => {}
        }
        if matches!(self.phase, Phase::SetClock { .. }) && self.kid_locked() {
            if matches!(action, Action::GbaDown(Btn::A | Btn::B)) {
                self.confirm_clock();
            }
            return;
        }
        if matches!(self.phase, Phase::SetClock { .. })
            && is_level_key(action)
            && self.adjust(action)
        {
            return;
        }
        if let Phase::SetClock { picker, .. } = &mut self.phase {
            match action {
                Action::GbaDown(Btn::Left) | Action::ShelfLeft => picker.left(),
                Action::GbaDown(Btn::Right) | Action::ShelfRight => picker.right(),
                Action::GbaDown(Btn::Up) => picker.up(),
                Action::GbaDown(Btn::Down) => picker.down(),
                Action::GbaDown(Btn::A) | Action::Insert => picker.a(),
                Action::GbaDown(Btn::B) if !picker.b() => self.confirm_clock(),
                _ => {}
            }
            return;
        }
        self.lock_kid_on_close();
        let action = match self.kid_locked() {
            true => {
                let at = match self.phase {
                    _ if self.invite.is_some() => crate::kid::KidWhere::Invite,
                    Phase::Shelf => crate::kid::KidWhere::Shelf,
                    Phase::Playing { .. } => crate::kid::KidWhere::Playing,
                    _ => crate::kid::KidWhere::Other,
                };
                match crate::kid::allowed(at, self.state.kid_mode, action) {
                    Some(Action::Eject) if self.single_cart() => return,
                    Some(kept) => kept,
                    None => return,
                }
            }
            false => action,
        };
        // slotPlus 3.4.2: what Kid Mode lets through of them, over every prompt and page.
        if is_level_key(action) && self.adjust(action) {
            return;
        }
        if self.invite.is_some() {
            return self.invite_input(action);
        }
        if (self.fetch_art.is_some() || self.studio.is_some()) && self.adjust(action) {
            return;
        }
        if self.fetch_art.is_some() {
            return self.fetch_art_input(action);
        }
        if self.studio.is_some() {
            return self.studio_input(action);
        }
        if self.server.is_some() {
            return self.server_input(action);
        }
        if self.set_print.is_some() {
            return self.set_print_input(action);
        }
        if self.update.is_some() {
            return self.update_input(action);
        }
        if self.forget_prompt {
            return self.forget_input(action);
        }
        if self.keyboard.is_some() {
            return self.keyboard_input(action);
        }
        if self.repair_prompt {
            match action {
                Action::GbaDown(Btn::A) => self.begin_repair(),
                Action::GbaDown(Btn::B) => self.repair_prompt = false,
                _ => {}
            }
            return;
        }
        if self.clean_all.is_some() {
            return self.clean_all_input(action);
        }
        if let Some(mode) = self.kid_prompt {
            match action {
                Action::GbaDown(Btn::A) => self.confirm_kid_mode(mode),
                Action::GbaDown(Btn::B) => self.kid_prompt = None,
                _ => {}
            }
            return;
        }
        if self.firmware_prompt.is_some() {
            match action {
                Action::GbaDown(Btn::A) => self.switch_for_firmware(),
                Action::GbaDown(Btn::B) => self.firmware_prompt = None,
                _ => {}
            }
            return;
        }
        if let Some((system, core)) = self.default_core_prompt {
            match action {
                Action::GbaDown(Btn::A) => self.set_default_core(system, core),
                Action::GbaDown(Btn::B) => self.default_core_prompt = None,
                _ => {}
            }
            return;
        }
        if let Some(row) = self.reset_prompt {
            match action {
                Action::GbaDown(Btn::A) => self.reset_page(row),
                Action::GbaDown(Btn::B) => self.reset_prompt = None,
                _ => {}
            }
            return;
        }
        if self.delete_prompt {
            match action {
                Action::GbaDown(Btn::X) => {
                    self.delete_prompt = false;
                    match self.shot_viewer {
                        Some(_) => self.delete_shot(),
                        None => self.delete_selected(),
                    }
                }
                Action::GbaDown(Btn::B) => self.delete_prompt = false,
                _ => {}
            }
            return;
        }
        if action == Action::RepairCard {
            self.repair_prompt = self.repair_offered();
            return;
        }
        if self.adjust(action) {
            return;
        }
        match action {
            Action::GbaUp(Btn::Left) => self.shelf_mut().release_left(),
            Action::GbaUp(Btn::Right) => self.shelf_mut().release_right(),
            _ => {}
        }
        if self.switcher.is_some() && matches!(self.phase, Phase::Playing { .. }) {
            return self.switcher_input(action);
        }
        // slotPlus 3.4: the shelf is gliding to the swap's cart: it goes in by itself.
        if self.swap.is_some() && matches!(self.phase, Phase::Shelf) {
            return;
        }
        if self.game_menu.is_some() {
            return self.game_menu_input(action);
        }
        if let (Some(row), Phase::Playing { .. }) = (self.in_game_menu, &self.phase) {
            if action != Action::Eject {
                return self.in_game_menu_input(row, action);
            }
        }
        // slotPlus 3.4: Add Game to PokeDaisy's cart and reel.
        if self.daisy_input(action) {
            return;
        }
        let now = self.now();
        if self.tear.is_some() && matches!(self.phase, Phase::Shelf) {
            // The film is coming off: the cart goes in when it has.
            return;
        }
        if matches!(self.phase, Phase::Shelf) {
            if matches!(action, Action::GbaDown(_)) {
                self.leaving = None;
                if action != Action::GbaDown(Btn::B) {
                    self.wipe = None;
                }
            }
            match action {
                Action::GbaDown(Btn::Y) if self.edit.is_none() => self.press = Some((Btn::Y, now)),
                Action::GbaUp(Btn::Y) | Action::FavoriteHold => self.press = None,
                _ => {}
            }
        }
        match self.phase {
            // slotPlus 3.3: a cart falling apart takes nothing until it's gone.
            Phase::Shelf if matches!(self.deleting, Some(Deleting::Crumbling { .. })) => {}
            Phase::Shelf => match action {
                Action::SelectHold if !self.picker_open() && self.studio.is_none() => {
                    if self.edit.is_none() {
                        let mut edit = crate::editing::Edit::selecting();
                        if let Some(game) = self.selected_game() {
                            edit.toggle(game);
                        }
                        self.edit = Some(edit);
                    }
                }
                Action::FavoriteHold
                    if self.edit.is_none()
                        && !self.picker_open()
                        && self.studio.is_none()
                        && self.on_collection().is_none() =>
                {
                    if let Some(game) = self.selected_game() {
                        let from = self.here();
                        self.open_choosing(vec![game], from, false, now);
                    }
                }
                Action::FavoriteHold
                    if self.edit.is_none() && !self.picker_open() && self.studio.is_none() =>
                {
                    self.open_removing(now)
                }
                Action::ForgetRecent
                    if self.edit.is_none()
                        && !self.picker_open()
                        && self.studio.is_none()
                        && self.on_collection().is_some() =>
                {
                    self.open_moving(now)
                }
                _ if self.shelf_picker.is_some() => self.shelf_picker_input(action),
                // slotPlus 3.4: Pick for Me, and its spin, which takes no other press.
                _ if self.spin_holds_input() => {}
                Action::PickForMe if !self.picker_open() && self.edit.is_none() => {
                    self.pick_for_me()
                }
                Action::ShelfPicker if self.shelf_picker_offered() => self.open_shelf_picker(),
                _ if self.edit.is_some() && !self.picker_open() => self.edit_input(action, now),
                Action::SelectTap if !self.picker_open() => self.open_studio(),
                Action::GbaDown(Btn::Start) if !self.picker_open() => self.open_core_picker(),
                _ if self.core_picker.is_some() => self.core_picker_input(action),
                _ if self.hold_picker.is_some() => self.hold_picker_input(action),
                Action::PreviousShelf => self.switch_shelf(-1),
                Action::NextShelf => self.switch_shelf(1),
                Action::PreviousCollection => self.flip_stack(-1),
                Action::NextCollection => self.flip_stack(1),
                Action::Favorite => self.toggle_favorite(),
                Action::ForgetRecent if self.shelf_at == RECENTS_AT => self.forget_recent(),
                Action::GbaDown(Btn::Up) => self.jump_letter(-1),
                Action::GbaDown(Btn::Down) => self.jump_letter(1),
                Action::ShelfLeft | Action::GbaDown(Btn::Left) => self.shelf_mut().hold_left(now),
                Action::ShelfRight | Action::GbaDown(Btn::Right) => {
                    self.shelf_mut().hold_right(now)
                }
                Action::QuickMenu => self.open_quick_menu(),
                // slotPlus 3.4: "Delete <name>?" takes A and B.
                _ if matches!(self.deleting, Some(Deleting::Asking { .. })) => {
                    self.delete_ask_input(action)
                }
                // slotPlus 3.3: X held three seconds deletes a PICO-8 cart. 3.4: with Rename &
                // Delete on, on any shelf, a tap renames it and a full hold asks first.
                Action::GbaDown(Btn::X) if self.can_delete_selected() => {
                    let stem = self.selected_stem().unwrap_or_default().to_string();
                    let asks = self.can_edit_selected();
                    self.deleting = Some(Deleting::Holding {
                        since: now,
                        stem,
                        asks,
                    });
                }
                Action::GbaUp(Btn::X)
                    if matches!(self.deleting, Some(Deleting::Holding { .. })) =>
                {
                    if let Some(Deleting::Holding {
                        since, asks: true, ..
                    }) = self.deleting
                    {
                        if now.saturating_sub(since) < RENAME_TAP_MS {
                            self.deleting = None;
                            return self.open_rename();
                        }
                    }
                    self.deleting = None
                }
                Action::GbaDown(Btn::A) => self.play_held = Some(now),
                Action::GbaDown(Btn::B) if self.can_wipe() => self.wipe = Some(Wipe::Holding(now)),
                Action::GbaUp(Btn::B) => {
                    if matches!(self.wipe, Some(Wipe::Holding(_))) {
                        self.wipe = None;
                    }
                }
                Action::GbaUp(Btn::A) => {
                    if self.play_held.take().is_some() && !self.unwrap_seated() {
                        self.insert(!self.selected_play().resume_insert);
                    }
                }
                Action::Insert if !self.unwrap_seated() => {
                    self.insert(!self.selected_play().resume_insert);
                }
                _ => {}
            },
            Phase::Inserting { .. } if action == Action::Eject => self.eject(),
            Phase::Playing { .. } => match action {
                Action::GbaDown(Btn::L1)
                    if self.slot_owns_the_shoulders()
                        && !self.bound_to_game(Btn::L1)
                        && !self.kid_locked() =>
                {
                    self.set_picture(VideoMode::Stretch)
                }
                Action::GbaDown(Btn::R1)
                    if self.slot_owns_the_shoulders()
                        && !self.bound_to_game(Btn::R1)
                        && !self.kid_locked() =>
                {
                    self.set_picture(VideoMode::Actual)
                }
                Action::Eject => self.eject(),
                Action::GameMenu => self.game_menu_shortcut(),
                Action::QuickMenu => self.tap_in_game_menu(Some(QuickRow::PLAY[0])),
                Action::Polaroids => self.double_tap_states(),
                Action::SaveState => self.save_state(),
                Action::Screenshot if self.screen >= 1.0 && self.game_visible() => {
                    self.shot_wanted = true
                }
                Action::LoadState => self.load_newest(),
                Action::Reset => self.reset_game(),
                Action::Guide => self.open_guide(),
                Action::TurboPick => {
                    self.turbo_pick = Some(self.now());
                    self.hud.toast(Toast::TurboPick, self.now());
                }
                Action::GbaDown(btn) if self.turbo_waiting() => self.pick_turbo(btn),
                Action::GbaUp(btn) if self.turbo_swallow == Some(btn) => self.turbo_swallow = None,
                Action::RewindStart if !self.may_rewind() => self.refuse(),
                Action::FfStart if !self.may_fast_forward() => self.refuse(),
                _ => {}
            },
            Phase::Polaroids { .. } if self.guide.is_some() => self.guide_input(action),
            Phase::Polaroids { .. } if self.shot_viewer.is_some() => self.shot_input(action),
            Phase::Polaroids { .. } => match action {
                Action::ShelfLeft | Action::GbaDown(Btn::Left) => self.flick(Polaroids::left),
                Action::ShelfRight | Action::GbaDown(Btn::Right) => self.flick(Polaroids::right),
                Action::GbaDown(Btn::A) => self.load_selected(),
                Action::GbaDown(Btn::B) | Action::Polaroids => self.close_polaroids(),
                Action::GbaDown(Btn::X) => self.undo(self.now()),
                Action::GbaDown(Btn::Y) => {
                    self.delete_prompt =
                        self.polaroids.as_ref().and_then(|p| p.selected()).is_some()
                }
                _ => {}
            },
            Phase::About if action == Action::GbaDown(Btn::B) || action == Action::QuickMenu => {
                self.phase = Phase::QuickMenu {
                    row: QuickRow::About,
                }
            }
            Phase::About if action == Action::Restart || action == Action::GbaDown(Btn::X) => {
                self.begin_restart()
            }
            Phase::QuickMenu { row } => self.quick_menu_input(row, action),
            Phase::Networks { .. } => self.networks_input(action),
            Phase::NetworkScan { .. } => self.network_scan_input(action),
            Phase::NetworkPage { .. } => self.network_page_input(action),
            Phase::RommPair => self.pair_input(action),
            _ => {}
        }
    }

    fn open_quick_menu(&mut self) {
        self.phase = Phase::QuickMenu {
            row: QuickRow::MAIN[0],
        };
    }

    fn quick_menu_input(&mut self, row: QuickRow, action: Action) {
        if matches!(action, Action::GbaDown(Btn::A | Btn::Left | Btn::Right)) {
            self.see_new(row, &self.hidden_rows());
        }
        if row.page() == QuickRow::ACHIEVEMENT_SETS {
            return self.ra_scan_input(action);
        }
        if row.binds() {
            match action {
                Action::GbaDown(Btn::A) => return self.start_capture(row),
                Action::GbaDown(Btn::X) => return self.set_binding(row, None),
                Action::GbaDown(Btn::Y) if !self.page_is_default(row) => {
                    self.reset_prompt = Some(row);
                    return;
                }
                Action::GbaDown(Btn::Left | Btn::Right) => return,
                _ => {}
            }
        }
        match (row, action) {
            (QuickRow::WallpaperTint, Action::GbaDown(btn @ (Btn::Left | Btn::Right))) => {
                self.change_setting(row, btn == Btn::Right);
                return self.peek_tint();
            }
            (_, Action::GbaDown(_)) if self.tint_peek.take().is_some() => self.hud.hush(),
            _ => {}
        }
        let row = match action {
            Action::GbaDown(Btn::Up) => row.up(&self.hidden_rows()),
            Action::GbaDown(Btn::Down) => row.down(&self.hidden_rows()),
            Action::GbaDown(Btn::Left) => return self.change_setting(row, false),
            Action::GbaDown(Btn::Right) => return self.change_setting(row, true),
            Action::GbaDown(Btn::A) => return self.open_quick_row(row),
            Action::GbaDown(Btn::B) | Action::QuickMenu => {
                self.phase = match row.parent() {
                    // slotPlus (GKD): a system's Play page goes back to its row.
                    Some(_) if row.page() == QuickRow::PLAY_SYSTEM && self.play_by_system() => {
                        Phase::QuickMenu {
                            row: QuickRow::play_row(self.page_system()),
                        }
                    }
                    Some(row) => Phase::QuickMenu { row },
                    None => Phase::Shelf,
                };
                return;
            }
            _ => return,
        };
        self.phase = Phase::QuickMenu { row };
    }

    fn peek_tint(&mut self) {
        let now = self.now();
        let into = (self.tint_peek_alpha(now) * PEEK_IN_MS as f32) as Millis;
        self.tint_peek = Some(now.saturating_sub(into));
        let said = match self.state.wallpaper_tint {
            WallpaperTint::Off => Toast::TintOff,
            WallpaperTint::Low => Toast::TintLow,
            WallpaperTint::Medium => Toast::TintMedium,
            WallpaperTint::High => Toast::TintHigh,
        };
        self.hud.toast(said, now);
    }

    pub fn tint_peek_alpha(&self, now: Millis) -> f32 {
        let Some(at) = self.tint_peek else {
            return 0.0;
        };
        let t = now.saturating_sub(at);
        if t < PEEK_IN_MS {
            t as f32 / PEEK_IN_MS as f32
        } else if t < PEEK_IN_MS + PEEK_HOLD_MS {
            1.0
        } else {
            let out = t - PEEK_IN_MS - PEEK_HOLD_MS;
            (1.0 - out as f32 / PEEK_OUT_MS as f32).max(0.0)
        }
    }

    fn draw_tint_peek(&self, out: &mut Vec<Draw>) {
        let alpha = self.tint_peek_alpha(self.now());
        let Some((tex, tex_w)) = self.menu_backdrop().filter(|_| alpha > 0.0) else {
            return;
        };
        let canvas = self.canvas();
        out.push(Draw::Part {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: canvas.h,
            tex,
            alpha,
            uv: canvas.cover(tex_w as f32),
        });
        let tint = tint_alpha(self.state.wallpaper_tint);
        if tint > 0.0 && self.own_wallpaper_shown() {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: canvas.w,
                h: canvas.h,
                colour: [0.0, 0.0, 0.0, tint * alpha],
            });
        }
    }

    fn in_game_menu_input(&mut self, row: QuickRow, action: Action) {
        let hidden = self.in_game_hidden();
        let hidden = &hidden[..];
        if matches!(action, Action::GbaDown(Btn::A | Btn::Left | Btn::Right)) {
            self.see_new(row, hidden);
        }
        if row.binds() {
            match action {
                Action::GbaDown(Btn::A) => return self.start_capture(row),
                Action::GbaDown(Btn::X) => return self.set_binding(row, None),
                Action::GbaDown(Btn::Y) if !self.page_is_default(row) => {
                    self.reset_prompt = Some(row);
                    return;
                }
                Action::GbaDown(Btn::Left | Btn::Right) => return,
                _ => {}
            }
        }
        self.in_game_menu = match action {
            Action::GbaDown(Btn::Up) => Some(row.up(hidden)),
            Action::GbaDown(Btn::Down) => Some(row.down(hidden)),
            Action::GbaDown(Btn::Left) => return self.change_setting(row, false),
            Action::GbaDown(Btn::Right) => return self.change_setting(row, true),
            Action::GbaDown(Btn::A) => return self.open_in_game_row(row),
            Action::GbaDown(Btn::B) => row.parent_in_game(),
            Action::QuickMenu => return self.tap_in_game_menu(None),
            Action::Polaroids => return self.double_tap_states(),
            _ => return,
        };
    }

    fn open_in_game_row(&mut self, row: QuickRow) {
        match row {
            QuickRow::Resume => self.in_game_menu = None,
            QuickRow::UndoSave | QuickRow::UndoLoad | QuickRow::UndoReset => {
                self.in_game_menu = None;
                self.undo(self.now());
            }
            QuickRow::States => self.open_states(),
            QuickRow::SwapCart => {
                self.in_game_menu = None;
                self.open_switcher();
            }
            QuickRow::Screenshots => self.open_shots(),
            QuickRow::Guide => self.open_guide(),
            QuickRow::AchievementList => self.view_playing_set(),
            QuickRow::ExitGame => self.eject(),
            // slotPlus (GKD): Play is the playing system's own page.
            QuickRow::PlayGameplay if self.play_by_system() => {
                let first = QuickRow::PLAY_SYSTEM[0].shown(&self.in_game_hidden());
                self.in_game_menu = first.first().copied();
            }
            _ => {
                if let Some(child) = row.child() {
                    let first = child.shown(&self.in_game_hidden()).first().copied();
                    self.in_game_menu = Some(first.unwrap_or(child));
                }
            }
        }
    }

    fn tap_in_game_menu(&mut self, to: Option<QuickRow>) {
        if to.is_some() && self.in_game_menu.is_none() {
            self.refresh_albums();
            self.hud.hush();
        }
        self.menu_tap = Some((self.now(), self.in_game_menu));
        self.in_game_menu = to;
    }

    fn in_game_menu_shown(&self) -> Option<QuickRow> {
        match self.menu_tap {
            Some((at, None)) if self.now().saturating_sub(at) < MENU_REVEAL_MS => None,
            _ => self.in_game_menu,
        }
    }

    fn double_tap_states(&mut self) {
        if let Some((at, before)) = self.menu_tap.take() {
            if self.now().saturating_sub(at) <= MENU_DOUBLE_TAP_MS {
                self.in_game_menu = before;
            }
        }
        // slotPlus 3.4: a double tap in play opens the cart switcher (Ultra), unless
        // Shortcuts says States. Inside the in-game menu, and with nothing to swap to, it
        // opens States as it always did.
        if self.switcher_on_double_tap() && self.in_game_menu.is_none() && self.may_switch() {
            return self.open_switcher();
        }
        match self.in_game_menu {
            Some(_) => self.open_states(),
            None => self.open_polaroids(),
        }
    }

    fn open_states(&mut self) {
        let before = self.in_game_menu;
        self.in_game_menu = None;
        self.open_polaroids();
        match self.phase {
            Phase::Polaroids { .. } => self.states_from_menu = true,
            _ => self.in_game_menu = before,
        }
    }

    fn open_quick_row(&mut self, row: QuickRow) {
        match row {
            QuickRow::Server | QuickRow::Romm | QuickRow::FetchArt | QuickRow::ShelfLink
                if !self.wifi_up() =>
            {
                self.set_update(Some(UpdateState::Notice(NetNotice::NoNetwork)));
            }
            QuickRow::ShelfLink if !clock_trusted(self.state.clock_set, system_secs()) => {
                self.set_update(Some(UpdateState::Notice(NetNotice::NoClock)));
            }
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt if !self.wifi_up() => {
                self.set_update(Some(UpdateState::Notice(NetNotice::NoNetwork)));
            }
            QuickRow::DateTime => {
                self.phase = clock_screen(self.utc_secs(), &self.state, self.has_saved(), true);
            }
            QuickRow::About => self.phase = Phase::About,
            QuickRow::CleanAllCarts => self.clean_all = Some(None),
            QuickRow::PrintMonth => self.print_last_month(),
            QuickRow::FetchArt => self.open_fetch_missing_art(),
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt => self.open_fetch_box_art(),
            QuickRow::CheckUpdates => self.open_check_for_updates(),
            QuickRow::Server => self.open_server(),
            QuickRow::WifiPower => self.set_wifi_off(!self.state.wifi_off),
            QuickRow::Networks => self.open_networks(),
            // Greyed out while RetroAchievements is switched off in this build.
            QuickRow::Achievements if !crate::achievements_on() => {}
            QuickRow::Achievements => {
                self.achievement_settings = self.read_achievement_settings();
                self.phase = Phase::QuickMenu {
                    row: QuickRow::ACHIEVEMENTS[0],
                };
            }
            QuickRow::RaUsername => {
                let name = self.achievement_settings.username.clone();
                let kb = slot_ui::Keyboard::new(
                    slot_ui::Layout::General,
                    t("RetroAchievements Username"),
                    None,
                    &name,
                );
                self.keyboard = Some((kb, KeyboardFor::AchievementsUser));
            }
            QuickRow::RaPassword => self.open_keyboard(
                t("RetroAchievements Password"),
                Some(&self.achievement_settings.username.clone())
                    .filter(|n| !n.is_empty())
                    .map(String::as_str),
                KeyboardFor::AchievementsPassword,
                slot_ui::Layout::General,
                "",
            ),
            QuickRow::RaEncore => self.set_encore(!self.achievement_settings.encore),
            QuickRow::RaMode => {}
            QuickRow::RaDownload => self.open_ra_scan(),
            QuickRow::RaSetsStatus
            | QuickRow::RaSetsSystems
            | QuickRow::RaSetsFound
            | QuickRow::RaSetsNone
            | QuickRow::RaSetsBadges => {}
            QuickRow::RommProtocol | QuickRow::RommSelfSigned => self.change_setting(row, true),
            QuickRow::Language => self.confirm_language(),
            QuickRow::Nickname => {
                let text = self.state.nickname.clone();
                self.open_keyboard(
                    t("Nickname"),
                    None,
                    KeyboardFor::Nickname,
                    slot_ui::Layout::General,
                    &text,
                );
            }
            QuickRow::RommServer => {
                let text = self.romm.server.clone();
                self.open_keyboard(
                    t("Server"),
                    None,
                    KeyboardFor::RommServer,
                    slot_ui::Layout::Host,
                    &text,
                );
            }
            QuickRow::RommPort => {
                let text = self.romm.port.map(|p| p.to_string()).unwrap_or_default();
                self.open_keyboard(
                    t("Port"),
                    None,
                    KeyboardFor::RommPort,
                    slot_ui::Layout::Numeric,
                    &text,
                );
            }
            QuickRow::RommPair => self.pair_romm(),
            QuickRow::RommDisconnect => {
                self.romm_jobs.ask(RommJob::Disconnect(self.romm.clone()));
            }
            QuickRow::RommStatus | QuickRow::RommPairedServer => {}
            QuickRow::ShelfLink | QuickRow::ShelfSend | QuickRow::ShelfUnlink => {
                self.shelf_row(row)
            }
            QuickRow::ShelfStatus => {}
            QuickRow::Screen
            | QuickRow::ScreenGeneral
            | QuickRow::Game
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenWs
            | QuickRow::ScreenGg
            | QuickRow::ScreenNgp
            | QuickRow::ScreenTg16
            | QuickRow::ScreenNds
            | QuickRow::ScreenLynx
            | QuickRow::ScreenPm
            | QuickRow::ScreenPico8
            | QuickRow::ScreenNes
            | QuickRow::ScreenSnes
            | QuickRow::ScreenN64
            | QuickRow::ScreenSms
            | QuickRow::ScreenMd
            | QuickRow::ScreenSega32x
            | QuickRow::ScreenGb
            | QuickRow::Shortcuts
            | QuickRow::General
            | QuickRow::ShelfLife
            | QuickRow::DefaultCores
            | QuickRow::System
            | QuickRow::Online
            | QuickRow::Kid
            | QuickRow::Network
            | QuickRow::Romm
            | QuickRow::RetroShelf
            | QuickRow::Wifi
            | QuickRow::Controls
            | QuickRow::ControlsShelf
            | QuickRow::ControlsCollections
            | QuickRow::ControlsInGame => {
                if let Some(row) = row.child() {
                    let row = row.shown(&self.hidden_rows())[0];
                    self.phase = Phase::QuickMenu { row };
                }
            }
            QuickRow::Brightness
            | QuickRow::BlueLight
            | QuickRow::Saturation
            | QuickRow::Contrast
            | QuickRow::PlayBrightness
            | QuickRow::PlayBlueLight
            | QuickRow::PlaySaturation
            | QuickRow::PlayContrast
            | QuickRow::ResumeInsert
            | QuickRow::ResumePowerOn
            | QuickRow::Rewind
            | QuickRow::FastForward
            | QuickRow::FastForwardSound
            | QuickRow::GbaColourCorrection
            | QuickRow::GbColourCorrection
            | QuickRow::GbcColourCorrection
            | QuickRow::GbaShader
            | QuickRow::GbShader
            | QuickRow::GbcShader
            | QuickRow::WsShader
            | QuickRow::LynxShader
            | QuickRow::GgShader
            | QuickRow::NgpShader
            | QuickRow::Tg16Shader
            | QuickRow::NdsShader
            | QuickRow::PmShader
            | QuickRow::Pico8Shader
            | QuickRow::NesShader
            | QuickRow::SnesShader
            | QuickRow::N64Shader
            | QuickRow::SmsShader
            | QuickRow::MdShader
            | QuickRow::Sega32xShader
            | QuickRow::GbPalette
            | QuickRow::Rumble
            | QuickRow::MatchRefresh
            | QuickRow::LeftStick
            | QuickRow::Theme
            | QuickRow::Recents
            | QuickRow::ShelfMode
            | QuickRow::ShowTitles
            | QuickRow::CartSlot
            | QuickRow::BatteryDisplay
            | QuickRow::KidMode
            | QuickRow::KidShelf
            | QuickRow::KidAllowance
            | QuickRow::KidVolumeCap
            | QuickRow::KidBedtime
            | QuickRow::KidWake
            | QuickRow::Mono
            | QuickRow::EditCarts
            | QuickRow::ScDoubleTap
            | QuickRow::ShrinkWrap
            | QuickRow::ShelfLifeSwitch
            | QuickRow::Dust
            | QuickRow::Wear
            | QuickRow::Stamps
            | QuickRow::MonthlySummary
            | QuickRow::PadSwap
            | QuickRow::CleanResets
            | QuickRow::DefaultCoreGba
            | QuickRow::DefaultCoreGbav
            | QuickRow::DefaultCoreGb
            | QuickRow::DefaultCoreGbc
            | QuickRow::DefaultCorePico8
            | QuickRow::Wallpaper
            | QuickRow::WallpaperTint
            | QuickRow::Resume
            | QuickRow::UndoSave
            | QuickRow::UndoLoad
            | QuickRow::UndoReset
            | QuickRow::States
            | QuickRow::SwapCart
            | QuickRow::Screenshots
            | QuickRow::Guide
            | QuickRow::AchievementList
            | QuickRow::Settings
            | QuickRow::ExitGame
            | QuickRow::PlayScreen
            | QuickRow::PlayGameplay
            | QuickRow::Shader
            | QuickRow::ColourCorrection
            | QuickRow::Palette
            | QuickRow::GbBezel
            | QuickRow::GbcBezel
            | QuickRow::GbaOverlay
            | QuickRow::GbOverlay
            | QuickRow::GbcOverlay
            | QuickRow::Overlay
            | QuickRow::GbaBezel
            | QuickRow::WsBezel
            | QuickRow::LynxBezel
            | QuickRow::GgBezel
            | QuickRow::NgpBezel
            | QuickRow::Tg16Bezel
            | QuickRow::NdsBezel
            | QuickRow::PmBezel
            | QuickRow::PmFullScreen
            | QuickRow::Pico8Fill
            | QuickRow::GbaScale
            | QuickRow::GbScale
            | QuickRow::GbcScale
            | QuickRow::WsScale
            | QuickRow::LynxScale
            | QuickRow::NgpScale
            | QuickRow::NesScale
            | QuickRow::NesAspect
            | QuickRow::SnesScale
            | QuickRow::SnesAspect
            | QuickRow::N64Scale
            | QuickRow::SmsScale
            | QuickRow::MdScale
            | QuickRow::Sega32xScale
            | QuickRow::N64Overclock
            | QuickRow::N64FrameSkip
            | QuickRow::Tg16Scale
            | QuickRow::GbStretch
            | QuickRow::GbcStretch
            | QuickRow::GbaBlending
            | QuickRow::GbcBlending
            | QuickRow::GbBlending
            | QuickRow::Blending
            | QuickRow::Scale
            | QuickRow::Aspect
            | QuickRow::Stretch
            | QuickRow::Bezel
            | QuickRow::ShelfPrev
            | QuickRow::ShelfNext
            | QuickRow::ShelfFavorite
            | QuickRow::ShelfForget
            | QuickRow::CollPrev
            | QuickRow::CollNext
            | QuickRow::PlayControls
            | QuickRow::GameUp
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
            | QuickRow::GameTurboB
            | QuickRow::ScSave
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
            | QuickRow::ScTurbo
            | QuickRow::LidOff
            | QuickRow::SysFastForward
            | QuickRow::SysRewind
            | QuickRow::SysRumble
            | QuickRow::SysLeftStick
            | QuickRow::SysResume
            | QuickRow::SysDefaultCore => {}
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
            | QuickRow::PlaySysPico8 => {
                self.play_system = row.play_system();
                let row = QuickRow::PLAY_SYSTEM[0].shown(&self.hidden_rows())[0];
                self.phase = Phase::QuickMenu { row };
            }
        }
    }

    fn change_setting(&mut self, row: QuickRow, right: bool) {
        // slotPlus (GKD): a system's Play page.
        if row.page() == QuickRow::PLAY_SYSTEM
            && !matches!(row, QuickRow::N64Overclock | QuickRow::N64FrameSkip)
        {
            self.change_play(row, right);
            return;
        }
        // slotPlus 3.3: a system's default core asks first, as it moves every cart of it.
        if let Some(system) = row.default_core_system() {
            let choices = self.system_core_choices(system);
            let at = self.system_core(system);
            let n = choices.len();
            let Some(i) = choices.iter().position(|c| *c == at) else {
                return;
            };
            if n < 2 {
                return;
            }
            let to = choices[if right { (i + 1) % n } else { (i + n - 1) % n }];
            self.default_core_prompt = Some((system, to));
            return;
        }
        match row {
            QuickRow::RommProtocol => {
                self.romm.protocol = match self.romm.protocol {
                    crate::romm::Protocol::Https => crate::romm::Protocol::Http,
                    crate::romm::Protocol::Http => crate::romm::Protocol::Https,
                };
                return self.save_romm();
            }
            QuickRow::RommSelfSigned => {
                self.romm.self_signed = !self.romm.self_signed;
                return self.save_romm();
            }
            QuickRow::ShelfSend => return self.shelf_row(row),
            _ => {}
        }
        if row == QuickRow::WifiPower {
            return self.set_wifi_off(!self.state.wifi_off);
        }
        if row == QuickRow::RaEncore {
            return self.set_encore(!self.achievement_settings.encore);
        }
        if row == QuickRow::Blending {
            let to = self
                .blending_in_play()
                .step(Blending::choices(self.core), right);
            match self.playing_platform().hardware() {
                Platform::Gb => self.state.blending_gb = to,
                Platform::Gbc => self.state.blending_gbc = to,
                _ => self.state.blending_gba = to,
            }
            self.persist();
            return;
        }
        if row == QuickRow::Overlay {
            self.cycle_overlay(self.playing_platform(), right);
            self.persist();
            return;
        }
        let row = self.playing_row(row);
        if crate::edition::is_core() && self.change_core_setting(row) {
            self.persist();
            return;
        }
        if let QuickRow::Saturation | QuickRow::Contrast = row {
            let (level, max) = match row {
                QuickRow::Saturation => (&mut self.state.saturation, SATURATION_MAX),
                _ => (&mut self.state.contrast, CONTRAST_MAX),
            };
            *level = match right {
                true => up(*level, 1, max),
                false => level.saturating_sub(1),
            };
            self.persist_soon();
            return;
        }
        if row == QuickRow::Brightness {
            self.step_brightness(right);
            return;
        }
        if row == QuickRow::BlueLight {
            let now = self.state.blue_light;
            let to = match right {
                true => up(now, 1, BLUE_LIGHT_MAX),
                false => now.saturating_sub(1),
            };
            self.set_level(HudKind::BlueLight, to);
            return;
        }
        if let QuickRow::Palette | QuickRow::GbPalette = row {
            let on_armgba = row == QuickRow::Palette;
            self.step_gb_colors(right, on_armgba);
            return;
        }
        if let QuickRow::GbaScale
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
        | QuickRow::Tg16Scale = row
        {
            let platform = match row {
                QuickRow::GbaScale => Platform::Gba,
                QuickRow::GbScale => Platform::Gb,
                QuickRow::WsScale => Platform::Ws,
                QuickRow::LynxScale => Platform::Lynx,
                QuickRow::NgpScale => Platform::Ngp,
                QuickRow::NesScale => Platform::Nes,
                QuickRow::SnesScale => Platform::Snes,
                QuickRow::N64Scale => Platform::N64,
                QuickRow::SmsScale => Platform::Sms,
                QuickRow::MdScale => Platform::Md,
                QuickRow::Sega32xScale => Platform::Sega32x,
                QuickRow::Tg16Scale => Platform::Tg16,
                _ => Platform::Gbc,
            };
            self.cycle_scale(platform, right);
            self.persist();
            return;
        }
        if row == QuickRow::N64Overclock {
            let all = N64Overclock::ALL;
            let n = all.len();
            let i = all.iter().position(|o| *o == self.state.overclock_n64).unwrap_or(0);
            self.state.overclock_n64 = all[if right { (i + 1) % n } else { (i + n - 1) % n }];
            self.persist();
            return;
        }
        if row == QuickRow::N64FrameSkip {
            self.state.frameskip_n64 = !self.state.frameskip_n64;
            self.persist();
            return;
        }
        if row == QuickRow::NesAspect {
            self.state.nes_tv_aspect = !self.state.nes_tv_aspect;
            self.persist();
            return;
        }
        if row == QuickRow::SnesAspect {
            self.state.snes_tv_aspect = !self.state.snes_tv_aspect;
            self.persist();
            return;
        }
        // slotPlus 3.4: in a PICO-8 game, Fill is its L1 and R1 (kept for the game); from the
        // shelf, it's how a game not yet sized starts.
        if row == QuickRow::Pico8Fill {
            if self.playing_pico8() {
                let fill = self.video_mode != VideoMode::Stretch;
                self.set_picture(match fill {
                    true => VideoMode::Stretch,
                    false => VideoMode::Actual,
                });
            } else {
                self.state.pico8_fill = !self.state.pico8_fill;
                self.persist();
            }
            return;
        }
        if row == QuickRow::PmFullScreen {
            self.state.pm_full_screen = !self.state.pm_full_screen;
            if self.playing_platform() == Platform::Pm {
                self.video_mode = self.pm_picture();
            }
            self.persist();
            return;
        }
        if let QuickRow::GbStretch | QuickRow::GbcStretch = row {
            let platform = match row {
                QuickRow::GbStretch => Platform::Gb,
                _ => Platform::Gbc,
            };
            self.cycle_stretch(platform, right);
            self.persist();
            return;
        }
        if let QuickRow::GbaOverlay | QuickRow::GbOverlay | QuickRow::GbcOverlay = row {
            let platform = match row {
                QuickRow::GbaOverlay => Platform::Gba,
                QuickRow::GbOverlay => Platform::Gb,
                _ => Platform::Gbc,
            };
            self.cycle_overlay(platform, right);
            self.persist();
            return;
        }
        if let QuickRow::GbaBezel
        | QuickRow::GbBezel
        | QuickRow::GbcBezel
        | QuickRow::WsBezel
        | QuickRow::LynxBezel
        | QuickRow::GgBezel
        | QuickRow::NgpBezel
        | QuickRow::Tg16Bezel
        | QuickRow::NdsBezel
        | QuickRow::PmBezel = row
        {
            let platform = match row {
                QuickRow::GbaBezel => Platform::Gba,
                QuickRow::GbBezel => Platform::Gb,
                QuickRow::WsBezel => Platform::Ws,
                QuickRow::LynxBezel => Platform::Lynx,
                QuickRow::GgBezel => Platform::Gg,
                QuickRow::NgpBezel => Platform::Ngp,
                QuickRow::Tg16Bezel => Platform::Tg16,
                QuickRow::NdsBezel => Platform::Nds,
                QuickRow::PmBezel => Platform::Pm,
                _ => Platform::Gbc,
            };
            self.cycle_bezel(platform, right);
            self.persist();
            return;
        }
        if row == QuickRow::Wallpaper {
            self.cycle_wallpaper(right);
            self.persist();
            return;
        }
        if row == QuickRow::Recents {
            self.state.show_recents = !self.state.show_recents;
            self.restock_recents();
            self.persist();
            return;
        }
        if row == QuickRow::ShelfMode {
            self.set_shelf_mode(match self.state.shelf_mode {
                ShelfMode::All => ShelfMode::Collections,
                ShelfMode::Collections => ShelfMode::All,
            });
            return;
        }
        if row == QuickRow::KidMode {
            return self.step_kid_mode(right);
        }
        if row == QuickRow::KidShelf {
            return self.step_kid_shelf(right);
        }
        if row == QuickRow::ShowTitles {
            self.state.show_titles = !self.state.show_titles;
            self.persist();
            return;
        }
        if row == QuickRow::CartSlot {
            self.state.bespoke_slot = !self.state.bespoke_slot;
            self.persist();
            return;
        }
        if row == QuickRow::LidOff {
            let n = LID_OFF_MIN.len();
            let at = LID_OFF_MIN
                .iter()
                .position(|m| *m == self.lid_off_min())
                .unwrap_or(1);
            self.state.lid_off_min = Some(
                LID_OFF_MIN[if right {
                    (at + 1) % n
                } else {
                    (at + n - 1) % n
                }],
            );
            self.persist();
            return;
        }
        let gba_shaders = self.gba_shaders();
        let gb_choices = self.gb_shader_choices();
        let gb_shown = |chosen: Shader| match gb_choices.contains(&chosen) {
            true => chosen,
            false => Shader::Off,
        };
        let s = &mut self.state;
        match row {
            QuickRow::FastForward => {
                let to = ff_next_with(s.ff_speed, s.ff_sound, right);
                if to == (s.ff_speed, s.ff_sound) {
                    return;
                }
                (s.ff_speed, s.ff_sound) = to;
            }
            QuickRow::FastForwardSound => s.ff_sound = !s.ff_sound,
            QuickRow::GbaColourCorrection => {
                s.colour_correction_gba = !s.colour_correction_gba;
                self.colour_pending = Some(self.colour_correction());
            }
            QuickRow::GbColourCorrection => {
                s.colour_correction_gb = !s.colour_correction_gb;
                self.colour_pending = Some(self.colour_correction());
            }
            QuickRow::GbcColourCorrection => {
                s.colour_correction_gbc = !s.colour_correction_gbc;
                self.colour_pending = Some(self.colour_correction());
            }
            QuickRow::GbaShader => {
                let to = s.shader_gba.step(gba_shaders, right);
                if to == s.shader_gba {
                    return;
                }
                s.shader_gba = to;
            }
            QuickRow::GbShader => {
                let to = gb_shown(s.shader_gb).step(gb_choices, right);
                if to == s.shader_gb {
                    return;
                }
                s.shader_gb = to;
            }
            QuickRow::GbcShader => {
                let to = gb_shown(s.shader_gbc).step(gb_choices, right);
                if to == s.shader_gbc {
                    return;
                }
                s.shader_gbc = to;
            }
            QuickRow::WsShader => {
                let to = s.shader_ws.step(&Shader::WS, right);
                if to == s.shader_ws {
                    return;
                }
                s.shader_ws = to;
            }
            QuickRow::LynxShader => {
                let to = s.shader_lynx.step(&Shader::LYNX, right);
                if to == s.shader_lynx {
                    return;
                }
                s.shader_lynx = to;
            }
            QuickRow::GgShader => {
                let to = s.shader_gg.step(&Shader::GG, right);
                if to == s.shader_gg {
                    return;
                }
                s.shader_gg = to;
            }
            QuickRow::NgpShader => {
                let to = s.shader_ngp.step(&Shader::NGP, right);
                if to == s.shader_ngp {
                    return;
                }
                s.shader_ngp = to;
            }
            QuickRow::Tg16Shader => {
                let to = s.shader_tg16.step(&Shader::TG16, right);
                if to == s.shader_tg16 {
                    return;
                }
                s.shader_tg16 = to;
            }
            QuickRow::NdsShader => {
                let to = s.shader_nds.step(&Shader::NDS, right);
                if to == s.shader_nds {
                    return;
                }
                s.shader_nds = to;
            }
            QuickRow::PmShader => {
                let to = s.shader_pm.step(&Shader::PM, right);
                if to == s.shader_pm {
                    return;
                }
                s.shader_pm = to;
            }
            QuickRow::Pico8Shader => s.shader_pico8 = s.shader_pico8.step(&Shader::PICO8, right),
            QuickRow::NesShader => s.shader_nes = s.shader_nes.step(&Shader::NES, right),
            QuickRow::SnesShader => s.shader_snes = s.shader_snes.step(&Shader::NES, right),
            QuickRow::N64Shader => s.shader_n64 = s.shader_n64.step(&Shader::NES, right),
            QuickRow::SmsShader => s.shader_sms = s.shader_sms.step(&Shader::NES, right),
            QuickRow::MdShader => s.shader_md = s.shader_md.step(&Shader::NES, right),
            QuickRow::Sega32xShader => s.shader_32x = s.shader_32x.step(&Shader::NES, right),
            QuickRow::Rumble if self.power.as_ref().is_some_and(|p| p.rumble_levels()) => {
                // slotPlus 3.4: Off, Low, Medium, High.
                let at = match s.rumble {
                    false => 0,
                    true => 1 + usize::from(s.rumble_level.min(2)),
                };
                let to = if right { (at + 1) % 4 } else { (at + 3) % 4 };
                s.rumble = to > 0;
                if to > 0 {
                    s.rumble_level = (to - 1) as u8;
                    let level = s.rumble_level;
                    if let Some(power) = &mut self.power {
                        power.set_rumble_level(level);
                    }
                }
            }
            QuickRow::Rumble => s.rumble = !s.rumble,
            QuickRow::MatchRefresh => s.match_refresh = !s.match_refresh,
            QuickRow::LeftStick => s.left_stick_dpad = !s.left_stick_dpad,
            QuickRow::ResumeInsert => {
                // Off, Insert, Power On, Both.
                let at = usize::from(s.resume_insert) + 2 * usize::from(s.resume_power_on);
                let to = if right { (at + 1) % 4 } else { (at + 3) % 4 };
                s.resume_insert = to & 1 != 0;
                s.resume_power_on = to & 2 != 0;
            }
            QuickRow::ResumePowerOn => s.resume_power_on = !s.resume_power_on,
            QuickRow::Rewind => s.rewind = !s.rewind,
            QuickRow::GbaBlending => {
                s.blending_gba = s.blending_gba.step(&Blending::ALL, right);
            }
            QuickRow::GbcBlending => {
                s.blending_gbc = s.blending_gbc.step(&Blending::ALL, right);
            }
            QuickRow::GbBlending => {
                s.blending_gb = s.blending_gb.step(&Blending::ALL, right);
            }
            QuickRow::Theme => s.appearance = s.appearance.toggle(),
            QuickRow::BatteryDisplay => s.battery_display = s.battery_display.step(right),
            QuickRow::ShrinkWrap | QuickRow::Dust | QuickRow::Wear | QuickRow::Stamps => {
                match row {
                    QuickRow::ShrinkWrap => s.shrink_wrap = !s.shrink_wrap,
                    QuickRow::Dust => s.dust = !s.dust,
                    QuickRow::Stamps => s.stamps = !s.stamps,
                    _ => s.wear = !s.wear,
                }
                self.reface_all();
            }
            QuickRow::MonthlySummary => s.monthly = !s.monthly,
            QuickRow::PadSwap => s.pad_swap = !s.pad_swap,
            QuickRow::CleanResets => s.clean_resets = s.clean_resets.step(right),
            QuickRow::ShelfLife | QuickRow::ShelfLifeSwitch | QuickRow::DefaultCores => return,
            QuickRow::DefaultCoreGba
            | QuickRow::DefaultCoreGbav
            | QuickRow::DefaultCoreGb
            | QuickRow::DefaultCoreGbc
            | QuickRow::DefaultCorePico8 => return,
            QuickRow::KidAllowance => {
                let all = QuickValue::ALLOWANCE;
                let now = all
                    .iter()
                    .position(|v| v.minutes().map_or(0, u16::from) == s.kid_allowance)
                    .unwrap_or(0);
                let to = match right {
                    true => (now + 1) % all.len(),
                    false => (now + all.len() - 1) % all.len(),
                };
                s.kid_allowance = all[to].minutes().map_or(0, u16::from);
            }
            QuickRow::KidVolumeCap => {
                let all = QuickValue::VOLUME_CAP.map(|v| v.cap().unwrap_or(0));
                s.kid_volume_cap = step_among(&all, s.kid_volume_cap, right);
            }
            QuickRow::KidBedtime => {
                let mut all = vec![None];
                all.extend(QuickValue::BEDTIMES.map(Some));
                s.kid_bedtime = step_among(&all, s.kid_bedtime, right);
            }
            QuickRow::KidWake => {
                s.kid_wake = step_among(&QuickValue::WAKE_TIMES, s.kid_wake, right);
            }
            QuickRow::Mono => s.mono = !s.mono,
            QuickRow::EditCarts => s.edit_carts = !s.edit_carts,
            QuickRow::ScDoubleTap => s.double_tap_states = !s.double_tap_states,
            QuickRow::WallpaperTint => s.wallpaper_tint = s.wallpaper_tint.step(right),
            QuickRow::ScreenGeneral
            | QuickRow::Brightness
            | QuickRow::BlueLight
            | QuickRow::Saturation
            | QuickRow::Contrast
            | QuickRow::PlayBrightness
            | QuickRow::PlayBlueLight
            | QuickRow::PlaySaturation
            | QuickRow::PlayContrast
            | QuickRow::Wallpaper
            | QuickRow::Recents
            | QuickRow::ShelfMode
            | QuickRow::ShowTitles
            | QuickRow::CartSlot
            | QuickRow::KidMode
            | QuickRow::KidShelf
            | QuickRow::DateTime
            | QuickRow::About
            | QuickRow::CleanAllCarts
            | QuickRow::PrintMonth
            | QuickRow::Screen
            | QuickRow::Game
            | QuickRow::Resume
            | QuickRow::UndoSave
            | QuickRow::UndoLoad
            | QuickRow::UndoReset
            | QuickRow::States
            | QuickRow::SwapCart
            | QuickRow::Screenshots
            | QuickRow::Guide
            | QuickRow::AchievementList
            | QuickRow::Settings
            | QuickRow::ExitGame
            | QuickRow::PlayScreen
            | QuickRow::PlayGameplay
            | QuickRow::Shader
            | QuickRow::ColourCorrection
            | QuickRow::Palette
            | QuickRow::GbPalette
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb
            | QuickRow::GbBezel
            | QuickRow::GbcBezel
            | QuickRow::GbaOverlay
            | QuickRow::GbOverlay
            | QuickRow::GbcOverlay
            | QuickRow::Overlay
            | QuickRow::GbaBezel
            | QuickRow::WsBezel
            | QuickRow::LynxBezel
            | QuickRow::GgBezel
            | QuickRow::NgpBezel
            | QuickRow::Tg16Bezel
            | QuickRow::NdsBezel
            | QuickRow::PmBezel
            | QuickRow::PmFullScreen
            | QuickRow::Pico8Fill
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
            | QuickRow::GbaScale
            | QuickRow::GbScale
            | QuickRow::GbcScale
            | QuickRow::WsScale
            | QuickRow::LynxScale
            | QuickRow::NgpScale
            | QuickRow::NesScale
            | QuickRow::NesAspect
            | QuickRow::SnesScale
            | QuickRow::SnesAspect
            | QuickRow::N64Scale
            | QuickRow::SmsScale
            | QuickRow::MdScale
            | QuickRow::Sega32xScale
            | QuickRow::N64Overclock
            | QuickRow::N64FrameSkip
            | QuickRow::Tg16Scale
            | QuickRow::GbStretch
            | QuickRow::GbcStretch
            | QuickRow::Blending
            | QuickRow::Scale
            | QuickRow::Aspect
            | QuickRow::Stretch
            | QuickRow::Bezel
            | QuickRow::General
            | QuickRow::System
            | QuickRow::Online
            | QuickRow::Kid
            | QuickRow::ShelfPrev
            | QuickRow::ShelfNext
            | QuickRow::ShelfFavorite
            | QuickRow::ShelfForget
            | QuickRow::CollPrev
            | QuickRow::CollNext
            | QuickRow::PlayControls
            | QuickRow::Shortcuts
            | QuickRow::GameUp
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
            | QuickRow::GameTurboB
            | QuickRow::ScSave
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
            | QuickRow::ScTurbo
            | QuickRow::Controls
            | QuickRow::ControlsShelf
            | QuickRow::ControlsCollections
            | QuickRow::ControlsInGame
            | QuickRow::LidOff
            | QuickRow::FetchArt
            | QuickRow::Network
            | QuickRow::Wifi
            | QuickRow::WifiPower
            | QuickRow::Networks
            | QuickRow::CheckUpdates
            | QuickRow::Achievements
            | QuickRow::RaUsername
            | QuickRow::RaPassword
            | QuickRow::RaMode
            | QuickRow::RaEncore
            | QuickRow::RaDownload
            | QuickRow::RaSetsStatus
            | QuickRow::RaSetsSystems
            | QuickRow::RaSetsFound
            | QuickRow::RaSetsNone
            | QuickRow::RaSetsBadges
            | QuickRow::Romm
            | QuickRow::RommProtocol
            | QuickRow::RommServer
            | QuickRow::RommPort
            | QuickRow::RommSelfSigned
            | QuickRow::RommPair
            | QuickRow::RommStatus
            | QuickRow::RommPairedServer
            | QuickRow::RommDisconnect
            | QuickRow::RetroShelf
            | QuickRow::ShelfLink
            | QuickRow::ShelfSend
            | QuickRow::ShelfStatus
            | QuickRow::ShelfUnlink
            | QuickRow::Nickname
            | QuickRow::Server => return,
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
            | QuickRow::PlaySysPico8
            | QuickRow::SysFastForward
            | QuickRow::SysRewind
            | QuickRow::SysRumble
            | QuickRow::SysLeftStick
            | QuickRow::SysResume
            | QuickRow::SysDefaultCore => return,
            QuickRow::Language => return self.step_language(right),
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt => return,
        }
        self.persist();
    }

    pub fn apply_at(&mut self, action: Action, now: Millis) {
        self.clock = now as f64;
        self.apply(action);
    }

    fn step_shader(&mut self, right: bool) {
        if !matches!(self.phase, Phase::Inserting { .. } | Phase::Playing { .. }) {
            return;
        }
        let gba_shaders = self.gba_shaders();
        let (shader, choices) = match self.playing_platform() {
            // slotPlus 3.3: PokeDaisy's GBA games share the GBA's shader.
            Platform::Gba | Platform::Gbav | Platform::PdGba => {
                (&mut self.state.shader_gba, gba_shaders)
            }
            #[cfg(feature = "nds")]
            Platform::Nds => (&mut self.state.shader_gba, gba_shaders),
            Platform::Gb => (&mut self.state.shader_gb, &Shader::GB[..]),
            Platform::Gbc => (&mut self.state.shader_gbc, &Shader::GB[..]),
            // slotPlus 3.3: PokeDaisy's Game Boy games share the Game Boy's, from a shorter list.
            Platform::PdGb => (&mut self.state.shader_gb, &Shader::POKEDAISY_GB[..]),
            Platform::PdGbc => (&mut self.state.shader_gbc, &Shader::POKEDAISY_GB[..]),
            // slotPlus 3.4: none over PokeDaisy's DS stage.
            Platform::PdNds => (&mut self.state.shader_nds, &[Shader::Off][..]),
            Platform::Ws => (&mut self.state.shader_ws, &Shader::WS[..]),
            Platform::Lynx => (&mut self.state.shader_lynx, &Shader::LYNX[..]),
            Platform::Gg => (&mut self.state.shader_gg, &Shader::GG[..]),
            Platform::Ngp => (&mut self.state.shader_ngp, &Shader::NGP[..]),
            Platform::Tg16 => (&mut self.state.shader_tg16, &Shader::TG16[..]),
            Platform::Nds => (&mut self.state.shader_nds, &Shader::NDS[..]),
            Platform::Pm => (&mut self.state.shader_pm, &Shader::PM[..]),
            Platform::Pico8 => (&mut self.state.shader_pico8, &Shader::PICO8[..]),
            Platform::Nes => (&mut self.state.shader_nes, &Shader::NES[..]),
            Platform::Snes => (&mut self.state.shader_snes, &Shader::NES[..]),
            Platform::N64 => (&mut self.state.shader_n64, &Shader::NES[..]),
            Platform::Sms => (&mut self.state.shader_sms, &Shader::NES[..]),
            Platform::Md => (&mut self.state.shader_md, &Shader::NES[..]),
            Platform::Sega32x => (&mut self.state.shader_32x, &Shader::NES[..]),
        };
        *shader = shader.step(choices, right);
        let said = match *shader {
            Shader::Off => Toast::ShaderOff,
            Shader::Lcd3x => Toast::ShaderLcd3x,
            Shader::Grid => Toast::ShaderGrid,
            Shader::Dot => Toast::ShaderDot,
            Shader::Simpletex => Toast::ShaderSimpletex,
            Shader::Shimmerless => Toast::ShaderShimmerless,
            Shader::Transparent => Toast::ShaderTransparent,
            Shader::Scanlines => Toast::ShaderScanlines,
            Shader::Crt => Toast::ShaderCrt,
            Shader::CurvedCrt => Toast::ShaderCurvedCrt,
        };
        self.persist();
        self.hud.toast(said, self.now());
    }

    fn adjust(&mut self, action: Action) -> bool {
        if action == Action::MuteToggle {
            self.mute_toggle();
            return true;
        }
        if self.in_game_menu.is_some()
            && matches!(
                action,
                Action::ShaderNext
                    | Action::ShaderPrev
                    | Action::PaletteNext
                    | Action::PalettePrev
                    | Action::ColourCorrectionToggle
            )
        {
            return true;
        }
        if let Action::ShaderNext | Action::ShaderPrev = action {
            self.step_shader(action == Action::ShaderNext);
            return true;
        }
        if let Action::PaletteNext | Action::PalettePrev = action {
            if self.palette_live && matches!(self.phase, Phase::Playing { .. }) {
                let to = self.step_gb_colors(action != Action::PalettePrev, true);
                if !self.palette_waits(to) {
                    self.hud.toast(Toast::Palette(to), self.now());
                }
            }
            return true;
        }
        if action == Action::ColourCorrectionToggle {
            let row = match self.playing_platform() {
                Platform::Gba | Platform::Gbav | Platform::PdGba => QuickRow::GbaColourCorrection,
                #[cfg(feature = "nds")]
                Platform::Nds => QuickRow::GbaColourCorrection,
                Platform::Gb | Platform::PdGb => QuickRow::GbColourCorrection,
                Platform::Gbc | Platform::PdGbc => QuickRow::GbcColourCorrection,
                Platform::Ws
                | Platform::Lynx
                | Platform::Gg
                | Platform::Ngp
                | Platform::Tg16
                | Platform::Nds
                | Platform::Pm
                | Platform::Nes
                | Platform::Snes
                | Platform::N64
                | Platform::Sms
                | Platform::Md
                | Platform::Sega32x
                | Platform::Pico8
                | Platform::PdNds => return true,
            };
            self.change_setting(row, true);
            let said = match self.colour_correction() {
                true => Toast::ColourOn,
                false => Toast::ColourOff,
            };
            self.hud.toast(said, self.now());
            return true;
        }
        if let Action::SunlightUp | Action::SunlightDown = action {
            self.step_sunlight(action == Action::SunlightUp);
            return true;
        }
        if let Action::BrightnessUp | Action::BrightnessDown = action {
            self.step_brightness(action == Action::BrightnessUp);
            let now = self.now();
            let muted = self.muted();
            self.hud
                .show(HudKind::Brightness, self.brightness_level(), muted, now);
            return true;
        }
        let s = &self.state;
        let (kind, value) = match action {
            Action::BlueLightUp => (HudKind::BlueLight, up(s.blue_light, 1, BLUE_LIGHT_MAX)),
            Action::BlueLightDown => (HudKind::BlueLight, s.blue_light.saturating_sub(1)),
            Action::VolumeUp => (
                HudKind::Volume,
                up(self.level(), VOLUME_STEP, self.volume_cap()),
            ),
            Action::VolumeDown => (HudKind::Volume, self.level().saturating_sub(VOLUME_STEP)),
            _ => return false,
        };
        if kind == HudKind::Volume {
            self.remember_volume();
        }
        let unmuted = kind == HudKind::Volume && std::mem::take(self.muted_mut());
        let moved = self.set_level(kind, value);
        let (shown, now) = (self.hud_value(kind, value), self.now());
        self.hud.show(kind, shown, self.muted(), now);
        if unmuted && !moved {
            self.persist_soon();
        }
        true
    }

    fn step_brightness(&mut self, brighter: bool) {
        let s = &self.state;
        let dim = match brighter {
            true => s.dim.saturating_sub(1),
            false if s.brightness == 0 => up(s.dim, 1, DIM_MAX),
            false => s.dim,
        };
        if dim != s.dim {
            self.state.dim = dim;
            self.persist_soon();
            return;
        }
        let to = match brighter {
            true => up(s.brightness, 1, BRIGHTNESS_MAX),
            false => s.brightness.saturating_sub(1),
        };
        self.set_level(HudKind::Brightness, to);
    }

    fn set_level(&mut self, kind: HudKind, value: u8) -> bool {
        let level = match kind {
            HudKind::Brightness => &mut self.state.brightness,
            HudKind::BlueLight => &mut self.state.blue_light,
            HudKind::Volume if self.headphones => &mut self.state.volume_hp,
            HudKind::Volume => &mut self.state.volume,
            HudKind::Rewind | HudKind::Sunlight => return false,
        };
        let moved = *level != value;
        *level = value;
        if let (HudKind::Brightness, Some(power)) = (kind, &mut self.power) {
            power.set_backlight(value + 1);
        }
        if moved {
            self.persist_soon();
        }
        moved
    }

    fn remember_volume(&mut self) {
        if self.vol_before.len() == 2 {
            self.vol_before.remove(0);
        }
        self.vol_before
            .push((self.level(), self.muted(), self.now()));
    }

    fn mute_toggle(&mut self) {
        let now = self.now();
        if let Some((volume, muted, _)) = self
            .vol_before
            .iter()
            .find(|(_, _, at)| now.saturating_sub(*at) <= MUTE_CHORD_MS)
            .copied()
        {
            *self.level_mut() = volume;
            *self.muted_mut() = muted;
        }
        self.vol_before.clear();
        let muted = !self.muted();
        *self.muted_mut() = muted;
        self.hud
            .show(HudKind::Volume, self.output_volume(), muted, now);
        self.persist_soon();
    }

    fn hud_value(&self, kind: HudKind, value: u8) -> u8 {
        match kind {
            HudKind::Volume => self.output_volume(),
            _ => value,
        }
    }

    pub fn show_rewind(&mut self, fill: u8) {
        let now = self.now();
        self.hud.show(HudKind::Rewind, fill, false, now);
    }

    pub fn hide_rewind(&mut self) {
        self.hud.release_rewind();
    }

    pub fn set_ff(&mut self, ff: FfState) {
        self.hud.set_ff(ff);
    }

    pub fn ff_badge(&self) -> Option<Icon> {
        self.hud.badge()
    }

    pub fn blue_light(&self) -> u8 {
        self.state.blue_light
    }

    pub fn saturation(&self) -> u8 {
        self.state.saturation
    }

    pub fn contrast(&self) -> u8 {
        self.state.contrast
    }

    pub fn brightness(&self) -> u8 {
        self.state.brightness
    }

    pub fn dim(&self) -> u8 {
        self.state.dim
    }

    pub fn brightness_level(&self) -> u8 {
        DIM_MAX - self.state.dim.min(DIM_MAX) + self.state.brightness
    }

    pub fn volume(&self) -> u8 {
        self.level()
    }

    fn level(&self) -> u8 {
        if self.headphones {
            self.state.volume_hp
        } else {
            self.state.volume
        }
    }

    fn level_mut(&mut self) -> &mut u8 {
        if self.headphones {
            &mut self.state.volume_hp
        } else {
            &mut self.state.volume
        }
    }

    pub fn headphones(&self) -> bool {
        self.headphones
    }

    pub fn muted(&self) -> bool {
        if self.headphones {
            self.state.muted_hp
        } else {
            self.state.muted
        }
    }

    fn muted_mut(&mut self) -> &mut bool {
        if self.headphones {
            &mut self.state.muted_hp
        } else {
            &mut self.state.muted
        }
    }

    pub fn output_volume(&self) -> u8 {
        if self.muted() {
            0
        } else {
            self.level().min(self.volume_cap())
        }
    }

    /// slotPlus 3.4: the loudest the volume goes: a locked Kid Mode's limit, or all the way.
    fn volume_cap(&self) -> u8 {
        match self.kid_locked() {
            true => slot_store::volume_cap(&self.state),
            false => VOLUME_MAX,
        }
    }

    /// slotPlus 3.4: System → Mono Sound.
    pub fn mono(&self) -> bool {
        self.state.mono
    }

    pub fn hud_icon(&self) -> Icon {
        self.hud.glyph()
    }

    pub fn now(&self) -> Millis {
        self.clock as Millis
    }

    fn flick(&mut self, step: fn(&mut Polaroids)) {
        if let Some(p) = &mut self.polaroids {
            step(p);
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.clock += dt as f64 * 1000.0;
        self.tick_stylus(dt);
        if std::mem::take(&mut self.kid_toast_due) {
            self.hud.toast(Toast::KidUnlocked, self.now());
        }
        self.lock_kid_on_close();
        self.music_dark_ends();
        self.beat_lid_awake();
        self.take_eject_write(false);
        if self.name_pending && self.shelf_platform.face.is_some() {
            self.name_pending = false;
            self.shelf_named = Some(self.now());
        }
        self.timers();
        // slotPlus 3.4: the cart switcher's Recents slides as the shelf would, and a swap's
        // chosen cart goes in once the shelf has reached it.
        if self.switcher.is_some() {
            self.shelves[RECENTS_AT].1.update(dt);
            self.peek_tick();
        }
        self.swap_tick();
        self.swap_home_tick();
        self.poll_link();
        self.poll_ble();
        self.keep_ble_warm();
        self.poll_invites();
        self.sync_prejoin();
        self.settle_switch();
        self.sync_bottom_backlight();
        let now = self.now();
        self.tick_move(now);
        let lead = match (&self.edit, self.move_view(now)) {
            (Some(crate::editing::Edit::MovingGame { .. }), Some((_, cam))) => {
                self.shelf().index as f32 - cam
            }
            _ => 0.0,
        };
        self.shelf_mut().set_lead(lead);
        if let Some((l, start)) = &self.leaving {
            if now.saturating_sub(*start) > Self::leaving_ms(l) {
                self.leaving = None;
            }
        }
        let ready = self.core_faces_ready();
        if let Some(picker) = &mut self.core_picker {
            if picker.waiting() && (ready || picker.waited(now) >= FACES_WAIT_MS) {
                picker.start(now);
            }
        }
        if self.core_picker.is_some_and(|p| p.finished(now)) {
            self.core_picker = None;
        }
        if let Some(picker) = &mut self.hold_picker {
            if picker.waiting() && (ready || picker.waited(now) >= FACES_WAIT_MS) {
                picker.start(now);
            }
        }
        if self.hold_picker.is_some_and(|p| p.finished(now)) {
            self.hold_picker = None;
        }
        if !self.on_shelf() {
            self.shelf_mut().release_hold();
            self.press = None;
        }
        if let Phase::Unwrap { stem } = &self.phase {
            if self.unwrap_scene.is_none_or(|s| s.done(now)) {
                let stem = stem.clone();
                self.finish_unwrap(&stem);
            }
        }
        let mut touched = false;
        let at = self.shelf_at;
        // A cart that came out upside down turns back over before it is
        // back on the shelf.
        let turn_back = match self.seated_cart().is_some_and(slot_ui::inserts_turned) {
            true => TURN_S,
            false => 0.0,
        };
        // slotPlus (GKD): a memory pack comes back out of its adapter before it is on the
        // shelf again.
        let turn_back =
            match self.seated_cart().is_some_and(|c| self.adapter_of(c).is_some()) {
                true => DOCK_S,
                false => turn_back,
            };
        let fly = self.ds_fly_rates();
        let clicks = self.cart_clicks();
        // slotPlus (GKD): a memory pack or 32X cart clicks into its adapter too, as it comes
        // to rest there, before the two go in together.
        let docks_at = self
            .seated_cart()
            .is_some_and(|c| self.adapter_of(c).is_some())
            .then(|| -DOCK_S * (1.0 - slot_ui::DOCK_SEATED) - Sfx::Insert.lead());
        let next = match &mut self.phase {
            Phase::Shelf => {
                let shelf = &mut self.shelves[at].1;
                shelf.tick(now);
                shelf.update(dt);
                None
            }
            Phase::Unwrap { .. } => {
                self.shelves[at].1.update(dt);
                None
            }
            Phase::Inserting {
                cart,
                t,
                core_ready,
                resumed,
                ..
            } => {
                let was = *t;
                *t += match *t < SEATED_AT {
                    true => dt * fly.0,
                    false => dt,
                };
                let at = SEATED_AT - clicks.0.lead() * fly.0;
                touched = !*resumed && was < at && *t >= at;
                if let Some(at) = docks_at {
                    touched |= !*resumed && was < at && *t >= at;
                }
                (*t >= INSERT_S && *core_ready).then(|| Phase::Playing {
                    cart: std::mem::take(cart),
                })
            }
            Phase::Ejecting { t, .. } => {
                if self.screen <= 0.0 {
                    let was = *t;
                    *t += match *t >= 0.0 {
                        true => dt * fly.1,
                        false => dt,
                    };
                    let at = clicks.2 - clicks.1.lead() * fly.1;
                    touched = was < at && *t >= at;
                }
                (*t >= EJECT_S + turn_back).then_some(Phase::Shelf)
            }
            _ => None,
        };
        if touched {
            self.sfx = Some(match self.phase {
                Phase::Ejecting { .. } => clicks.1,
                _ => clicks.0,
            });
        }
        if let Some(phase) = next {
            if matches!(self.phase, Phase::Ejecting { .. }) && self.two_panels && self.ds_seated() {
                self.ds_landed = Some(self.clock);
            }
            self.phase = phase;
            self.refused_from = None;
            // slotPlus (GKD): a cart switched to Snes9x for want of firmware goes back in.
            if matches!(self.phase, Phase::Shelf) && std::mem::take(&mut self.firmware_relaunch) {
                self.insert(false);
                return;
            }
            if matches!(self.phase, Phase::Shelf) {
                if let Some(seat) = self.invite_return.take() {
                    self.sit(seat);
                }
                self.land_for_kid();
                // slotPlus 3.4: the old cart is back on Recents: the shelf glides to the chosen
                // one while the slots change, and then it goes in (`swap_tick`).
                let now = self.now();
                if let Some(swap) = self.swap.as_mut().filter(|s| s.landed.is_none()) {
                    swap.landed = Some(now);
                    let to = swap.to;
                    self.shelves[RECENTS_AT].1.glide_to(to);
                }
            }
            let seated = match &self.phase {
                Phase::Playing { cart } => Some(cart.clone()),
                _ => None,
            };
            if seated.is_none() {
                self.link_loaded = None;
            }
            self.record_cart(seated);
            if let Some(heard) = self.join_later.take() {
                if self.seated().is_some() {
                    self.join_host(heard);
                }
            }
        }
        self.step_screen(dt);
        self.step_footer(dt);
    }

    fn step_screen(&mut self, dt: f32) {
        self.blank_s = match self.blank_panel() {
            Some(_) => self.blank_s + dt,
            None => 0.0,
        };
        let lit = matches!(self.phase, Phase::Playing { .. } | Phase::Polaroids { .. })
            || self.powering_up();
        let step = if lit {
            dt / POWER_ON_S
        } else {
            -dt / POWER_OFF_S
        };
        self.screen = (self.screen + step).clamp(0.0, 1.0);
        let docked = matches!(
            self.phase,
            Phase::Shelf | Phase::Inserting { .. } | Phase::Ejecting { .. }
        );
        let sliding = matches!(
            self.phase,
            Phase::Inserting { .. }
                | Phase::Playing { .. }
                | Phase::Polaroids { .. }
                | Phase::Ejecting { .. }
        );
        let reach = if sliding { dt / POWER_ON_S } else { 1.0 };
        self.lift = match docked {
            true => (self.lift - reach).max(0.0),
            false => (self.lift + reach).min(1.0),
        };
    }

    fn step_footer(&mut self, dt: f32) {
        let shown = match &self.phase {
            Phase::Playing { .. } => self.in_game_menu_shown(),
            Phase::QuickMenu { row } => {
                self.footer = 1.0;
                self.footer_row = Some(*row);
                return;
            }
            Phase::Ejecting { .. } => {
                self.footer = match self.screen > 0.0 {
                    true => (self.footer + dt / POWER_OFF_S).min(1.0),
                    false => 1.0,
                };
                self.footer_row = None;
                return;
            }
            _ => {
                self.footer = 0.0;
                self.footer_row = None;
                return;
            }
        };
        if let Some(row) = shown {
            self.footer_row = Some(row);
        }
        let target = if shown.is_some() { 1.0 } else { 0.0 };
        let step = dt / FOOTER_SLIDE_S;
        self.footer = if target > self.footer {
            (self.footer + step).min(target)
        } else {
            (self.footer - step).max(target)
        };
        if self.footer == 0.0 {
            self.footer_row = None;
        }
    }

    fn menu_footer_offset(&self) -> f32 {
        (1.0 - ease(self.footer)) * MOUTH_H
    }

    fn footer_on_carousel_canvas(&self) -> bool {
        !self.framed_panel() || !self.shows_game()
    }

    pub fn screen_footer(&self) -> f32 {
        if matches!(self.phase, Phase::Ejecting { .. })
            && self.screen > 0.0
            && self.footer_on_carousel_canvas()
        {
            MOUTH_H * ease(self.footer)
        } else {
            0.0
        }
    }

    pub fn set_panel(&mut self, panel: (u32, u32)) {
        self.panel = panel;
    }

    fn legend_y(&self) -> f32 {
        self.canvas().h - MOUTH_H
    }

    pub fn wallpaper_size(&self) -> (u32, u32) {
        let c = Canvas::of(self.panel);
        (c.w as u32, c.h as u32)
    }

    pub fn game_bezel_size(&self) -> (u32, u32) {
        let c = self.canvas();
        match slot_gfx::framed(self.panel) {
            true => (c.w as u32, c.h as u32),
            false => (OUT_W, OUT_H),
        }
    }

    pub fn shows_game(&self) -> bool {
        if matches!(self.phase, Phase::Playing { .. }) && self.in_game_menu_shown().is_some() {
            return false;
        }
        if self.powering_up() {
            return true;
        }
        match &self.phase {
            Phase::Playing { .. } | Phase::Polaroids { .. } => true,
            Phase::Ejecting { .. } => self.overlay_slide() > 0.0,
            Phase::Doze { cart } => cart.is_some(),
            _ => false,
        }
    }

    pub fn canvas(&self) -> Canvas {
        Canvas::of(self.panel)
    }

    pub fn set_sp_strip(&mut self, tex: Option<TexId>) {
        self.sp_strip = tex;
    }

    fn draw_sp_strip(&self, out: &mut Vec<Draw>) {
        let slide = self.overlay_slide();
        // A stretched game filling a 4:3 panel covers where the SP frame would sit.
        let shown = self.shows_game()
            && self.sp_frame()
            && self.framed_panel()
            && !self.game_fills_panel()
            && slide > 0.0;
        let Some(tex) = self.sp_strip.filter(|_| shown) else {
            return;
        };
        let canvas = self.canvas();
        let drop =
            slot_gfx::lifted_rect(self.panel, slide).1 as f32 * canvas.h / self.panel.1 as f32;
        out.push(Draw::Tex {
            x: 0.0,
            y: drop,
            w: canvas.w,
            h: canvas.h,
            tex,
            alpha: 1.0,
        });
    }

    pub fn overlay_slide(&self) -> f32 {
        match &self.phase {
            Phase::Ejecting { t, .. } => ((-t - (EJECT_HOLD_S - POWER_ON_S)) / POWER_ON_S)
                .clamp(0.0, 1.0)
                .min(self.eject_overlay),
            Phase::Playing { .. } | Phase::Polaroids { .. } | Phase::Doze { cart: Some(_) } => {
                self.lift
            }
            _ => 0.0,
        }
    }

    fn framed_panel(&self) -> bool {
        slot_gfx::framed(self.panel)
    }

    /// Whether the running game fills a 4:3 panel edge to edge rather than
    /// sitting in its 3:2 window above the SP frame. A stretched game does,
    /// once its screen is fully on, except on the Game Boy and Game Boy
    /// Color, which keep 1.7.0's stretch, and a game turned on its side,
    /// which always shows its whole buffer.
    pub fn game_fills_panel(&self) -> bool {
        self.framed_panel()
            && self.video_mode == VideoMode::Stretch
            && !matches!(self.platform, Platform::Gb | Platform::Gbc)
            && !self.portrait()
            && matches!(self.phase, Phase::Playing { .. })
            && self.screen >= 1.0
    }

    fn draw_powering(&self, out: &mut Vec<Draw>) {
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: self.canvas().h,
            colour: [0.0, 0.0, 0.0, 1.0],
        });
        if self.panel_lit() && self.screen > 0.0 {
            out.push(Draw::Game);
        }
    }

    fn powering_up(&self) -> bool {
        matches!(self.phase, Phase::Inserting { t, resumed: false, .. } if t >= INSERT_S)
    }

    pub fn blank_panel(&self) -> Option<[u8; 3]> {
        let waiting = self.powering_up()
            || (matches!(self.phase, Phase::Playing { .. }) && self.blank_s > 0.0);
        if self.game_ready || !waiting {
            return None;
        }
        let lit = match self.playing_platform() {
            Platform::Gb => [0x9b, 0xa5, 0x82],
            _ => [0xe6, 0xe4, 0xda],
        };
        let k = (self.blank_s / BLANK_WARM_S).min(1.0);
        let level = BLANK_DIM + (1.0 - BLANK_DIM) * (1.0 - (1.0 - k) * (1.0 - k));
        Some(lit.map(|c| (c as f32 * level) as u8))
    }

    fn panel_lit(&self) -> bool {
        self.game_ready || self.blank_panel().is_some()
    }

    pub fn screen_power(&self) -> f32 {
        self.screen
    }

    pub fn set_game_ready(&mut self, ready: bool) {
        self.game_ready = ready;
    }

    pub fn game_ready(&self) -> bool {
        self.game_ready
    }

    pub fn game_visible(&self) -> bool {
        self.panel_lit() && self.screen > 0.0
    }

    pub fn tick_ms(&mut self, now: Millis) {
        self.clock = self.clock.max(now as f64);
        self.timers();
    }

    fn timers(&mut self) {
        self.drive_tick();
        self.daisy_tick();
        // slotPlus 3.4: a language stepped to but not confirmed is forgotten off its row.
        if self.language_pending.is_some() && self.quick_menu() != Some(QuickRow::Language) {
            self.language_pending = None;
        }
        self.spin_tick();
        let on = self.selected_cart().map(|c| (c.platform, c.stem.clone()));
        if on != self.rested_on {
            self.rested_on = on;
            self.rested_at = self.now();
        }
        self.game_screen_tick();
        self.turbo_tick();
        self.new_hover_tick();
        self.step_ra_scan();
        self.step_server();
        self.step_set_print();
        self.monthly_tick();
        self.take_art_events();
        self.take_romm_events();
        self.romm_tick(self.now());
        self.shelf_tick(self.now());
        self.take_update_events();
        self.play_hold();
        self.wipe_hold();
        self.delete_hold();
        self.clean_all_tick();
        self.tear_step();
        self.repeat_held_dir();
        self.take_shot_list();
        if self.radio_bye.is_some_and(|at| self.now() >= at) {
            self.radio_down();
        }
        if self.shot_writer.take_failures() > 0 {
            self.hud.toast(Toast::ShotFailed, self.now());
        }
        let (now, canvas) = (self.now(), self.canvas());
        if let Some(v) = &mut self.shot_viewer {
            v.tick(now, canvas);
        }
        let offer = self.undo_label();
        if let Some(p) = &mut self.polaroids {
            p.set_undo(offer);
        }
        if let Some(row @ (QuickRow::UndoSave | QuickRow::UndoLoad | QuickRow::UndoReset)) =
            self.in_game_menu
        {
            if self.in_game_hidden().contains(&row) {
                self.in_game_menu = Some(QuickRow::Resume);
            }
        }
        if self.doze_expired() {
            self.on_doze_timeout();
        }
        self.settle_loading_mark();
        if self.now() >= self.autosave_at.min(self.resume_at) {
            self.autosave();
        }
        if self.now() >= self.card_check_at {
            self.card_check_at = self.now() + CARD_CHECK_MS;
            self.card_read_only = self.power.as_ref().is_some_and(|p| p.card_read_only());
        }
        let failing = self.card_writes.failing() || self.card_read_only;
        if failing != self.hud.alarmed() {
            eprintln!(
                "slot: card: alarm {} (read-only {})",
                if failing { "on" } else { "off" },
                self.card_read_only
            );
            self.log_card(failing);
        }
        self.hud.set_alarm(failing, self.now());
        self.hud.set_alarm_toast(
            match (
                self.repair_possible() && !self.kid_locked(),
                self.charged_to_repair(),
            ) {
                (true, true) => Toast::CardRepair,
                (true, false) => Toast::CardRepairCharge,
                (false, _) => Toast::CardUnwritable,
            },
        );
        if self.now() >= self.battery_at {
            self.battery_at = self.now() + BATTERY_POLL_MS;
            self.battery = self.power.as_ref().and_then(|p| p.battery());
            if let Some(b) = self.battery {
                self.on_battery(b);
            }
        }
        if self.now() >= self.headphones_at {
            self.headphones_at = self.now() + HEADPHONES_POLL_MS;
            let on = self.power.as_ref().is_some_and(|p| p.headphones());
            if on != self.headphones {
                self.headphones = on;
                self.hud.set_headphones(on);
                let now = self.now();
                self.hud
                    .show(HudKind::Volume, self.output_volume(), self.muted(), now);
            }
        }
        if self.now() >= self.charge_at {
            self.charge_at = self.now() + CHARGE_POLL_MS;
            if let (Some(power), Some(b)) = (self.power.as_ref(), self.battery.as_mut()) {
                b.charge = power.charge();
            }
            let state = self.led_state();
            self.set_led(state);
        }
        if let Some(GameMenu::Linked {
            since,
            opened: false,
            ..
        }) = self.game_menu
        {
            if self.now().saturating_sub(since) >= LINKED_HOLD_MS {
                self.game_menu = None;
            }
        }
        if let Some(GameMenu::Unplug { since, .. }) = self.game_menu {
            if self.now().saturating_sub(since) >= UNPLUG_HOLD_MS {
                self.game_menu = None;
            }
        }
        if let Some(at) = self.link.as_ref().and_then(|s| s.lost_at) {
            if self.now().saturating_sub(at) >= LINK_LOST_MS {
                self.end_link();
            }
        }
    }

    pub fn led_state(&self) -> LedState {
        let Some(b) = self.battery else {
            return LedState::Running;
        };
        match b.charge {
            Charge::Charging => LedState::Charging,
            Charge::Full => LedState::Charged,
            _ if b.percent <= BATTERY_LOW => LedState::Low,
            _ => LedState::Running,
        }
    }

    fn set_led(&mut self, state: LedState) {
        if self.shutting_down() && state != LedState::Off {
            return;
        }
        if self.last_led == Some(state) {
            return;
        }
        self.last_led = Some(state);
        if let Some(power) = self.power.as_mut() {
            power.set_led(state);
        }
    }

    fn restock_recents(&mut self) {
        let carts: Vec<Cart> = match self.state.show_recents {
            true => self.recent_carts(),
            false => Vec::new(),
        };
        self.restock(RECENTS_AT, carts);
        self.mark_hearts();
    }

    /// The recent games still on the card, most recent first.
    fn recent_carts(&self) -> Vec<Cart> {
        self.state
            .recents
            .iter()
            .filter_map(|r| {
                self.carts()
                    .find(|c| c.platform == r.platform && c.stem == r.stem)
            })
            .cloned()
            .collect()
    }

    fn restock_favorites(&mut self) {
        let mut carts: Vec<Cart> = self
            .carts()
            .filter(|c| self.state.is_favorite(c.platform, &c.stem))
            .cloned()
            .collect();
        // slotPlus 3.4: Book-On and Play-On after the games.
        carts.sort_by(|a, b| {
            let key = |c: &Cart| {
                let audio = slot_store::music::is_music(c);
                (audio, slot_store::sort_key(&c.stem), c.platform as u8)
            };
            key(a).cmp(&key(b))
        });
        let index = self.shelves[FAVORITES_AT].1.index;
        self.restock(FAVORITES_AT, carts);
        let shelf = &mut self.shelves[FAVORITES_AT].1;
        if self.shelf_at == FAVORITES_AT && !shelf.carts.is_empty() {
            shelf.select(index.min(shelf.carts.len() - 1));
        }
        self.mark_hearts();
    }

    fn restock(&mut self, at: usize, carts: Vec<Cart>) {
        let stocked = &self.shelves[at].1.carts;
        if stocked.len() == carts.len()
            && stocked
                .iter()
                .zip(&carts)
                .all(|(a, b)| a.platform == b.platform && a.stem == b.stem)
        {
            return;
        }
        let old = self.shelves[at].1.restock(carts);
        self.orphaned.extend(old);
        let empty = self.shelves[at].1.carts.is_empty();
        if self.shelf_at == at && empty {
            self.shelf_at = self.fallback_shelf();
        }
    }

    fn toggle_favorite(&mut self) {
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        let (platform, stem) = (cart.platform, cart.stem.clone());
        self.state.toggle_favorite(platform, &stem);
        let shelf_at = self.shelf_at;
        self.restock_favorites();
        self.restock_all_games();
        if self.shelf_at != shelf_at {
            self.shelf_platform = slot_ui::Printed::default();
            self.slot_letter = None;
            self.shelf_named = None;
            self.name_pending = true;
        }
        self.persist();
    }

    fn forget_recent(&mut self) {
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        let (platform, stem) = (cart.platform, cart.stem.clone());
        self.state.forget(platform, &stem);
        let index = self.shelves[RECENTS_AT].1.index;
        self.restock_recents();
        let shelf = &mut self.shelves[RECENTS_AT].1;
        if self.shelf_at == RECENTS_AT && !shelf.carts.is_empty() {
            shelf.select(index.min(shelf.carts.len() - 1));
        } else {
            self.shelf_platform = slot_ui::Printed::default();
            self.slot_letter = None;
            self.shelf_named = None;
            self.name_pending = true;
        }
        self.persist();
    }

    fn record_cart(&mut self, cart: Option<String>) {
        let platform = self.seated_cart().map(|c| c.platform);
        if let (Some(stem), Some(platform)) = (&cart, platform) {
            let first = self.state.recents.first();
            if first.is_none_or(|r| r.platform != platform || r.stem != *stem) {
                let stem = stem.clone();
                self.state.played(platform, &stem);
                // slotPlus 3.4: during a cart swap the shelf behind is Recents, and a hidden
                // one emptied now would leave it on another system's shelf without the game;
                // `swap_home_tick` restocks it once the game is on its own shelf.
                if !self.swap_home {
                    self.restock_recents();
                }
                self.persist();
            }
        }
        if self.state.cart == cart && self.state.cart_platform == platform {
            return;
        }
        self.state.cart = cart;
        self.state.cart_platform = platform;
        self.persist();
    }

    fn persist(&self) {
        self.save_game_screen();
        let Some(root) = self.root.as_ref().filter(|_| self.server.is_none()) else {
            return;
        };
        self.state_writer.flush();
        let written = write_slot_state(root, &self.disk_state());
        if let Err(e) = &written {
            eprintln!("slot: slot.state: {e}");
        }
        self.card_writes.wrote("slot.state", &written);
    }

    fn persist_soon(&self) {
        if let Some(root) = self.root.as_ref().filter(|_| self.server.is_none()) {
            self.state_writer.save(root, &self.state);
        }
    }

    pub fn flush_state(&self) {
        self.state_writer.flush();
    }

    pub fn on_core_ready(&mut self) {
        let Phase::Inserting {
            cart, core_ready, ..
        } = &mut self.phase
        else {
            return;
        };
        *core_ready = true;
        let cart = cart.clone();
        self.retire_refused_resume(&cart);
    }

    fn retire_refused_resume(&mut self, stem: &str) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        if snapshot.resume_trusted() || self.resume_unread {
            return;
        }
        if !self.named_core {
            return;
        }
        let Some(root) = &self.root else {
            return;
        };
        if let Some(h) = self.pending_save.take() {
            let _ = h.join();
        }
        let ring = StateRing::new(root, self.platform, self.core, stem);
        match ring.retire_resume(&format_stamp(self.wall_secs())) {
            Ok(Some(to)) => eprintln!(
                "slot: resume: {} refused this state, moved it to {}",
                self.core.as_str(),
                to.display()
            ),
            Ok(None) => {}
            Err(e) => eprintln!("slot: resume: could not move the refused state aside: {e}"),
        }
    }

    pub fn on_core_failed(&mut self) {
        self.on_core_failed_because(None);
    }

    /// slotPlus (GKD): the core didn't take the game, `why` in its own words where it gave
    /// any. arqSNES refusing for want of a chip's firmware asks whether to play the cart on
    /// Snes9x, which needs none.
    pub fn on_core_failed_because(&mut self, why: Option<&str>) {
        let caught = self.seat();
        let Phase::Inserting { cart, .. } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        let file = why.and_then(missing_firmware);
        if let (Core::ArqSnes, Some(file), Some(platform)) = (self.core, file, self.seated_platform)
        {
            self.firmware_prompt = Some(MissingFirmware {
                stem: cart.clone(),
                platform,
                file,
            });
        }
        self.refuse_out(cart, caught);
    }

    fn refuse_out(&mut self, cart: String, caught: f32) {
        let t = (1.0 - caught) * EJECT_S;
        self.phase = Phase::Ejecting { cart, t };
        self.refused_from = Some(t);
    }

    pub fn refuse(&mut self) {
        self.refusal = Some(Refusal::started(self.now()));
    }

    pub fn refusal_active(&self, now: Millis) -> bool {
        self.refusal.is_some_and(|r| r.active(now))
    }

    /// How far a cart that goes in upside down has turned over: 0 on the
    /// shelf, 1 from just before it goes in until just after it comes out.
    pub fn turn(&self) -> f32 {
        if !self.seated_cart().is_some_and(slot_ui::inserts_turned) {
            return 0.0;
        }
        match &self.phase {
            Phase::Shelf => 0.0,
            Phase::Inserting { resumed: true, .. } => 1.0,
            Phase::Inserting { t, .. } => ((t + TURN_S) / TURN_S).clamp(0.0, 1.0),
            Phase::Ejecting { t, .. } => 1.0 - ((t - EJECT_S) / TURN_S).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    pub fn seat(&self) -> f32 {
        match &self.phase {
            Phase::Shelf => 0.0,
            Phase::Inserting { t, resumed, .. } => {
                if *resumed {
                    1.0
                } else {
                    (t / SEATED_AT).clamp(0.0, 1.0)
                }
            }
            Phase::Ejecting { t, .. } => 1.0 - (t / EJECT_S).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    pub fn expects_sound(&self) -> bool {
        matches!(
            self.phase,
            Phase::Inserting { resumed: false, .. } | Phase::Ejecting { .. }
        ) || self.pokedaisy_playing()
    }

    /// slotPlus 3.4: a PokeDaisy game keeps the audio output open. Its companion and quick menu
    /// send silence, and after 3 s of it the output was let go; opening it again as the game
    /// came back took long enough to lose up to half a second of the game's sound.
    fn pokedaisy_playing(&self) -> bool {
        self.playing_platform().is_pokedaisy() && matches!(self.phase, Phase::Playing { .. })
    }

    pub fn set_two_panels(&mut self, on: bool) {
        self.two_panels = on && cfg!(feature = "nds");
    }

    pub fn two_panels(&self) -> bool {
        self.two_panels
    }

    pub fn draw(&self, out: &mut Vec<Draw>) {
        self.draw_screen(crate::screen::Screen::Top, out);
    }

    pub fn draw_screen(&self, screen: crate::screen::Screen, out: &mut Vec<Draw>) {
        use crate::screen::Screen;
        let below = self.menu_on_bottom();
        let single = |out: &mut Vec<Draw>| {
            match self.server_frame() {
                Some((frame, tex)) => self.draw_server(&frame, &tex, out),
                None => self.draw_app(below, out),
            }
            self.draw_hand_off(out);
        };
        if !self.two_panels {
            if screen == Screen::Top {
                single(out);
                // slotPlus 3.4: MENU + R2's picture of everything drawn, menus and all.
                if self.whole_shot_wanted {
                    out.push(Draw::Capture);
                }
            }
            return;
        }
        let ds = self.ds_seated();
        let gaming = matches!(
            self.phase,
            Phase::Inserting { .. } | Phase::Playing { .. } | Phase::Ejecting { .. }
        );
        match (screen, below) {
            (Screen::Top, true) => self.draw_top_under_menu(out),
            (Screen::Bottom, true) => single(out),
            (Screen::Top, false) if self.ds_flying() => self.draw_ds_fling_top(out),
            (Screen::Bottom, false) if self.ds_flying() => self.draw_ds_fling_bottom(out),
            (Screen::Bottom, false) if self.ds_powering_on() => self.draw_ds_power_bottom(out),
            (Screen::Top, false) if ds => single(out),
            (Screen::Top, false) if gaming && self.screen > 0.0 && self.panel_lit() => {
                out.push(Draw::Game)
            }
            (Screen::Top, false) => self.draw_top_idle(out),
            (Screen::Bottom, false) if ds => {}
            (Screen::Bottom, false) if matches!(self.phase, Phase::Playing { .. }) => {}
            (Screen::Bottom, false) => {
                let from = out.len();
                single(out);
                let mut i = from;
                while i < out.len() {
                    if matches!(out[i], Draw::Game) {
                        out.remove(i);
                    } else {
                        i += 1;
                    }
                }
            }
        }
    }

    fn ds_fly_rates(&self) -> (f32, f32) {
        match self.two_panels && self.ds_seated() {
            true => (SEATED_AT / DS_INSERT_FLY_S, EJECT_S / DS_EJECT_FLY_S),
            false => (1.0, 1.0),
        }
    }

    fn cart_clicks(&self) -> (Sfx, Sfx, f32) {
        #[cfg(feature = "nds")]
        if self.two_panels && self.ds_seated() {
            return (Sfx::DsInsert, Sfx::DsEject, DS_PRESS_END * EJECT_S);
        }
        (Sfx::Insert, Sfx::Eject, Sfx::Eject.lead())
    }

    fn ds_flying(&self) -> bool {
        self.two_panels
            && self.ds_seated()
            && matches!(self.phase, Phase::Inserting { .. } | Phase::Ejecting { .. })
            && self.screen <= 0.0
            && self.seat() < 1.0
    }

    fn flying_stem(&self) -> Option<&str> {
        match &self.phase {
            Phase::Inserting { cart, .. } | Phase::Ejecting { cart, .. } => Some(cart),
            _ => None,
        }
    }

    fn ds_powering_on(&self) -> bool {
        self.two_panels
            && self.ds_seated()
            && matches!(
                self.phase,
                Phase::Inserting { .. } | Phase::Playing { .. } | Phase::Ejecting { .. }
            )
            && self.seat() >= 1.0
            && self.screen < 1.0
    }

    fn draw_ds_power_bottom(&self, out: &mut Vec<Draw>) {
        self.draw_background(out);
        draw_empty_slot(self.canvas(), self.slot_faces, out);
        self.draw_status_footer(out);
        if self.screen > 0.0 && self.panel_lit() {
            out.push(Draw::Game);
        }
    }

    fn ds_inserting(&self) -> bool {
        matches!(self.phase, Phase::Inserting { .. })
    }

    fn draw_ds_fling_top(&self, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        self.draw_background(out);
        slot_ui::draw_slot_back(canvas, self.top_slot_faces(), 1.0, out);
        let seat = self.seat();
        let placed = match self.ds_inserting() {
            true => ds_insert_top(seat),
            false => ds_eject_top(1.0 - seat),
        };
        if let (Some([dy, sx, sy]), Some(stem)) = (placed, self.flying_stem()) {
            if let Some((cart, face)) = self.shelf().find(stem) {
                let [x, y, w, h] = slot_ui::seated_rect(canvas, cart.platform);
                let (w2, h2) = (w * sx, h * sy);
                let foot = y + h + dy;
                self.draw_moving_cart(stem, face, [x + (w - w2) / 2.0, foot - h2, w2, h2], out);
            }
        }
        slot_ui::draw_slot_front(canvas, self.top_slot_faces(), 1.0, out);
        self.draw_status_footer(out);
    }

    fn ds_parted(&self) -> Option<f32> {
        let at = self.ds_landed?;
        let k = ((self.clock - at) / 1000.0) as f32 / DS_PART_S;
        (k < 1.0).then(|| 1.0 - ease(k.max(0.0)))
    }

    fn draw_ds_fling_bottom(&self, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        self.draw_background(out);
        let Some(stem) = self.flying_stem() else {
            return;
        };
        let seat = self.seat();
        let part = match self.ds_inserting() {
            true => ease((seat * DS_INSERT_FLY_S / DS_PART_S).clamp(0.0, 1.0)),
            false => 1.0,
        };
        self.shelf().draw_row_parted(canvas, Some(stem), part, out);
        let placed = match self.ds_inserting() {
            true => ds_insert_bottom(seat),
            false => ds_eject_bottom(1.0 - seat),
        };
        if let Some([lift, sx, sy]) = placed {
            if let Some((cart, face)) = self.shelf().find(stem) {
                let (rest, scale) = self.shelf().selected_at(canvas);
                let (cw, ch) = slot_ui::cart_box(cart.platform);
                let (w, h) = (cw as f32 * scale, ch as f32 * scale);
                let foot = slot_ui::foot_y(canvas, ch as f32);
                let (w2, h2) = (w * sx, h * sy);
                let at = foot - lift * (foot + 8.0);
                self.draw_moving_cart(stem, face, [rest + (w - w2) / 2.0, at - h2, w2, h2], out);
            }
        }
        draw_empty_slot(canvas, self.slot_faces, out);
        self.draw_status_footer(out);
    }

    fn draw_moving_cart(
        &self,
        stem: &str,
        face: Option<TexId>,
        rect: [f32; 4],
        out: &mut Vec<Draw>,
    ) {
        let [x, y, w, h] = rect;
        for tex in self.shelf().behind(stem).into_iter().flatten() {
            out.push(Draw::Tex {
                x,
                y,
                w,
                h,
                tex,
                alpha: 1.0,
            });
        }
        match face {
            Some(tex) => out.push(Draw::Tex {
                x,
                y,
                w,
                h,
                tex,
                alpha: 1.0,
            }),
            None => {
                let c = slot_ui::label_colour(&slot_ui::clean_label(stem));
                let colour = [
                    c[0] as f32 / 255.0,
                    c[1] as f32 / 255.0,
                    c[2] as f32 / 255.0,
                    1.0,
                ];
                out.push(Draw::Rect { x, y, w, h, colour });
            }
        }
    }

    fn draw_status_footer(&self, out: &mut Vec<Draw>) {
        draw_footer(
            self.canvas(),
            self.gauge(),
            self.bolt,
            self.shelf_clock,
            footer_ink(self.light()),
            out,
        );
    }

    fn draw_top_idle(&self, out: &mut Vec<Draw>) {
        self.draw_background(out);
        draw_empty_slot(self.canvas(), self.top_slot_faces(), out);
        draw_footer(
            self.canvas(),
            self.gauge(),
            self.bolt,
            self.shelf_clock,
            footer_ink(self.light()),
            out,
        );
    }

    fn sync_bottom_backlight(&mut self) {
        if !self.two_panels {
            return;
        }
        let lit = self.bottom_source() != BottomSource::Black;
        if self.bottom_lit == Some(lit) {
            return;
        }
        self.bottom_lit = Some(lit);
        if let Some(power) = &mut self.power {
            power.set_bottom_backlight(lit);
        }
    }

    pub fn bottom_source(&self) -> BottomSource {
        if !self.two_panels {
            return BottomSource::Black;
        }
        if self.menu_on_bottom() {
            return BottomSource::Compositor;
        }
        if self.ds_seated() && !self.ds_flying() && !self.ds_powering_on() {
            return BottomSource::DsScreen;
        }
        if matches!(self.phase, Phase::Playing { .. }) && !self.ds_seated() {
            return BottomSource::Black;
        }
        BottomSource::Compositor
    }

    fn ds_seated(&self) -> bool {
        #[cfg(feature = "nds")]
        {
            self.seated_cart()
                .is_some_and(|c| c.platform == Platform::Nds)
        }
        #[cfg(not(feature = "nds"))]
        {
            false
        }
    }

    fn menu_on_bottom(&self) -> bool {
        if !self.two_panels {
            return false;
        }
        let menu_phase = matches!(
            self.phase,
            Phase::QuickMenu { .. }
                | Phase::About
                | Phase::Networks { .. }
                | Phase::NetworkScan { .. }
                | Phase::NetworkPage { .. }
                | Phase::RommPair
                | Phase::Polaroids { .. }
                | Phase::SetClock { .. }
        );
        let in_game =
            matches!(self.phase, Phase::Playing { .. }) && self.in_game_menu_shown().is_some();
        menu_phase
            || in_game
            || self.game_menu.is_some()
            || self.keyboard.is_some()
            || self.fetch_art.is_some()
            || self.studio.is_some()
            || self.update.is_some()
            || self.repair_prompt
            || self.kid_prompt.is_some()
            || self.clean_all.is_some()
            || self.reset_prompt.is_some()
            || self.default_core_prompt.is_some()
            || self.firmware_prompt.is_some()
            || self.shelf_picker.is_some()
            || self.forget_prompt
            || self.delete_prompt
            || self.server_frame().is_some()
    }

    pub fn set_box_art(&mut self, faces: Option<BoxArtFaces>) {
        self.box_art = faces;
    }

    pub fn box_art(&self) -> Option<&BoxArtFaces> {
        self.box_art.as_ref()
    }

    pub fn top_previews_game(&self) -> bool {
        !self.ds_seated()
            && matches!(self.phase, Phase::Playing { .. })
            && self.in_game_menu_shown().is_some_and(|r| {
                r == QuickRow::PlayScreen || r.page() == &QuickRow::PLAY_SCREEN[..]
            })
    }

    fn draw_top_under_menu(&self, out: &mut Vec<Draw>) {
        if self.top_previews_game() {
            self.push_game(out);
            return;
        }
        let over_game = matches!(self.phase, Phase::Playing { .. }) && self.game_visible();
        match over_game {
            true => out.push(Draw::Game),
            false => self.draw_background(out),
        }
        #[cfg(feature = "nds")]
        {
            let art = self.box_art.as_ref().filter(|a| {
                self.seated_cart()
                    .is_some_and(|c| c.stem == a.stem && c.platform == a.platform)
            });
            slot_ui::BoxScreen {
                canvas: self.canvas(),
                boxed: art.and_then(|a| a.boxed),
                logo: art.and_then(|a| a.logo),
                over_game,
            }
            .draw(out);
        }
        match self.seated_cart().filter(|_| self.ds_seated()) {
            Some(cart) => self.draw_seated_mouth(&cart.stem, out),
            None => draw_empty_slot(self.canvas(), self.top_slot_faces(), out),
        }
        draw_footer(
            self.canvas(),
            self.gauge(),
            self.bolt,
            self.shelf_clock,
            footer_ink(self.light()),
            out,
        );
    }

    fn draw_app(&self, below: bool, out: &mut Vec<Draw>) {
        if self.shutting_down() {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: self.canvas().w,
                h: self.canvas().h,
                colour: [0.0, 0.0, 0.0, 1.0],
            });
            let which = if self.repairing {
                PowerChoice::Repair
            } else if self.restarting {
                PowerChoice::Restart
            } else {
                PowerChoice::PowerOff
            };
            if let Some((tex, w, h)) = self.shutdown_faces.get(which.index()).copied() {
                out.push(Draw::Tex {
                    x: self.canvas().centred(w as f32).floor(),
                    y: ((self.canvas().h as u32 - h) / 2) as f32,
                    w: w as f32,
                    h: h as f32,
                    tex,
                    alpha: 1.0,
                });
            }
            return;
        }
        if self.fetch_art.is_some() && !matches!(self.phase, Phase::Doze { .. }) {
            self.draw_fetch_art(out);
            return self.hud.draw(self.canvas(), self.now(), out);
        }
        if self.studio.is_some() && !matches!(self.phase, Phase::Doze { .. }) {
            self.draw_studio(out);
            return self.hud.draw(self.canvas(), self.now(), out);
        }
        if self.update.is_some() {
            return self.draw_update(out);
        }
        if self.repair_prompt {
            return self.draw_prompt(&self.repair_faces, out);
        }
        if self.kid_prompt.is_some() {
            return self.draw_prompt(&self.kid_faces, out);
        }
        if self.clean_all.is_some() {
            return self.draw_clean_all(out);
        }
        if let Some(row) = self.reset_prompt {
            return self.draw_prompt(&self.reset_prompt_faces(row), out);
        }
        if self.firmware_prompt.is_some() {
            if let (Some([title, d1, d2]), [cancel, switch]) =
                (self.default_core_text, &self.firmware_legends[..])
            {
                return self.draw_prompt(&[title, d1, d2, *cancel, *switch], out);
            }
        }
        if self.default_core_prompt.is_some() {
            if let (Some([title, d1, d2]), [cancel, change]) =
                (self.default_core_text, &self.default_core_legends[..])
            {
                return self.draw_prompt(&[title, d1, d2, *cancel, *change], out);
            }
        }
        if self.forget_prompt {
            return self.draw_prompt(&self.forget_faces, out);
        }
        if self.delete_prompt {
            return match self.shot_viewer {
                Some(_) => {
                    let mut faces = self.delete_shot_faces.clone();
                    if let Some(text) = self.delete_shot_text {
                        for (face, line) in faces.iter_mut().zip(text) {
                            *face = line;
                        }
                    }
                    self.draw_prompt(&faces, out)
                }
                None => self.draw_prompt(&self.delete_faces, out),
            };
        }
        match &self.phase {
            Phase::SetClock {
                picker, from_menu, ..
            } => {
                ClockScreen {
                    picker,
                    faces: self.clock_faces.as_ref(),
                    title: self.clock_title.filter(|_| !from_menu),
                    pointer: self.quick_menu_faces.as_ref().map(|q| q.pointer),
                    ground: self.menu_ground(),
                    canvas: self.canvas(),
                }
                .draw(out);
                slot_ui::draw_plugged_slot(self.canvas(), self.plugged_face, 1.0, out);
                self.draw_clock_legends(picker, *from_menu, out);
                return;
            }
            // slotPlus: the RetroAchievements page types its account on Slot's keyboard.
            Phase::QuickMenu { .. } if self.draw_keyboard_screen(out) => return,
            Phase::QuickMenu { row } => {
                QuickMenu {
                    row: *row,
                    hidden: &self.hidden_rows(),
                    seen: &self.seen_new,
                    alert: self.alert_rows(),
                    disabled: self.disabled_rows(),
                    // Controls are the same for every game, so from the shelf the
                    // turbo rows keep their own names.
                    ws_buttons: false,
                    pm_buttons: false,
                    bound: Some(&self.bound_faces()),
                    description: self.description(*row),
                    values: QuickRow::ALL.map(|r| self.quick_value(r)),
                    achievements: self.quick_achievement_faces,
                    clock: self.quick_clock_faces,
                    wallpaper: self.quick_wallpaper_faces,
                    networks: self.quick_network_faces,
                    romm: self.quick_romm_faces,
                    kid_shelf: self.quick_kid_shelf_faces,
                    nickname: self.quick_nickname_faces,
                    language: self.quick_language_faces,
                    faces: self.quick_menu_faces.as_ref(),
                    ground: self.menu_ground(),
                    palette: self.quick_palette_faces,
                    gba_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gba)],
                    gb_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gb)],
                    gbc_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gbc)],
                    extra_bezels: [
                        Platform::Ws,
                        Platform::Lynx,
                        Platform::Gg,
                        Platform::Ngp,
                        Platform::Tg16,
                        Platform::Nds,
                    ]
                    .map(|p| self.quick_bezel_faces[bezel_slot(p)]),
                    bezel: None,
                    gba_overlay: self.quick_overlay_faces[overlay_slot(Platform::Gba)],
                    gb_overlay: self.quick_overlay_faces[overlay_slot(Platform::Gb)],
                    gbc_overlay: self.quick_overlay_faces[overlay_slot(Platform::Gbc)],
                    overlay: None,
                    over_game: false,
                    footer_top: self.canvas().h,
                    canvas: self.canvas(),
                }
                .draw(out);
                if !self.two_panels {
                    slot_ui::draw_corners(
                        self.canvas(),
                        self.gauge(),
                        self.hud_bolt,
                        self.shelf_clock,
                        out,
                    );
                }
                self.draw_tint_peek(out);
            }
            Phase::Shelf if self.keyboard.is_some() => self.draw_networks(out),
            Phase::Shelf | Phase::Unwrap { .. } => {
                self.draw_background(out);
                let openness = self
                    .core_picker_shown()
                    .map(|p| p.openness(self.now()))
                    .or_else(|| self.hold_picker_shown().map(|p| p.openness(self.now())));
                match (openness, self.selected_stem()) {
                    (Some(openness), Some(stem)) => {
                        let open = ease(openness);
                        let dim = 1.0 + (CORE_PICKER_DIM - 1.0) * open;
                        self.shelf().draw_row(
                            self.canvas(),
                            Some(stem),
                            0.0,
                            CORE_PICKER_RECEDE * open,
                            dim,
                            out,
                        );
                        draw_empty_slot(self.canvas(), self.slot_now(), out);
                    }
                    _ => {
                        if self.edit.is_some() {
                            self.draw_picking(out);
                        } else if self.draw_leaving(out)
                            || self.draw_pressing(out)
                            || self.draw_deleting(out)
                            || self.draw_daisy_ask(out)
                        {
                        } else if let Some(part) = self.ds_parted() {
                            self.shelf().draw_row_parted(self.canvas(), None, part, out);
                            draw_empty_slot(self.canvas(), self.slot_faces, out);
                        } else if self.swap_slide().is_some() {
                            // slotPlus 3.4: a swap's slots slide past each other.
                            self.shelf().draw_row(
                                self.canvas(),
                                None,
                                self.shelf_shake(),
                                0.0,
                                1.0,
                                out,
                            );
                            self.draw_swap_slot(out);
                        } else if !self.draw_unwrap(out) {
                            self.shelf().draw(
                                self.canvas(),
                                self.shelf_shake(),
                                self.slot_now(),
                                out,
                            );
                            self.draw_wipe(out);
                            self.draw_tear(out);
                        }
                        let name_alpha = match &self.edit {
                            None | Some(crate::editing::Edit::Selecting { .. }) => {
                                self.slot_name_alpha()
                            }
                            Some(_) => 0.0,
                        };
                        self.draw_drive(out);
                        slot_ui::draw_slot_title(
                            self.canvas(),
                            self.shelf_platform,
                            name_alpha,
                            out,
                        );
                        slot_ui::draw_slot_title(
                            self.canvas(),
                            self.shelf_title,
                            self.title_alpha(),
                            out,
                        );
                    }
                }
                if self.edit.is_some() && self.core_picker_shown().is_none() {
                    slot_ui::draw_plugged_slot(self.canvas(), self.plugged_face, 1.0, out);
                    self.draw_picking_legends(out);
                    self.draw_heading(out);
                } else if !self.swapping() && !self.delete_asking() && !self.daisy_picking() {
                    draw_footer(
                        self.canvas(),
                        self.gauge(),
                        self.bolt_now(),
                        self.shelf_clock,
                        footer_ink(self.band_light()),
                        out,
                    );
                    if self.wifi_up() {
                        slot_ui::draw_wifi_icon(self.canvas(), self.gauge(), self.wifi_face(), out);
                    }
                    self.draw_kid_icon(out);
                    self.draw_delete_hint(out);
                }
                // slotPlus 3.4: Add Game to PokeDaisy's reel fading in, and its legends.
                self.draw_daisy(out);
                if let Some(icon) = self.achievement_sync {
                    slot_ui::draw_footer_sync(self.canvas(), self.shelf_clock, icon, out);
                }
                if self.core_picker_shown().is_none()
                    && self.hold_picker_shown().is_none()
                    && !self.swapping()
                {
                    self.draw_trophy(out);
                }
                if let Some(picker) = self.core_picker_shown() {
                    let lift = lift_of(picker.openness(self.now()));
                    slot_ui::draw_plugged_slot(self.canvas(), self.plugged_face, lift, out);
                }
                // slotPlus (GKD): a card turned over in place has its legends along the foot,
                // as the core picker's are, so the footer is cleared for them the same way.
                if let Some(picker) = self
                    .hold_picker_shown()
                    .filter(|_| slot_ui::opens_in_place())
                {
                    let open = ease(picker.openness(self.now()));
                    slot_ui::draw_plugged_slot(self.canvas(), self.plugged_face, open, out);
                }
            }
            Phase::About => {
                slot_ui::draw_menu_ground(self.canvas(), self.menu_ground(), out);
                draw_sticker(self.canvas(), self.sticker_face, out);
                slot_ui::draw_sticker_credits(
                    self.canvas(),
                    self.sticker_face,
                    self.sticker_credits,
                    out,
                );
                self.draw_menu_footer(out);
                return;
            }
            Phase::Networks { .. } | Phase::NetworkScan { .. } | Phase::NetworkPage { .. } => {
                self.draw_networks(out);
                return self.hud.draw(self.canvas(), self.now(), out);
            }
            Phase::RommPair => {
                self.draw_pair(out);
                return self.hud.draw(self.canvas(), self.now(), out);
            }
            Phase::Inserting { .. } if self.powering_up() && self.framed_panel() => {
                self.draw_powering(out)
            }
            Phase::Inserting { cart, .. } if self.powering_up() => {
                self.draw_background(out);
                self.chrome(cart, 0.0, out);
            }
            Phase::Inserting { cart, resumed, .. } => {
                if !resumed {
                    self.draw_background(out);
                    self.shelf()
                        .draw_row(self.canvas(), Some(cart), 0.0, self.seat(), 1.0, out);
                }
                self.chrome(cart, 0.0, out);
            }
            Phase::Ejecting { .. }
                if self.framed_panel() && (self.shows_game() || self.screen > 0.0) =>
            {
                self.draw_powering(out)
            }
            Phase::Playing { .. } if self.framed_panel() && self.screen < 1.0 => {
                self.draw_powering(out)
            }
            Phase::Ejecting { cart, .. } => {
                self.draw_background(out);
                self.shelf()
                    .draw_row(self.canvas(), Some(cart), 0.0, self.seat(), 1.0, out);
                self.chrome(cart, 0.0, out);
            }
            Phase::Playing { cart } if self.screen < 1.0 => {
                self.draw_background(out);
                self.chrome(cart, 0.0, out);
            }
            Phase::Playing { .. } if below && !self.ds_seated() => self.draw_background(out),
            Phase::Playing { .. } => {
                self.push_game(out);
                self.draw_stylus(out);
            }
            Phase::Polaroids { .. } if self.guide.is_some() => {
                if let Some((g, _)) = &self.guide {
                    g.draw(
                        self.canvas(),
                        self.gauge(),
                        self.hud_bolt,
                        self.shelf_clock,
                        out,
                    );
                }
            }
            Phase::Polaroids { .. } if self.shot_viewer.is_some() => {
                if let Some(v) = &self.shot_viewer {
                    v.draw(
                        self.canvas(),
                        self.gauge(),
                        self.hud_bolt,
                        self.shelf_clock,
                        out,
                    );
                }
            }
            Phase::Polaroids { .. } => {
                self.push_game(out);
                if let Some(p) = &self.polaroids {
                    p.draw_photo(self.canvas(), out);
                    self.draw_sp_strip(out);
                    p.draw_chrome(
                        self.canvas(),
                        self.gauge(),
                        self.hud_bolt,
                        self.shelf_clock,
                        out,
                    );
                }
            }
            Phase::Doze { .. } => {
                out.push(Draw::Rect {
                    x: 0.0,
                    y: 0.0,
                    w: self.canvas().w,
                    h: self.canvas().h,
                    colour: [0.0, 0.0, 0.0, 1.0],
                });
                self.draw_sp_strip(out);
                return;
            }
        }
        if !matches!(self.phase, Phase::Polaroids { .. }) {
            self.draw_sp_strip(out);
        }
        if self.shot_wanted && matches!(self.phase, Phase::Playing { .. }) && self.game_visible() {
            out.push(Draw::Capture);
        }
        if let (Some(row), Phase::Playing { .. }, true) =
            (self.in_game_menu_shown(), &self.phase, self.screen >= 1.0)
        {
            let hidden = self.in_game_hidden();
            let bound = self.bound_faces();
            QuickMenu {
                row,
                bound: Some(&bound),
                description: self.description(row),
                hidden: &hidden,
                seen: &self.seen_new,
                alert: self.alert_rows(),
                disabled: &[],
                ws_buttons: self.ws_buttons(),
                pm_buttons: self.playing_platform() == Platform::Pm && self.seated_cart().is_some(),
                values: QuickRow::ALL.map(|r| self.quick_value(r)),
                achievements: [None; 8],
                clock: None,
                wallpaper: None,
                networks: None,
                romm: [None; 6],
                kid_shelf: None,
                nickname: None,
                language: None,
                faces: self.quick_menu_faces.as_ref(),
                ground: None,
                palette: self.quick_palette_faces,
                gba_bezel: None,
                gb_bezel: None,
                gbc_bezel: None,
                extra_bezels: [None; 6],
                bezel: self.quick_bezel_faces[bezel_slot(self.playing_platform())],
                gba_overlay: None,
                gb_overlay: None,
                gbc_overlay: None,
                overlay: self.quick_overlay_faces[overlay_slot(self.playing_platform())],
                over_game: true,
                footer_top: self.canvas().h - MOUTH_H + self.menu_footer_offset(),
                canvas: self.canvas(),
            }
            .draw(out);
            if row.page() == QuickRow::PLAY_SCREEN && !self.two_panels {
                self.draw_scope_note(out);
            }
            if row.page() != QuickRow::PLAY_SCREEN && !self.two_panels {
                slot_ui::draw_corners(
                    self.canvas(),
                    self.gauge(),
                    self.hud_bolt,
                    self.shelf_clock,
                    out,
                );
            }
        }
        self.draw_menu_footer(out);
        self.draw_close_footer(out);
        if let Some(picker) = self.core_picker_shown() {
            self.draw_core_picker(&picker, out);
        }
        if let Some(picker) = self.hold_picker_shown() {
            self.draw_hold_picker(&picker, out);
        }
        self.draw_shelf_picker(out);
        self.draw_switcher(out);
        if let Some(menu) = self.game_menu {
            self.draw_game_menu(menu, out);
        }
        if let (Some(card), Some(faces)) = (&self.invite, self.invite_faces) {
            let kind = card.heard.advert.kind;
            let faces = InviteFaces {
                art: self.link_sprites.map(|s| match kind {
                    LinkKind::Cable => (s.plug_join, kind),
                    LinkKind::Wireless => (s.adapter, kind),
                }),
                ..faces
            };
            let canvas = self.canvas();
            crate::invite_card::draw_invite_card(out, &faces, (canvas.w as u32, canvas.h as u32));
        }
        self.hud.draw(self.canvas(), self.now(), out);
    }

    pub fn screen_shake(&self) -> f32 {
        self.shake_at(self.now())
    }

    pub fn shake_at(&self, now: Millis) -> f32 {
        self.shake_when(matches!(self.phase, Phase::Playing { .. }), now)
    }

    pub fn shelf_shake(&self) -> f32 {
        self.shake_when(self.on_shelf() && !self.picker_open(), self.now())
    }

    fn shake_when(&self, mine: bool, now: Millis) -> f32 {
        if !mine {
            return 0.0;
        }
        self.refusal.map_or(0.0, |r| r.offset(now))
    }

    fn push_game(&self, out: &mut Vec<Draw>) {
        if self.game_visible() {
            out.push(Draw::Game);
        }
    }

    pub fn placeholder_bezel(&self) -> Option<[f32; 4]> {
        self.table_panel().then_some(PLACEHOLDER_BEZEL)
    }

    fn table_panel(&self) -> bool {
        let c = self.canvas();
        (c.w as u32, c.h as u32) != (OUT_W, OUT_H) && !slot_gfx::framed(self.panel)
    }

    fn draw_menu_footer(&self, out: &mut Vec<Draw>) {
        // The keyboard draws its own legends and slot.
        if self.keyboard.is_some() && matches!(self.phase, Phase::QuickMenu { .. }) {
            return;
        }
        let carousel = matches!(self.phase, Phase::QuickMenu { .. } | Phase::About);
        let dy = if carousel {
            0.0
        } else {
            self.menu_footer_offset()
        };
        let start = out.len();
        let row = match &self.phase {
            Phase::Playing { cart } if self.footer > 0.0 => {
                let row = self.in_game_menu_shown().or(self.footer_row);
                match row.is_some_and(QuickRow::binds) {
                    true => slot_ui::draw_plugged_slot(self.canvas(), self.plugged_now(), 1.0, out),
                    false => self.draw_seated_mouth(cart, out),
                }
                row
            }
            Phase::QuickMenu { row } if row.binds() => {
                slot_ui::draw_plugged_slot(self.canvas(), self.plugged_now(), 1.0, out);
                Some(*row)
            }
            Phase::QuickMenu { row } => {
                draw_empty_slot(self.canvas(), self.slot_now(), out);
                Some(*row)
            }
            Phase::About => {
                draw_empty_slot(self.canvas(), self.slot_now(), out);
                self.draw_about_legend(out);
                return;
            }
            _ => return,
        };
        shift_down(&mut out[start..], dy);
        if let Some(row) = row {
            self.draw_menu_legends(row, self.legend_y() + dy, out);
        }
    }

    fn draw_close_footer(&self, out: &mut Vec<Draw>) {
        let Phase::Ejecting { cart, .. } = &self.phase else {
            return;
        };
        if !self.footer_on_carousel_canvas() {
            return;
        }
        let start = out.len();
        if self.framed_panel() && self.screen > 0.0 {
            self.draw_seated_mouth(cart, out);
        }
        draw_footer(
            self.canvas(),
            self.gauge(),
            self.bolt_now(),
            self.shelf_clock,
            footer_ink(self.band_light()),
            out,
        );
        if self.wifi_up() {
            slot_ui::draw_wifi_icon(self.canvas(), self.gauge(), self.wifi_face(), out);
        }
        self.draw_kid_icon(out);
        shift_down(&mut out[start..], self.menu_footer_offset());
    }

    fn draw_seated_mouth(&self, stem: &str, out: &mut Vec<Draw>) {
        let Some((cart, face)) = self.shelf().find(stem) else {
            return;
        };
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        SlotChrome {
            cart,
            face,
            rest,
            scale,
            seat: 1.0,
            turn: self.turn(),
            alert: None,
            dim: 0.0,
            screen: 0.0,
            game: false,
            over: true,
            behind: self.shelf().behind(stem),
            slot: self.slots_for(cart).0,
            under: self.slots_for(cart).1,
            dock: self.dock_for(cart, 1.0),
            canvas: self.canvas(),
        }
        .draw(out);
        if self.nes_slot_shown() {
            slot_ui::draw_power_light_at(self.canvas(), self.power_light_at(), 1.0, out);
            if Self::is_disk(cart) && self.drive_slot.is_some() {
                slot_ui::draw_drive_lamp(self.canvas(), 1.0, out);
            }
        }
    }

    fn draw_prompt(&self, faces: &[(TexId, u32, u32)], out: &mut Vec<Draw>) {
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: self.canvas().h,
            colour: [0.0, 0.0, 0.0, 1.0],
        });
        let [lines @ .., no, yes] = faces else {
            return;
        };
        let gaps = REPAIR_GAP * lines.len().saturating_sub(1) as u32;
        let total = lines.iter().map(|l| l.2).sum::<u32>() + gaps;
        let mut y = ((self.canvas().h as u32).saturating_sub(total) / 2) as f32;
        for &(tex, w, h) in lines {
            out.push(Draw::Tex {
                x: self.canvas().centred(w as f32).floor(),
                y,
                w: w as f32,
                h: h as f32,
                tex,
                alpha: 1.0,
            });
            y += (h + REPAIR_GAP) as f32;
        }
        self.draw_side_legend((no.0, no.1), false, self.legend_y(), out);
        self.draw_side_legend((yes.0, yes.1), true, self.legend_y(), out);
    }

    fn draw_about_legend(&self, out: &mut Vec<Draw>) {
        let Some(faces) = &self.quick_menu_faces else {
            return;
        };
        let [back, _, _, _, restart, ..] = match self.legends_light() {
            true => faces.legend_light,
            false => faces.legend,
        };
        self.draw_side_legend(back, false, self.legend_y(), out);
        self.draw_side_legend(restart, true, self.legend_y(), out);
    }

    fn draw_menu_legends(&self, row: QuickRow, y: f32, out: &mut Vec<Draw>) {
        let Some(faces) = &self.quick_menu_faces else {
            return;
        };
        let [back, change, open, resume, _, set, clear, reset] = match self.legends_light() {
            true => faces.legend_light,
            false => faces.legend,
        };
        if row.binds() {
            let legends = match self.page_is_default(row) {
                true => vec![back, clear, set],
                false => vec![back, reset, clear, set],
            };
            self.draw_spread_legends(&legends, y, 1.0, out);
            return;
        }
        if row.page() == QuickRow::ACHIEVEMENT_SETS {
            // While it runs, B stops it; after, B goes back. Nothing to open or change.
            let stop = self
                .fetch_legends
                .map(|l| l[usize::from(self.legends_light())][2])
                .filter(|_| self.ra_scan_running());
            self.draw_side_legend(stop.unwrap_or(back), false, y, out);
            if let Some(refresh) = self
                .ra_refresh_legend
                .map(|l| l[usize::from(self.legends_light())])
                .filter(|_| self.ra_can_refresh())
            {
                self.draw_side_legend(refresh, true, y, out);
            }
            return;
        }
        let left = match row.page() == QuickRow::PLAY {
            true => resume,
            false => back,
        };
        self.draw_side_legend(left, false, y, out);
        // Cheevo Mode has only Casual, so there is nothing to change; a greyed-out row
        // has nothing to open.
        if row == QuickRow::RaMode || self.disabled_rows().contains(&row) {
            return;
        }
        let right = if row.opens() { open } else { change };
        self.draw_side_legend(right, true, y, out);
    }

    fn draw_clock_legends(&self, picker: &ClockPicker, from_menu: bool, out: &mut Vec<Draw>) {
        let (Some(faces), Some(clock)) = (&self.quick_menu_faces, self.clock_legends) else {
            return;
        };
        let [back, change, open, ..] = match self.legends_light() {
            true => faces.legend_light,
            false => faces.legend,
        };
        let [done, turn, page, edit, select, finish] = clock[self.light() as usize];
        let back = if from_menu { back } else { finish };
        let legends = match (picker.highlighted(), picker.editing(), picker.row()) {
            (Some(_), _, _) => vec![back, page, select],
            (None, true, _) => vec![back, turn, done],
            (None, false, ClockRow::Date | ClockRow::Time) => vec![back, edit],
            (None, false, ClockRow::Zone) => vec![back, open],
            (None, false, ClockRow::Clock | ClockRow::NetworkTime) => vec![back, change],
        };
        self.draw_spread_legends(&legends, self.legend_y(), 1.0, out);
    }

    fn draw_spread_legends(
        &self,
        legends: &[(TexId, u32)],
        y: f32,
        alpha: f32,
        out: &mut Vec<Draw>,
    ) {
        let alphas = vec![alpha; legends.len()];
        self.draw_spread_legends_each(legends, y, &alphas, out);
    }

    fn draw_spread_legends_each(
        &self,
        legends: &[(TexId, u32)],
        y: f32,
        alphas: &[f32],
        out: &mut Vec<Draw>,
    ) {
        let seen = |w: u32| w.saturating_sub(HINT_EDGE) as f32;
        let room = self.canvas().w - 2.0 * LINK_LEGEND_EDGE;
        let gap =
            (room - legends.iter().map(|l| seen(l.1)).sum::<f32>()) / (legends.len() - 1) as f32;
        let mut x = LINK_LEGEND_EDGE;
        for (&(tex, w), &alpha) in legends.iter().zip(alphas) {
            out.push(Draw::Tex {
                x: x.round(),
                y,
                w: w as f32,
                h: MOUTH_H,
                tex,
                alpha,
            });
            x += seen(w) + gap;
        }
    }

    fn draw_picking(&self, out: &mut Vec<Draw>) {
        use crate::editing::Edit;
        let Some(edit) = &self.edit else {
            return;
        };
        let canvas = self.canvas();
        let now = self.now();
        match edit {
            Edit::Selecting { .. } => {
                let shelf = self.shelf();
                let turn = |i: usize| {
                    let c = &shelf.carts[i];
                    match edit.is_checked(c.platform, &c.stem) {
                        true => crate::editing::soft_jiggle(now, (i % 2) as f32 * 0.45),
                        false => 0.0,
                    }
                };
                shelf.draw_row_turned(canvas, None, 1.0, &turn, &|_| (0.0, 0.0, 1.0), out);
            }
            Edit::Choosing {
                games,
                at,
                choices,
                since,
                multi,
                ..
            } => {
                let slide = crate::editing::ease_in(crate::editing::progress(
                    now,
                    *since,
                    crate::editing::ENTER_SLIDE_MS,
                ));
                let move_ = crate::editing::ease_in_out(crate::editing::progress(
                    now,
                    *since,
                    crate::editing::ENTER_MOVE_MS,
                ));
                let fade = self.edit_fade();
                if move_ < 1.0 {
                    let hidden = match (multi, games.first()) {
                        (false, Some(g)) => Some(g.stem.as_str()),
                        _ => None,
                    };
                    self.draw_parted(hidden, slide * PART_PUSH, 1.0 - slide, out);
                }
                self.draw_dim_at(move_, out);
                let target = self.draw_choices(choices, *at, fade, out);
                let carousel =
                    crate::editing::layout(choices.len()) == crate::editing::Layout::Carousel;
                let picked_x = match self.glide {
                    Some((from, t)) if !carousel => {
                        from + (target - from)
                            * crate::editing::ease_out(crate::editing::progress(now, t, GLIDE_MS))
                    }
                    _ => target,
                };
                match (games.as_slice(), multi) {
                    ([one], false) => {
                        let float = self.float_rect(
                            one,
                            picked_x,
                            ADD_FLOAT_TOP + self.canvas().inset_y(),
                            ADD_FLOAT,
                        );
                        let rect = Self::lerp_rect(self.home_rect(one), float, move_);
                        self.draw_game_at(one, rect, 1.0, 0.0, out);
                    }
                    _ => self.draw_bundle_at(games, picked_x, out),
                }
            }
            Edit::Removing {
                last: true, since, ..
            } => {
                let e = crate::editing::ease_in_out(crate::editing::progress(
                    now,
                    *since,
                    crate::editing::ENTER_MOVE_MS,
                ));
                self.draw_dim_at(e, out);
                let shelf = self.shelf();
                let Some(cart) = shelf.carts.get(shelf.index) else {
                    return;
                };
                let (cw, ch) = slot_ui::cart_box(cart.platform);
                let s = 1.0 + (LAST_SCALE - 1.0) * e;
                let (w, h) = (cw as f32 * s, ch as f32 * s);
                let foot = slot_ui::foot_y(self.canvas(), ch as f32);
                let y = foot - ch as f32 + (ch as f32 - h) / 2.0 + LAST_DROP * e;
                shelf.draw_cart_at(shelf.index, [canvas.w / 2.0 - w / 2.0, y, w, h], out);
            }
            Edit::Removing { game, since, .. } => {
                let slide = crate::editing::ease_in(crate::editing::progress(
                    now,
                    *since,
                    crate::editing::ENTER_SLIDE_MS,
                ));
                let move_ = crate::editing::ease_in_out(crate::editing::progress(
                    now,
                    *since,
                    crate::editing::ENTER_MOVE_MS,
                ));
                let fade = self.edit_fade();
                if move_ < 1.0 {
                    self.draw_parted(
                        Some(game.stem.as_str()),
                        slide * PART_PUSH,
                        1.0 - slide,
                        out,
                    );
                }
                self.draw_dim_at(move_, out);
                let shelf_at = self.shelf_at;
                let around =
                    crate::editing::remove_stack(&self.shelf_games(shelf_at), self.shelf().index);
                let rise = (1.0 - fade) * ENTER_RISE;
                self.draw_stack(
                    &around,
                    canvas.w / 2.0,
                    REMOVE_BASE + rise,
                    STACK_PICKED,
                    fade,
                    0.0,
                    out,
                );
                let float = self.float_rect(
                    game,
                    canvas.w / 2.0,
                    REMOVE_FLOAT_TOP + self.canvas().inset_y(),
                    REMOVE_FLOAT,
                );
                self.draw_game_at(
                    game,
                    Self::lerp_rect(self.home_rect(game), float, move_),
                    1.0,
                    0.0,
                    out,
                );
            }
            Edit::MovingGame { hold, .. } => {
                let shelf = self.shelf();
                let held = shelf.index;
                let n = shelf.carts.len();
                let still = crate::editing::move_still(hold.as_ref(), now);
                let turn = |i: usize| match i == held {
                    true => crate::editing::soft_jiggle(now, 0.0) * still,
                    false => 0.0,
                };
                let (ahead, dir) = self.move_pass(now);
                let passed = (held as i32 + dir).rem_euclid(n.max(1) as i32) as usize;
                let (slide, dip, grow) = crate::editing::pass(ahead);
                let d = dir as f32;
                let shift = |i: usize| match i {
                    _ if dir == 0 || n < 2 => (0.0, 0.0, 1.0),
                    i if i == held => (d * ahead, 0.0, 1.0),
                    i if i == passed => (-d * slide, dip, grow),
                    _ => (0.0, 0.0, 1.0),
                };
                shelf.draw_row_turned(canvas, None, 1.0, &turn, &shift, out);
            }
            Edit::MovingCollection { row, at, since, .. } => {
                let gather = crate::editing::ease_in_out(crate::editing::progress(
                    now,
                    *since,
                    crate::editing::GATHER_MS,
                ));
                if gather < 1.0 {
                    self.draw_parted(None, 0.0, 1.0 - gather, out);
                }
                self.draw_dim_at(gather, out);
                let (held, cam) = self.move_view(now).unwrap_or((*at as f32, *at as f32));
                let (ahead, dir) = self.move_pass(now);
                let n = row.len() as i32;
                let passed = (*at as i32 + dir).rem_euclid(n.max(1));
                let (slide, dip, grow) = crate::editing::pass(ahead);
                let order = (0..row.len())
                    .filter(|&k| k != *at)
                    .chain(std::iter::once(*at));
                for k in order {
                    let name = &row[k];
                    let off = k as i32 - *at as i32;
                    let passing = dir != 0 && n > 1 && k as i32 == passed;
                    let Some(i) = self.collections.iter().position(|c| c.name == *name) else {
                        continue;
                    };
                    let games = self.stack_of(i);
                    let raw = match (off, passing) {
                        (0, _) => held - cam,
                        (_, true) => k as f32 - dir as f32 * slide - cam,
                        _ => k as f32 - cam,
                    };
                    let place = (raw + n as f32 / 2.0).rem_euclid(n as f32) - n as f32 / 2.0;
                    if place.abs() > 1.6 {
                        continue;
                    }
                    let cx = canvas.w / 2.0 + place * ROW_GAP;
                    let (scale, alpha, lift) = match off {
                        0 => (ROW_HELD, 1.0, ROW_LIFT),
                        _ => {
                            let a = place.abs().min(1.0);
                            let (dip, grow) = match passing {
                                true => (dip, grow),
                                false => (0.0, 1.0),
                            };
                            (
                                ROW_HELD * (1.0 + (ROW_SIDE - 1.0) * a) * grow,
                                1.0 + (ROW_SIDE_ALPHA - 1.0) * a,
                                dip,
                            )
                        }
                    };
                    self.draw_stack(
                        &games,
                        cx,
                        (ROW_BASE + self.canvas().inset_y()) + lift,
                        scale,
                        alpha * gather,
                        0.0,
                        out,
                    );
                    if off != 0 {
                        self.draw_name(
                            name,
                            false,
                            cx,
                            ROW_NAME_Y + self.canvas().inset_y(),
                            gather,
                            out,
                        );
                    }
                }
            }
        }
    }

    pub fn move_offset(&self) -> Option<f32> {
        self.move_view(self.now()).map(|(held, cam)| held - cam)
    }

    pub fn pressing(&self) -> bool {
        self.press.is_some()
    }

    fn draw_pressing(&self, out: &mut Vec<Draw>) -> bool {
        let Some((Btn::Y, since)) = self.press else {
            return false;
        };
        let t = self.now().saturating_sub(since);
        if t < crate::editing::JIGGLE_DELAY_MS
            || self.core_picker.is_some()
            || self.studio.is_some()
        {
            return false;
        }
        let shelf = self.shelf();
        let Some(cart) = shelf.carts.get(shelf.index) else {
            return false;
        };
        let canvas = self.canvas();
        let dim = crate::editing::neighbor_dim(t);
        shelf.draw_row(
            canvas,
            Some(cart.stem.as_str()),
            self.shelf_shake(),
            0.0,
            dim,
            out,
        );
        let (x, scale) = shelf.selected_at(canvas);
        let (cw, ch) = slot_ui::cart_box(cart.platform);
        let (w, h) = (cw as f32 * scale, ch as f32 * scale);
        let rect = [x, slot_ui::foot_y(self.canvas(), ch as f32) - h, w, h];
        let start = out.len();
        shelf.draw_cart_at(shelf.index, rect, out);
        slot_ui::turn_about(
            &mut out[start..],
            [x + w / 2.0, rect[1] + h / 2.0],
            crate::editing::hold_jiggle(t),
        );
        draw_empty_slot(canvas, self.slot_faces, out);
        true
    }

    /// slotPlus 3.3: the PICO-8 cart X is held on, shaking harder as the hold goes on, then
    /// falling apart into pixels, the rest of the shelf as it was.
    fn draw_deleting(&self, out: &mut Vec<Draw>) -> bool {
        let (Some(t), Some(deleting)) = (self.deleting_progress(), &self.deleting) else {
            return false;
        };
        let stem = match deleting {
            Deleting::Holding { stem, .. }
            | Deleting::Asking { stem }
            | Deleting::Crumbling { stem, .. } => stem,
        };
        let shelf = self.shelf();
        let Some(i) = shelf.carts.iter().position(|c| &c.stem == stem) else {
            return false;
        };
        if i != shelf.index {
            return false;
        }
        let cart = &shelf.carts[i];
        let canvas = self.canvas();
        shelf.draw_row(canvas, Some(stem), self.shelf_shake(), 0.0, 1.0, out);
        let (x, scale) = shelf.selected_at(canvas);
        let (cw, ch) = slot_ui::cart_box(cart.platform);
        let (w, h) = (cw as f32 * scale, ch as f32 * scale);
        let rect = [x, slot_ui::foot_y(canvas, ch as f32) - h, w, h];
        let mut layers = Vec::new();
        if matches!(deleting, Deleting::Asking { .. }) {
            // slotPlus 3.4: the cart in the light, the rest dimmed, and the question.
            self.draw_dim_at(1.0, out);
            shelf.draw_cart_at(i, rect, out);
            draw_empty_slot(canvas, self.slot_now(), out);
            if let Some((tex, w, _)) = self.delete_ask {
                slot_ui::draw_slot_title(canvas, slot_ui::Printed::new(tex, w), 1.0, out);
            }
            if let Some(faces) = self.delete_ask_legends {
                let ink = usize::from(self.band_light());
                self.draw_spread_legends(&faces[ink], self.legend_y(), 1.0, out);
            }
            return true;
        }
        if t < 1.0 {
            let (dx, dy, turn) = delete_shake(t, self.now());
            shelf.draw_cart_at(i, [rect[0] + dx, rect[1] + dy, w, h], &mut layers);
            slot_ui::turn_about(
                &mut layers,
                [x + dx + w / 2.0, rect[1] + dy + h / 2.0],
                turn,
            );
            out.extend(layers);
        } else {
            shelf.draw_cart_at(i, rect, &mut layers);
            out.extend(crumble(&layers, rect, t - 1.0));
        }
        draw_empty_slot(canvas, self.slot_now(), out);
        true
    }

    /// slotPlus 3.3: X Delete in the footer's right end beside the clock while a PICO-8
    /// cart is in front, X Deleting... while it's held, kept clear of the slot's mouth.
    fn draw_delete_hint(&self, out: &mut Vec<Draw>) {
        let holding = matches!(self.deleting, Some(Deleting::Holding { .. }));
        if !holding && (self.deleting.is_some() || !self.can_delete_selected()) {
            return;
        }
        let Some(faces) = self.delete_hint_faces else {
            return;
        };
        if self.can_edit_selected() {
            return self.draw_rename_hint(faces, holding, out);
        }
        let (tex, w) = faces[usize::from(self.band_light())][usize::from(holding)];
        let canvas = self.canvas();
        let right = canvas.w - slot_ui::FOOTER_MARGIN - self.shelf_clock.w as f32 - DELETE_GAP;
        let left = canvas.w / 2.0 + slot_ui::MOUTH_W / 2.0 + DELETE_GAP;
        let room = (right - left).max(0.0);
        let s = (room / w as f32).min(1.0);
        let (dw, dh) = (w as f32 * s, slot_ui::HINT_H as f32 * s);
        let y = slot_ui::footer_y(canvas) + (slot_ui::HINT_H as f32 - dh) / 2.0;
        out.push(Draw::Tex {
            x: (right - dw).round(),
            y: y.round(),
            w: dw,
            h: dh,
            tex,
            alpha: 1.0,
        });
    }

    /// slotPlus 3.4: with Rename & Delete on, X Rename at the top right, over the wallpaper:
    /// unseen until the cart in front has been left alone a while, then fading in, and gone
    /// at the next press. X Deleting... shows there in full while X is held.
    fn draw_rename_hint(&self, faces: [[(TexId, u32); 3]; 2], holding: bool, out: &mut Vec<Draw>) {
        let alpha = match holding {
            true => 1.0,
            false => self.rename_hint_alpha(),
        };
        if alpha <= 0.0 {
            return;
        }
        let (tex, w) = faces[usize::from(self.light())][if holding { 1 } else { 2 }];
        let canvas = self.canvas();
        let (dw, dh) = (w as f32, slot_ui::HINT_H as f32);
        out.push(Draw::Tex {
            x: (canvas.w - slot_ui::FOOTER_MARGIN - dw).round(),
            y: slot_ui::FOOTER_MARGIN.round(),
            w: dw,
            h: dh,
            tex,
            alpha,
        });
    }

    /// How far X Rename has faded in: 0 until the cart in front has had no press for
    /// `RENAME_HINT_AFTER_MS`.
    pub fn rename_hint_alpha(&self) -> f32 {
        if !self.can_edit_selected() || self.deleting.is_some() || self.spin.is_some() {
            return 0.0;
        }
        let rested = self.now().saturating_sub(self.rested_at);
        let shown = rested.saturating_sub(RENAME_HINT_AFTER_MS);
        (shown as f32 / RENAME_HINT_FADE_MS as f32).min(1.0)
    }

    fn draw_dim_at(&self, amount: f32, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        let [r, g, b, a] = EDIT_DIM;
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: canvas.h,
            colour: [r, g, b, a * amount],
        });
    }

    fn edit_fade(&self) -> f32 {
        use crate::editing::{ease_out, progress, Edit, ENTER_FADE_MS, ENTER_MOVE_MS};
        let since = match &self.edit {
            Some(Edit::Choosing { since, .. }) | Some(Edit::Removing { since, .. }) => *since,
            Some(Edit::MovingCollection { since, .. }) => {
                return ease_out(progress(self.now(), *since, crate::editing::GATHER_MS));
            }
            _ => return 1.0,
        };
        ease_out(progress(
            self.now(),
            since + ENTER_MOVE_MS - 40,
            ENTER_FADE_MS,
        ))
    }

    fn move_pass(&self, now: Millis) -> (f32, i32) {
        use crate::editing::Edit;
        let (hold, done) = match &self.edit {
            Some(Edit::MovingCollection { hold, done, .. })
            | Some(Edit::MovingGame { hold, done, .. }) => (hold, *done),
            _ => return (0.0, 0),
        };
        let Some(h) = hold else {
            return (0.0, 0);
        };
        let ahead = crate::editing::travel(h, now, 10_000) - done as f32;
        (ahead.clamp(0.0, 1.0), h.dir)
    }

    fn move_view(&self, now: Millis) -> Option<(f32, f32)> {
        use crate::editing::Edit;
        let (at, hold, done) = match &self.edit {
            Some(Edit::MovingCollection { at, hold, done, .. }) => (*at as f32, hold, *done),
            Some(Edit::MovingGame { hold, done, .. }) => (self.shelf().index as f32, hold, *done),
            _ => return None,
        };
        let Some(h) = hold else {
            return Some((at, at));
        };
        let dir = h.dir as f32;
        let start = at - dir * done as f32;
        let moved = crate::editing::travel(h, now, 10_000);
        let held = start + dir * moved;
        let trail = |m: f32| start + dir * (m - 1.0).max(0.0);
        let cam = match h.up {
            None => trail(moved),
            Some(up) => {
                let from = trail(crate::editing::travel(h, up, 10_000));
                let to = start + dir * crate::editing::travel(h, up + 60_000, 10_000);
                let settle = crate::editing::ease_in_out(crate::editing::progress(
                    now,
                    up,
                    crate::editing::CAMERA_MS,
                ));
                from + (to - from) * settle
            }
        };
        Some((held, cam))
    }

    fn shelf_games(&self, at: usize) -> Vec<Recent> {
        self.shelves[at]
            .1
            .carts
            .iter()
            .map(|c| Recent {
                platform: c.platform,
                stem: c.stem.clone(),
            })
            .collect()
    }

    fn stack_of(&self, i: usize) -> Vec<Recent> {
        crate::editing::stack_games(
            &self.collections[i],
            &self.shelf_games(self.collection_at(i)),
        )
    }

    fn choice_x(
        &self,
        layout: crate::editing::Layout,
        k: usize,
        at: usize,
        n: usize,
    ) -> Option<f32> {
        use crate::editing::Layout;
        let mid = self.canvas().w / 2.0;
        let off = match layout {
            Layout::Single => 0.0,
            Layout::Pair => [-PAIR_GAP, PAIR_GAP][k],
            Layout::Trio => [-TRIO_GAP, 0.0, TRIO_GAP][k],
            Layout::Carousel => {
                let n = n as i32;
                let mut off = k as i32 - at as i32;
                if off > n / 2 {
                    off -= n;
                }
                if off < -(n / 2) {
                    off += n;
                }
                if off.abs() > 2 {
                    return None;
                }
                off as f32 * ROW_GAP
            }
        };
        Some(mid + off)
    }

    fn draw_choices(
        &self,
        choices: &[crate::editing::Choice],
        at: usize,
        fade: f32,
        out: &mut Vec<Draw>,
    ) -> f32 {
        self.draw_choices_as(choices, at, fade, None, None, out)
    }

    fn draw_choices_as(
        &self,
        choices: &[crate::editing::Choice],
        at: usize,
        fade: f32,
        swap: Option<&(usize, Vec<Recent>)>,
        fresh: Option<(&str, f32)>,
        out: &mut Vec<Draw>,
    ) -> f32 {
        use crate::editing::{Choice, Layout};
        let layout = crate::editing::layout(choices.len());
        let rise = (1.0 - fade) * ENTER_RISE;
        let mid = self.canvas().w / 2.0;
        let slide = match (layout, self.glide) {
            (Layout::Carousel, Some((from, t))) => {
                (from - mid)
                    * (1.0
                        - crate::editing::ease_out(crate::editing::progress(
                            self.now(),
                            t,
                            GLIDE_MS,
                        )))
            }
            _ => 0.0,
        };
        let mut picked_x = mid;
        for (k, choice) in choices.iter().enumerate() {
            let Some(cx) = self.choice_x(layout, k, at, choices.len()) else {
                continue;
            };
            let cx = cx + slide;
            if cx < -ROW_GAP || cx > self.canvas().w + ROW_GAP {
                continue;
            }
            let picked = k == at;
            let (scale, alpha) = match (picked, layout) {
                (true, _) => (STACK_PICKED, 1.0),
                (false, Layout::Carousel) => (STACK_PICKED * ROW_SIDE, ROW_SIDE_ALPHA),
                (false, _) => (STACK_SIDE, STACK_SIDE_ALPHA),
            };
            if fade > 0.0 {
                match choice {
                    Choice::Collection(i) => {
                        let stack = match swap {
                            Some((k, before)) if k == i => before.clone(),
                            _ => self.stack_of(*i),
                        };
                        self.draw_stack(
                            &stack,
                            cx,
                            (STACK_BASE + self.canvas().inset_y()) + rise,
                            scale,
                            alpha * fade,
                            0.0,
                            out,
                        );
                    }
                    Choice::New => {
                        let solid = fresh.map_or(1.0, |(_, a)| a);
                        self.draw_new_stack(
                            cx,
                            (STACK_BASE + self.canvas().inset_y()) + rise,
                            scale,
                            alpha * fade * solid,
                            out,
                        )
                    }
                }
                let y = match picked {
                    true => PICKED_NAME_Y + self.canvas().inset_y(),
                    false => SIDE_NAME_Y + self.canvas().inset_y(),
                };
                let name = match (choice, fresh) {
                    (Choice::New, Some((name, _))) => name,
                    _ => self.choice_name(*choice),
                };
                self.draw_name(name, picked, cx, y + rise, fade, out);
            }
            if picked {
                picked_x = cx - slide;
            }
        }
        picked_x
    }

    fn float_rect(&self, g: &Recent, cx: f32, top: f32, scale: f32) -> [f32; 4] {
        let (cw, ch) = slot_ui::cart_box(g.platform);
        let (w, h) = (cw as f32 * scale, ch as f32 * scale);
        [cx - w / 2.0, top, w, h]
    }

    fn home_rect(&self, g: &Recent) -> [f32; 4] {
        let (cw, ch) = slot_ui::cart_box(g.platform);
        let (w, h) = (cw as f32, ch as f32);
        [
            self.canvas().w / 2.0 - w / 2.0,
            slot_ui::foot_y(self.canvas(), h) - h,
            w,
            h,
        ]
    }

    fn fresh_rect(&self, g: &Recent, cx: f32) -> [f32; 4] {
        let (cw, ch) = slot_ui::cart_box(g.platform);
        let (w, h) = (cw as f32 * STACK_PICKED, ch as f32 * STACK_PICKED);
        [
            cx - w / 2.0,
            (STACK_BASE + self.canvas().inset_y()) - (NEW_H + h) / 2.0,
            w,
            h,
        ]
    }

    fn front_rect(&self, g: &Recent, cx: f32) -> [f32; 4] {
        let (cw, ch) = slot_ui::cart_box(g.platform);
        let (w, h) = (cw as f32 * STACK_PICKED, ch as f32 * STACK_PICKED);
        [
            cx + STACK_SPREAD - w / 2.0,
            (STACK_BASE + self.canvas().inset_y()) - h,
            w,
            h,
        ]
    }

    fn draw_game_at(&self, g: &Recent, rect: [f32; 4], alpha: f32, turn: f32, out: &mut Vec<Draw>) {
        let Some((at, i)) = self.bundle_seat(g) else {
            return;
        };
        let start = out.len();
        self.shelves[at].1.draw_cart_faded(i, rect, alpha, out);
        slot_ui::turn_about(
            &mut out[start..],
            [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0],
            turn,
        );
    }

    fn draw_parted(&self, hidden: Option<&str>, push: f32, alpha: f32, out: &mut Vec<Draw>) {
        if alpha <= 0.0 {
            return;
        }
        let start = out.len();
        let canvas = self.canvas();
        self.shelf().draw_row(canvas, hidden, 0.0, 0.0, alpha, out);
        let mid = canvas.w / 2.0;
        for draw in &mut out[start..] {
            let dx = |x: f32, w: f32| if x + w / 2.0 < mid { -push } else { push };
            match draw {
                Draw::Rect { x, w, .. }
                | Draw::Tex { x, w, .. }
                | Draw::Part { x, w, .. }
                | Draw::Turned { x, w, .. } => {
                    *x += dx(*x, *w);
                }
                Draw::Quad { corners, .. } => {
                    let cx = corners.iter().map(|c| c[0]).sum::<f32>() / 4.0;
                    let d = if cx < mid { -push } else { push };
                    for c in corners {
                        c[0] += d;
                    }
                }
                _ => {}
            }
        }
    }

    fn lerp_rect(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
        [0, 1, 2, 3].map(|k| a[k] + (b[k] - a[k]) * t)
    }

    fn stack_rects(
        &self,
        games: &[Recent],
        cx: f32,
        base: f32,
        scale: f32,
    ) -> Vec<([f32; 4], f32)> {
        let s = scale / STACK_PICKED;
        let fan = [(-1.0, -STACK_TILT), (0.0, 0.0), (1.0, STACK_TILT)];
        games
            .iter()
            .take(3)
            .enumerate()
            .map(|(k, g)| {
                let slot = match games.len().min(3) {
                    1 => 1,
                    2 => [2, 0][k],
                    _ => [2, 1, 0][k],
                };
                let (side, tilt) = fan[slot];
                let (cw, ch) = slot_ui::cart_box(g.platform);
                let (w, h) = (cw as f32 * scale, ch as f32 * scale);
                let x = cx + side * STACK_SPREAD * s - w / 2.0;
                let dy = if side == 0.0 { -STACK_RAISE * s } else { 0.0 };
                ([x, base - h + dy, w, h], tilt)
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_stack(
        &self,
        games: &[Recent],
        cx: f32,
        base: f32,
        scale: f32,
        alpha: f32,
        wob: f32,
        out: &mut Vec<Draw>,
    ) {
        let rects = self.stack_rects(games, cx, base, scale);
        for (g, (rect, tilt)) in games.iter().zip(rects).rev() {
            self.draw_game_at(g, rect, alpha, tilt + wob, out);
        }
    }

    fn side_rect(&self, g: &Recent, side: f32) -> [f32; 4] {
        let (cw, ch) = slot_ui::cart_box(g.platform);
        let (w, h) = (cw as f32 * SIDE_SCALE, ch as f32 * SIDE_SCALE);
        let cx = self.canvas().w / 2.0 + side * SIDE_PITCH;
        [
            cx - w / 2.0,
            slot_ui::foot_y(self.canvas(), ch as f32) - h,
            w,
            h,
        ]
    }

    fn leaving_ms(l: &Leaving) -> Millis {
        use crate::editing::*;
        match l {
            Leaving::Added { .. } => {
                KEYS_OUT_MS + ADD_SLOT_MS + ADD_PAUSE_MS + HOME_MS + NEIGHBORS_IN_MS
            }
            Leaving::Backed { .. } => BACK_HOME_MS + NEIGHBORS_IN_MS,
            Leaving::Removed { .. } => REMOVE_RISE_MS + FAN_MS,
            Leaving::Kept { .. } => FAN_MS,
            Leaving::LastRemoved { .. } => REMOVE_RISE_MS + LAST_RISE_MS,
        }
    }

    fn draw_snap(
        &self,
        snap: &crate::editing::Edit,
        fade: f32,
        swap: Option<&(usize, Vec<Recent>)>,
        fresh: Option<(&str, f32)>,
        out: &mut Vec<Draw>,
    ) {
        if let crate::editing::Edit::Choosing { choices, at, .. } = snap {
            self.draw_choices_as(choices, *at, fade, swap, fresh, out);
        }
    }

    fn fresh_name(&self, snap: &crate::editing::Edit, i: usize) -> Option<&str> {
        match snap {
            crate::editing::Edit::Choosing { choices, at, .. } => match choices.get(*at) {
                Some(crate::editing::Choice::New) => {
                    self.collections.get(i).map(|c| c.name.as_str())
                }
                _ => None,
            },
            _ => None,
        }
    }

    pub fn exit_stack(&self) -> Option<Vec<String>> {
        match &self.leaving {
            Some((Leaving::Added { before, .. }, _)) => {
                Some(before.1.iter().map(|g| g.stem.clone()).collect())
            }
            _ => None,
        }
    }

    pub fn exit_cart(&self) -> Option<String> {
        match &self.leaving {
            Some((Leaving::Added { multi: true, .. }, _)) => None,
            Some((Leaving::Added { game, .. } | Leaving::Backed { game, .. }, _)) => {
                Some(game.stem.clone())
            }
            _ => None,
        }
    }

    fn draw_leaving(&self, out: &mut Vec<Draw>) -> bool {
        use crate::editing::*;
        let Some((leaving, start)) = &self.leaving else {
            return false;
        };
        let now = self.now();
        let t = now.saturating_sub(*start);
        let mid = self.canvas().w / 2.0;
        match leaving {
            Leaving::Added {
                snap,
                game,
                stack_x,
                multi,
                before,
            } => {
                let fresh = self.fresh_name(snap, before.0);
                let lead = match fresh {
                    Some(_) => KEYS_OUT_MS,
                    None => 0,
                };
                let start = &(*start + lead);
                let t = t.saturating_sub(lead);
                let float = self.float_rect(
                    game,
                    *stack_x,
                    ADD_FLOAT_TOP + self.canvas().inset_y(),
                    ADD_FLOAT,
                );
                let front = match fresh {
                    Some(_) => self.fresh_rect(game, *stack_x),
                    None => self.front_rect(game, *stack_x),
                };
                let pause_end = ADD_SLOT_MS + ADD_PAUSE_MS;
                let u = ease_in_out(progress(now, *start, ADD_SLOT_MS));
                let fresh = fresh.map(|n| (n, 1.0 - u));
                if t < pause_end {
                    self.draw_dim_at(1.0, out);
                    self.draw_snap(snap, 1.0, Some(before), fresh, out);
                    match (multi, snap) {
                        (true, crate::editing::Edit::Choosing { games, .. }) => {
                            let begin = out.len();
                            self.draw_bundle_at(games, *stack_x, out);
                            let (_, base) = self.bundle_frame(games);
                            let mid_y = ((ADD_FLOAT_TOP + self.canvas().inset_y()) + base) / 2.0;
                            let drop = u * (front[1] + front[3] / 2.0 - mid_y);
                            for d in &mut out[begin..] {
                                if let Draw::Tex { y, alpha, .. } = d {
                                    *y += drop;
                                    *alpha *= 1.0 - u.powi(3);
                                }
                            }
                        }
                        _ => {
                            self.draw_game_at(game, Self::lerp_rect(float, front, u), 1.0, 0.0, out)
                        }
                    }
                    if fresh.is_some() && now < *start {
                        let keys = 1.0 - ease_out(progress(now, *start - lead, lead));
                        let begin = out.len();
                        slot_ui::draw_menu_ground(self.canvas(), self.menu_ground(), out);
                        for d in &mut out[begin..] {
                            match d {
                                Draw::Part { alpha, .. } | Draw::Tex { alpha, .. } => {
                                    *alpha *= keys
                                }
                                Draw::Rect { colour, .. } => colour[3] *= keys,
                                _ => {}
                            }
                        }
                    }
                    return true;
                }
                let begin = *start + pause_end;
                let o = ease_out(progress(now, begin, OUT_MS));
                let c = ease_in_out(progress(now, begin, HOME_MS));
                self.draw_dim_at(1.0 - c, out);
                self.draw_snap(snap, 1.0 - o, Some(before), fresh, out);
                if *multi {
                    let n = ease_out(progress(now, begin, HOME_MS));
                    self.draw_parted(None, (1.0 - n) * PART_PUSH, 1.0, out);
                } else {
                    self.draw_neighbours_in(game, begin + HOME_MS - NEIGHBORS_LEAD_MS, out);
                    self.draw_game_at(
                        game,
                        Self::lerp_rect(front, self.home_rect(game), c),
                        1.0,
                        0.0,
                        out,
                    );
                }
            }
            Leaving::Backed {
                snap,
                game,
                float_x,
            } => {
                let o = ease_out(progress(now, *start, OUT_MS));
                let c = ease_in_out(progress(now, *start, BACK_HOME_MS));
                self.draw_dim_at(1.0 - c, out);
                self.draw_snap(snap, 1.0 - o, None, None, out);
                self.draw_neighbours_in(game, *start + BACK_HOME_MS - NEIGHBORS_LEAD_MS, out);
                let float = self.float_rect(
                    game,
                    *float_x,
                    ADD_FLOAT_TOP + self.canvas().inset_y(),
                    ADD_FLOAT,
                );
                self.draw_game_at(
                    game,
                    Self::lerp_rect(float, self.home_rect(game), c),
                    1.0,
                    0.0,
                    out,
                );
            }
            Leaving::Removed { game, around } => {
                let g = progress(now, *start, REMOVE_RISE_MS);
                let f = ease_in_out(progress(now, *start + REMOVE_RISE_MS - 40, FAN_MS));
                self.draw_dim_at(1.0 - f, out);
                self.draw_fan(around, mid, REMOVE_BASE, f, &[0.0, -1.0, 1.0], out);
                let mut float = self.float_rect(
                    game,
                    mid,
                    REMOVE_FLOAT_TOP + self.canvas().inset_y(),
                    REMOVE_FLOAT,
                );
                float[1] -= 150.0 * g * g;
                self.draw_game_at(game, float, 1.0 - ease_out(g), 0.0, out);
            }
            Leaving::Kept { game, around, last } => {
                let c = ease_in_out(progress(now, *start, FAN_MS));
                self.draw_dim_at(1.0 - c, out);
                self.draw_fan(around, mid, REMOVE_BASE, c, &[1.0, -1.0, f32::NAN], out);
                let home = self.home_rect(game);
                let from = match last {
                    true => {
                        let (w, h) = (home[2] * LAST_SCALE, home[3] * LAST_SCALE);
                        [
                            mid - w / 2.0,
                            home[1] + (home[3] - h) / 2.0 + LAST_DROP,
                            w,
                            h,
                        ]
                    }
                    false => self.float_rect(
                        game,
                        mid,
                        REMOVE_FLOAT_TOP + self.canvas().inset_y(),
                        REMOVE_FLOAT,
                    ),
                };
                self.draw_game_at(game, Self::lerp_rect(from, home, c), 1.0, 0.0, out);
            }
            Leaving::LastRemoved { game } => {
                let g = progress(now, *start, REMOVE_RISE_MS);
                let c = ease_in_out(progress(now, *start + REMOVE_RISE_MS - 80, LAST_RISE_MS));
                self.draw_dim_at(1.0 - c, out);
                self.draw_parted(None, 0.0, c, out);
                let home = self.home_rect(game);
                let (w, h) = (home[2] * LAST_SCALE, home[3] * LAST_SCALE);
                let rect = [
                    mid - w / 2.0,
                    home[1] + (home[3] - h) / 2.0 + LAST_DROP - 470.0 * g * g,
                    w,
                    h,
                ];
                self.draw_game_at(game, rect, 1.0 - ease_out(g), 0.0, out);
            }
        }
        true
    }

    fn draw_neighbours_in(&self, game: &Recent, from: Millis, out: &mut Vec<Draw>) {
        let now = self.now();
        if now < from {
            return;
        }
        let n = crate::editing::ease_out(crate::editing::progress(
            now,
            from,
            crate::editing::NEIGHBORS_IN_MS,
        ));
        self.draw_parted(Some(game.stem.as_str()), (1.0 - n) * PART_PUSH, 1.0, out);
    }

    fn draw_fan(
        &self,
        around: &[Recent],
        cx: f32,
        base: f32,
        f: f32,
        sides: &[f32],
        out: &mut Vec<Draw>,
    ) {
        let rects = self.stack_rects(around, cx, base, STACK_PICKED);
        for (k, (g, (rect, tilt))) in around.iter().zip(rects).enumerate().rev() {
            let side = sides.get(k).copied().unwrap_or(f32::NAN);
            if side.is_nan() {
                self.draw_game_at(g, rect, crate::editing::fan_fade(f), tilt, out);
                continue;
            }
            let to = match side == 0.0 {
                true => self.home_rect(g),
                false => self.side_rect(g, side),
            };
            self.draw_game_at(g, Self::lerp_rect(rect, to, f), 1.0, tilt * (1.0 - f), out);
        }
    }

    fn draw_new_stack(&self, cx: f32, base: f32, scale: f32, alpha: f32, out: &mut Vec<Draw>) {
        let s = scale / STACK_PICKED;
        let (w, h) = (NEW_W * s, NEW_H * s);
        let (x, y) = (cx - w / 2.0, base - h);
        let ink = [1.0, 1.0, 1.0, 0.66 * alpha];
        out.push(Draw::Rect {
            x,
            y,
            w,
            h,
            colour: [1.0, 1.0, 1.0, 0.06 * alpha],
        });
        let t = 3.0;
        let dash = 12.0 * s;
        let gap = 9.0 * s;
        let mut d = 0.0;
        while d < w {
            let len = dash.min(w - d);
            for yy in [y, y + h - t] {
                out.push(Draw::Rect {
                    x: x + d,
                    y: yy,
                    w: len,
                    h: t,
                    colour: ink,
                });
            }
            d += dash + gap;
        }
        let mut d = 0.0;
        while d < h {
            let len = dash.min(h - d);
            for xx in [x, x + w - t] {
                out.push(Draw::Rect {
                    x: xx,
                    y: y + d,
                    w: t,
                    h: len,
                    colour: ink,
                });
            }
            d += dash + gap;
        }
        let arm = 22.0 * s;
        out.push(Draw::Rect {
            x: cx - arm / 2.0,
            y: y + h / 2.0 - 2.0,
            w: arm,
            h: 4.0,
            colour: ink,
        });
        out.push(Draw::Rect {
            x: cx - 2.0,
            y: y + h / 2.0 - arm / 2.0,
            w: 4.0,
            h: arm,
            colour: ink,
        });
    }

    fn draw_name(
        &self,
        name: &str,
        picked: bool,
        cx: f32,
        y: f32,
        alpha: f32,
        out: &mut Vec<Draw>,
    ) {
        let Some(&(_, faces)) = self.name_faces.iter().find(|(n, _)| n == name) else {
            return;
        };
        let (tex, w, h) = faces[picked as usize];
        out.push(Draw::Tex {
            x: (cx - w as f32 / 2.0).round(),
            y,
            w: w as f32,
            h: h as f32,
            tex,
            alpha,
        });
    }

    fn draw_heading(&self, out: &mut Vec<Draw>) {
        let Some((tex, w, h)) = self.heading_face else {
            return;
        };
        out.push(Draw::Tex {
            x: (self.canvas().w / 2.0 - w as f32 / 2.0).round(),
            y: (HEADING_Y + self.canvas().inset_y()),
            w: w as f32,
            h: h as f32,
            tex,
            alpha: self.edit_fade(),
        });
    }

    pub fn edit_heading(&self) -> Option<(String, bool)> {
        use crate::editing::Edit;
        match self.edit.as_ref()? {
            Edit::Selecting { .. } => None,
            Edit::Choosing { .. } => Some((t("Add to which collection?").to_string(), false)),
            Edit::Removing {
                collection, last, ..
            } => {
                let name = &self.collections[*collection].name;
                Some(match last {
                    true => (tf("Remove last game from {name}?", &[("name", name)]), true),
                    false => (tf("Remove from {name}?", &[("name", name)]), false),
                })
            }
            Edit::MovingGame { .. } | Edit::MovingCollection { .. } => {
                self.moving().map(|m| (m, true))
            }
        }
    }

    pub fn set_heading_face(&mut self, face: Option<(TexId, u32, u32)>) {
        self.heading_face = face;
    }

    pub fn set_name_faces(&mut self, faces: Vec<NameFace>) {
        self.name_faces = faces;
    }

    pub fn name_face_names(&self) -> Vec<String> {
        self.collections
            .iter()
            .map(|c| c.name.clone())
            .chain(std::iter::once(t("New Collection").to_string()))
            .collect()
    }

    fn bundle_seat(&self, g: &Recent) -> Option<(usize, usize)> {
        let here = self
            .shelf()
            .carts
            .iter()
            .position(|c| c.platform == g.platform && c.stem == g.stem);
        if let Some(i) = here {
            return Some((self.shelf_at, i));
        }
        let at = self
            .shelves
            .iter()
            .position(|(r, _)| *r == Rack::Of(g.platform.shelf()))?;
        let i = self.shelves[at]
            .1
            .carts
            .iter()
            .position(|c| c.stem == g.stem && c.platform == g.platform)?;
        Some((at, i))
    }

    fn bundle_seats(&self) -> Vec<(usize, usize)> {
        let mut games = self
            .edit
            .as_ref()
            .map_or(Vec::new(), |e| self.edit_games(e));
        match self.leaving.as_ref().map(|(l, _)| l) {
            Some(Leaving::Added {
                snap, game, before, ..
            }) => {
                games.extend(self.edit_games(snap));
                games.push(game.clone());
                games.extend(before.1.iter().cloned());
            }
            Some(Leaving::Backed { snap, game, .. }) => {
                games.extend(self.edit_games(snap));
                games.push(game.clone());
            }
            Some(Leaving::Removed { game, around }) | Some(Leaving::Kept { game, around, .. }) => {
                games.push(game.clone());
                games.extend(around.iter().cloned());
            }
            Some(Leaving::LastRemoved { game }) => games.push(game.clone()),
            None => {}
        }
        let mut seats: Vec<(usize, usize)> =
            games.iter().filter_map(|g| self.bundle_seat(g)).collect();
        seats.sort();
        seats.dedup();
        seats
    }

    fn edit_games(&self, edit: &crate::editing::Edit) -> Vec<Recent> {
        use crate::editing::{Choice, Edit};
        let mut games: Vec<Recent> = Vec::new();
        match edit {
            Edit::Choosing {
                games: carried,
                choices,
                ..
            } => {
                games.extend(carried.iter().take(BUNDLE_MAX).cloned());
                for c in choices {
                    if let Choice::Collection(i) = c {
                        games.extend(self.stack_of(*i));
                    }
                }
            }
            Edit::Removing { game, .. } => {
                games.push(game.clone());
                games.extend(crate::editing::remove_stack(
                    &self.shelf_games(self.shelf_at),
                    self.shelf().index,
                ));
            }
            Edit::MovingCollection { row, .. } => {
                for name in row {
                    if let Some(i) = self.collections.iter().position(|c| c.name == *name) {
                        games.extend(self.stack_of(i));
                    }
                }
            }
            _ => {}
        }
        games
    }

    fn bundle_frame(&self, checked: &[Recent]) -> (f32, f32) {
        let shown = &checked[..checked.len().min(BUNDLE_MAX)];
        let room = slot_ui::cart_box(Platform::Gba).1 as f32 * BUNDLE_SCALE;
        let tallest = shown
            .iter()
            .map(|g| slot_ui::cart_box(g.platform).1 as f32)
            .fold(0.0, f32::max);
        let scale = match tallest > 0.0 {
            true => BUNDLE_SCALE.min(room / tallest),
            false => BUNDLE_SCALE,
        };
        (
            scale,
            (ADD_FLOAT_TOP + self.canvas().inset_y()) + tallest * scale,
        )
    }

    fn draw_bundle_at(&self, checked: &[Recent], mid: f32, out: &mut Vec<Draw>) {
        let shown = &checked[..checked.len().min(BUNDLE_MAX)];
        let n = shown.len();
        let (scale, base) = self.bundle_frame(checked);
        for (k, g) in shown.iter().enumerate() {
            let Some((at, i)) = self.bundle_seat(g) else {
                continue;
            };
            let shelf = &self.shelves[at].1;
            let (cw, ch) = slot_ui::cart_box(g.platform);
            let (w, h) = (cw as f32 * scale, ch as f32 * scale);
            let cx = mid + (k as f32 - (n as f32 - 1.0) / 2.0) * BUNDLE_SPREAD;
            shelf.draw_cart_at(i, [cx - w / 2.0, base - h, w, h], out);
        }
        if checked.len() > 1 {
            if let Some(((tex, w, h), _)) = self.count_badge {
                let x = mid + (n as f32 - 1.0) / 2.0 * BUNDLE_SPREAD + BUNDLE_BADGE_DX;
                out.push(Draw::Tex {
                    x: (x - w / 2.0).round(),
                    y: ((ADD_FLOAT_TOP + self.canvas().inset_y()) - BUNDLE_BADGE_LIFT).round(),
                    w,
                    h,
                    tex,
                    alpha: 1.0,
                });
            }
        }
    }

    fn draw_picking_legends(&self, out: &mut Vec<Draw>) {
        use crate::editing::Edit;
        let (Some(edit), Some(faces)) = (&self.edit, self.picking_faces) else {
            return;
        };
        let ink = self.light() as usize;
        let [cancel, select, unselect, back, add, keep, remove, drop] = faces[ink];
        match edit {
            Edit::Selecting { checked, .. } => {
                let shelf = self.shelf();
                let check = match shelf.carts.get(shelf.index) {
                    Some(c) if edit.is_checked(c.platform, &c.stem) => unselect,
                    _ => select,
                };
                let Some((add, _)) = self.add_faces else {
                    return;
                };
                let dim = match checked.is_empty() {
                    true => PICK_DIM_ALPHA,
                    false => 1.0,
                };
                self.draw_spread_legends_each(
                    &[cancel, check, add[ink]],
                    self.legend_y(),
                    &[1.0, 1.0, dim],
                    out,
                );
            }
            Edit::Choosing { .. } => {
                self.draw_spread_legends(&[back, add], self.legend_y(), self.edit_fade(), out)
            }
            Edit::Removing { .. } => {
                self.draw_spread_legends(&[keep, remove], self.legend_y(), self.edit_fade(), out)
            }
            Edit::MovingGame { .. } | Edit::MovingCollection { .. } => {
                self.draw_spread_legends(&[cancel, drop], self.legend_y(), 1.0, out)
            }
        }
    }

    pub fn picked_count(&self) -> Option<usize> {
        match self.edit.as_ref()? {
            crate::editing::Edit::Selecting { checked, .. } => Some(checked.len()),
            crate::editing::Edit::Choosing { games, .. } => Some(games.len()),
            _ => None,
        }
    }

    pub fn set_picking_faces(&mut self, faces: [[(TexId, u32); 8]; 2]) {
        self.picking_faces = Some(faces);
    }

    /// slotPlus 3.3: X Delete and X Deleting... (and, 3.4, X Rename), in dark and in light
    /// ink.
    pub fn set_delete_hint_faces(&mut self, faces: [[(TexId, u32); 3]; 2]) {
        self.delete_hint_faces = Some(faces);
    }

    /// slotPlus 3.4: what "Delete <name>?" asks, while it asks.
    pub fn delete_ask_text(&self) -> Option<String> {
        // slotPlus 3.4: Move or copy, for a game added to PokeDaisy, in the same place.
        if let Some(text) = self.daisy_ask_text() {
            return Some(text);
        }
        let Some(Deleting::Asking { stem }) = &self.deleting else {
            return None;
        };
        let cart = self.shelf().carts.iter().find(|c| &c.stem == stem)?;
        Some(slot_ui::lang::tf(
            "Delete {name}?",
            &[("name", &slot_ui::label_text(cart))],
        ))
    }

    pub fn set_delete_ask_face(&mut self, face: Option<(TexId, u32, u32)>) {
        self.delete_ask = face;
    }

    pub fn set_delete_ask_legend_faces(&mut self, faces: [[(TexId, u32); 2]; 2]) {
        self.delete_ask_legends = Some(faces);
    }

    pub fn delete_asking(&self) -> bool {
        matches!(self.deleting, Some(Deleting::Asking { .. }))
    }

    /// slotPlus 3.4: A deletes the cart; B, X or anything else that isn't a press keeps it.
    fn delete_ask_input(&mut self, action: Action) {
        let Some(Deleting::Asking { stem }) = self.deleting.clone() else {
            return;
        };
        match action {
            Action::GbaDown(Btn::A) => {
                self.deleting = Some(Deleting::Crumbling {
                    since: self.now(),
                    stem,
                });
            }
            Action::GbaDown(_) | Action::QuickMenu => self.deleting = None,
            _ => {}
        }
    }

    /// slotPlus 3.4: the keyboard, holding the cart's name on the shelf.
    fn open_rename(&mut self) {
        let Some(cart) = self.selected_cart().cloned() else {
            return;
        };
        let original = slot_ui::clean_label(&cart.stem);
        self.open_keyboard(
            slot_ui::lang::t("Rename"),
            Some(&original),
            KeyboardFor::CartName {
                platform: cart.platform,
                stem: cart.stem.clone(),
            },
            slot_ui::Layout::General,
            &slot_ui::label_text(&cart),
        );
    }

    /// slotPlus 3.4: the cart's new name, or its own again when the name is cleared or
    /// typed back as it was. Only the shelf's name and order change; its file stays.
    fn rename_cart(&mut self, platform: Platform, stem: &str, name: &str) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(cart) = self
            .carts()
            .find(|c| c.platform == platform && c.stem == stem)
            .cloned()
        else {
            return;
        };
        let name = name.trim();
        let own = name.is_empty() || name == slot_ui::clean_label(stem);
        if let Err(e) = slot_store::names::set(&root, &cart.rom, (!own).then_some(name)) {
            eprintln!("slot: rename {}: {e}", cart.rom.display());
            return self.refuse();
        }
        eprintln!("slot: renamed {} on the shelf", cart.rom.display());
        // Its printed label is drawn again under the new name, and it moves to its place.
        for (_, shelf) in &mut self.shelves {
            let at: Vec<usize> = (0..shelf.carts.len())
                .filter(|&i| shelf.carts[i].platform == platform && shelf.carts[i].stem == stem)
                .collect();
            for i in at {
                self.orphaned.extend(shelf.take_face(i));
            }
        }
        let mut carts: Vec<Cart> = self
            .shelves
            .iter()
            .filter(|(rack, _)| matches!(rack, Rack::Of(_)))
            .flat_map(|(_, shelf)| shelf.carts.iter())
            .cloned()
            .collect();
        slot_store::sort_carts(&mut carts);
        self.adopt_rescan(carts);
    }

    /// slotPlus 3.3: whether X held now would delete the cart in front: a PICO-8 cart (not
    /// Splore) on the PICO-8 shelf itself, with nothing else open, and not in Kid Mode.
    pub fn can_delete_selected(&self) -> bool {
        self.can_edit_selected() || self.can_delete_pico8()
    }

    /// slotPlus 3.4: whether X renames or deletes the cart in front: Rename & Delete on, a
    /// game on its own system's shelf (not Recents, Favorites, All Games or a collection),
    /// nothing else open, and not in Kid Mode. Splore and Play-On aren't games to rename.
    pub fn can_edit_selected(&self) -> bool {
        self.state.edit_carts
            && matches!(self.phase, Phase::Shelf)
            && matches!(self.shelves[self.shelf_at].0, Rack::Of(_))
            && self.edit.is_none()
            && !self.picker_open()
            && self.studio.is_none()
            && self.keyboard.is_none()
            && !self.kid_locked()
            && self.root.is_some()
            && self.selected_cart().is_some_and(|c| {
                !slot_store::pico8::is_splore(c) && !slot_store::music::is_music(c)
            })
    }

    fn can_delete_pico8(&self) -> bool {
        matches!(self.phase, Phase::Shelf)
            && self.shelves[self.shelf_at].0 == Rack::Of(Platform::Pico8)
            && self.edit.is_none()
            && !self.picker_open()
            && self.studio.is_none()
            && self.keyboard.is_none()
            && !self.kid_locked()
            && self.root.is_some()
            && self
                .selected_cart()
                .is_some_and(|c| c.platform == Platform::Pico8 && !slot_store::pico8::is_splore(c))
    }

    /// slotPlus 3.3: how far along deleting the cart in front is: the hold (0 to 1), or
    /// falling apart (1 to 2).
    pub fn deleting_progress(&self) -> Option<f32> {
        let now = self.now();
        match self.deleting.as_ref()? {
            Deleting::Holding { since, .. } => {
                Some((now.saturating_sub(*since) as f32 / DELETE_HOLD_MS as f32).min(1.0))
            }
            Deleting::Asking { .. } => Some(1.0),
            Deleting::Crumbling { since, .. } => {
                Some(1.0 + (now.saturating_sub(*since) as f32 / CRUMBLE_MS as f32).min(1.0))
            }
        }
    }

    fn delete_hold(&mut self) {
        let now = self.now();
        match self.deleting.clone() {
            Some(Deleting::Holding { since, stem, asks }) => {
                if !self.can_delete_selected() || self.selected_stem() != Some(stem.as_str()) {
                    self.deleting = None;
                } else if now.saturating_sub(since) >= DELETE_HOLD_MS {
                    self.deleting = Some(match asks {
                        true => Deleting::Asking { stem },
                        false => Deleting::Crumbling { since: now, stem },
                    });
                }
            }
            Some(Deleting::Asking { stem }) => {
                if !self.can_delete_selected() || self.selected_stem() != Some(stem.as_str()) {
                    self.deleting = None;
                }
            }
            Some(Deleting::Crumbling { since, stem })
                if now.saturating_sub(since) >= CRUMBLE_MS =>
            {
                self.deleting = None;
                self.delete_cart(&stem);
            }
            _ => {}
        }
    }

    /// The cart off the card and off the shelf (its save states too, its save kept), the
    /// shelf's other carts kept as they are, the one beside it in front.
    fn delete_cart(&mut self, stem: &str) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(cart) = self.shelf().carts.iter().find(|c| c.stem == stem).cloned() else {
            return;
        };
        let platform = cart.platform;
        let is_it = |c: &Cart| c.platform == platform && c.stem == stem;
        if let Err(e) = crate::server::delete_from_shelf(&root, &cart) {
            eprintln!("slot: delete {}: {e}", cart.rom.display());
            self.refuse();
            return;
        }
        eprintln!("slot: deleted {}", cart.rom.display());
        if slot_store::names::name_of(&cart.rom).is_some() {
            let _ = slot_store::names::set(&root, &cart.rom, None);
        }
        let carts: Vec<Cart> = self
            .shelves
            .iter()
            .filter(|(rack, _)| matches!(rack, Rack::Of(_)))
            .flat_map(|(_, shelf)| shelf.carts.iter())
            .filter(|c| !is_it(c))
            .cloned()
            .collect();
        self.adopt_rescan(carts);
    }

    pub fn set_add_faces(&mut self, faces: [(TexId, u32); 2], n: usize) {
        self.add_faces = Some((faces, n));
    }

    pub fn add_faces_count(&self) -> Option<usize> {
        self.add_faces.map(|(_, n)| n)
    }

    pub fn set_count_badge(&mut self, face: (TexId, u32, u32), n: usize) {
        self.count_badge = Some(((face.0, face.1 as f32, face.2 as f32), n));
    }

    pub fn count_badge_count(&self) -> Option<usize> {
        self.count_badge.map(|(_, n)| n)
    }

    fn draw_side_legend(&self, face: (TexId, u32), right: bool, y: f32, out: &mut Vec<Draw>) {
        let seen = face.1.saturating_sub(HINT_EDGE) as f32;
        let x = if right {
            (self.canvas().w - LINK_LEGEND_EDGE - seen).round()
        } else {
            LINK_LEGEND_EDGE
        };
        out.push(Draw::Tex {
            x,
            y,
            w: face.1 as f32,
            h: MOUTH_H,
            tex: face.0,
            alpha: 1.0,
        });
    }

    fn chrome(&self, stem: &str, dim: f32, out: &mut Vec<Draw>) {
        let Some((cart, face)) = self.shelf().find(stem) else {
            return;
        };
        let alpha = self.alert_alpha();
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        SlotChrome {
            cart,
            face,
            rest,
            scale,
            seat: self.seat(),
            turn: self.turn(),
            alert: self.alert_face.filter(|_| alpha > 0.0).map(|t| (t, alpha)),
            dim,
            screen: self.screen,
            game: self.panel_lit(),
            over: !self.powering_up()
                && !matches!(
                    &self.phase,
                    Phase::Inserting { resumed: true, .. }
                        | Phase::Playing { .. }
                        | Phase::Ejecting { .. }
                ),
            behind: self.shelf().behind(stem),
            slot: self.slots_for(cart).0,
            under: self.slots_for(cart).1,
            dock: self.dock_for(cart, self.dock()),
            canvas: self.canvas(),
        }
        .draw(out);
        // slotPlus (GKD): the NES's power light comes on once the pak is seated, and fades
        // with the slot as the game takes the screen.
        if self.nes_slot_shown() && self.seat() >= 1.0 {
            let alpha = 1.0 - self.screen.clamp(0.0, 1.0);
            slot_ui::draw_power_light_at(self.canvas(), self.power_light_at(), alpha, out);
            if Self::is_disk(cart) && self.drive_slot.is_some() {
                slot_ui::draw_drive_lamp(self.canvas(), alpha, out);
            }
        }
    }

    /// slotPlus (GKD): whether the slot drawn now is one with a power light: the NES's or
    /// the SNES's own (the light sits in the same place on both).
    fn nes_slot_shown(&self) -> bool {
        // slotPlus (GKD): and the Genesis's, in its red strip. Not with a 32X cart in: the
        // 32X's head sits over it.
        let lit = |p: Option<Platform>| {
            matches!(
                p,
                Some(Platform::Nes | Platform::Snes | Platform::N64 | Platform::Md)
            )
        };
        self.bespoke_now().is_some()
            && self.seated_cart().map_or_else(
                || lit(self.shelves[self.shelf_at].0.platform()),
                |c| lit(Some(c.platform)),
            )
    }

    /// Where the shown slot's power light is on its strip.
    fn power_light_at(&self) -> (f32, f32) {
        let platform = self
            .seated_cart()
            .map(|c| c.platform)
            .or_else(|| self.shelves[self.shelf_at].0.platform());
        match platform {
            Some(Platform::Md) => slot_ui::MD_LIGHT,
            _ => slot_ui::NES_LIGHT,
        }
    }

    pub fn alert_visible(&self) -> bool {
        self.alert_alpha() > 0.0
    }

    pub fn alert_alpha(&self) -> f32 {
        let (Some(from), Phase::Ejecting { t, .. }) = (self.refused_from, &self.phase) else {
            return 0.0;
        };
        let span = EJECT_S - from;
        if span <= 0.0 {
            return 0.0;
        }
        let u = ((t - from) / span).clamp(0.0, 1.0);
        ((ALERT_GONE - u) / (ALERT_GONE - ALERT_HOLD)).clamp(0.0, 1.0)
    }

    pub fn set_alert_face(&mut self, face: TexId) {
        self.alert_face = Some(face);
    }

    pub fn set_repair_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.repair_faces = faces;
    }

    pub fn set_delete_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.delete_faces = faces;
    }

    pub fn delete_prompt(&self) -> bool {
        self.delete_prompt
    }

    pub fn set_reset_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.reset_faces = faces;
    }

    pub fn set_shutdown_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.shutdown_faces = faces;
    }

    pub fn set_core_interior_face(&mut self, interior: TexId) {
        self.core_interior_face = Some(interior);
    }

    /// slotPlus: whether the opened cart's game has its achievement set on the card, so
    /// SELECT can print it.
    pub fn set_core_has_set(&mut self, has: bool) {
        self.core_has_set = has;
    }

    fn can_print_set(&self) -> bool {
        crate::achievements_on()
            && self.core_has_set
            && self.core_faces_ready()
            && self.root.is_some()
            && self.set_print.is_none()
            && self.server.is_none()
    }

    /// slotPlus 3.3: the game being played has its achievement set on the card.
    fn playing_has_set(&self) -> bool {
        crate::achievements_on()
            && self
                .seated_cart()
                .is_some_and(|c| self.achievement_sets.contains(&c.rom))
    }

    /// slotPlus 3.3: Achievements in the in-game menu: the set's printout over the paused
    /// game, Up and Down to read it, B back to the menu. Earned this session counts, as the
    /// unlocks are on the card. It's only looked at, so not kept as a picture.
    fn view_playing_set(&mut self) {
        if !self.playing_has_set() || self.set_print.is_some() || self.server.is_some() {
            return;
        }
        let (Some(root), Some(cart)) = (self.root.clone(), self.seated_cart().cloned()) else {
            return;
        };
        let now = self.now();
        self.set_print = Some(crate::set_print::SetPrint::view(
            root,
            cart,
            self.state.zone,
            now,
        ));
    }

    /// slotPlus: SELECT on the opened cart prints its achievement set.
    fn print_set(&mut self) {
        if !self.can_print_set() {
            return;
        }
        let (Some(root), Some(cart)) = (self.root.clone(), self.selected_cart().cloned()) else {
            return;
        };
        let now = self.now();
        self.set_print = Some(crate::set_print::SetPrint::open(
            root,
            cart,
            self.state.zone,
            now,
        ));
    }

    /// slotPlus: the first time the shelf is shown in a new month, print the month before
    /// (once), when it was played. The first month after updating just notes the month.
    fn monthly_tick(&mut self) {
        if !self.state.clock_set || self.root.is_none() || !self.on_shelf() {
            return;
        }
        let month = slot_store::month_key(self.wall_secs());
        if self.state.monthly_seen == month {
            return;
        }
        let quiet = self.set_print.is_none()
            && self.server.is_none()
            && self.update.is_none()
            && self.shot_viewer.is_none();
        if !quiet {
            return;
        }
        let first = self.state.monthly_seen.is_empty();
        self.state.monthly_seen = month.clone();
        self.persist_soon();
        if first || !self.state.monthly {
            return;
        }
        if let Some(last) = slot_store::month_before(&month) {
            if !self.play_log.month(&last).is_empty() {
                self.print_month(last);
            }
        }
    }

    /// slotPlus: Print Last Month, from Shelf Life.
    fn print_last_month(&mut self) {
        let last = slot_store::month_before(&slot_store::month_key(self.wall_secs()));
        match last.filter(|m| self.state.clock_set && !self.play_log.month(m).is_empty()) {
            Some(month) => self.print_month(month),
            None => self.hud.toast(Toast::NothingLastMonth, self.now()),
        }
    }

    fn print_month(&mut self, month: String) {
        let Some(root) = self.root.clone() else {
            return;
        };
        if self.set_print.is_some() || self.server.is_some() {
            return;
        }
        let carts: Vec<Cart> = self.carts().cloned().collect();
        let now = self.now();
        self.set_print = Some(crate::set_print::SetPrint::month(
            root,
            self.play_log.clone(),
            carts,
            month,
            self.state.zone,
            now,
        ));
    }

    /// slotPlus: X on a screenshot prints it on the Game Boy Printer. (SELECT is the
    /// grid's multi-select, and the first half of SELECT+X shortcuts.)
    fn print_shot(&mut self) {
        let shot = self
            .shot_viewer
            .as_ref()
            .and_then(|v| v.selected())
            .cloned();
        let (Some(shot), Some(cart)) = (shot, self.seated_cart().cloned()) else {
            return self.refuse();
        };
        if shot.is_print() {
            return self.refuse();
        }
        if self.set_print.is_some() || self.server.is_some() {
            return;
        }
        let now = self.now();
        self.set_print = Some(crate::set_print::SetPrint::shot(
            cart,
            shot,
            self.state.clock_24h,
            now,
        ));
    }

    /// For tests: print a printout already laid out.
    pub fn print_set_with(&mut self, printout: slot_ui::printout::Printout) {
        let now = self.now();
        self.set_print = Some(crate::set_print::SetPrint::with(printout, now));
    }

    fn set_print_input(&mut self, action: Action) {
        let now = self.now();
        let Some(print) = &mut self.set_print else {
            return;
        };
        match action {
            Action::GbaDown(Btn::B) => print.stop(now),
            Action::GbaDown(Btn::A) => print.skip(now),
            // slotPlus 3.4: Y swaps an achievement list's paper for the readable list.
            Action::GbaDown(Btn::Y) => print.toggle_easy(now),
            Action::GbaDown(Btn::Up) => print.hold(Some(-1.0), now),
            Action::GbaDown(Btn::Down) => print.hold(Some(1.0), now),
            Action::GbaUp(Btn::Up | Btn::Down) => print.hold(None, now),
            _ => {}
        }
    }

    fn step_set_print(&mut self) {
        let now = self.now();
        let Some(print) = &mut self.set_print else {
            return;
        };
        print.poll(now);
        self.print_cues.extend(print.take_cues());
        if print.finished(now) {
            self.set_print = None;
            self.list_kept_print();
        }
    }

    /// slotPlus: a screenshot's print, put away, takes its place in the viewer right after
    /// the screenshot, so it can be looked at (and deleted) on the handheld too.
    fn list_kept_print(&mut self) {
        let Some(v) = &mut self.shot_viewer else {
            return;
        };
        let Some(print) = v.selected().filter(|s| !s.is_print()).map(|s| s.print()) else {
            return;
        };
        if print.path.exists() {
            v.add_after_selected(print);
        }
    }

    /// slotPlus: a wired controller was plugged into the USB-C port (or pulled out): say so.
    pub fn controller_plugged(&mut self, connected: bool) {
        let toast = match connected {
            true => Toast::PadConnected,
            false => Toast::PadUnplugged,
        };
        self.pads = match connected {
            true => self.pads + 1,
            false => self.pads.saturating_sub(1),
        };
        self.hud.toast(toast, self.now());
    }

    /// slotPlus: whether wired controllers' A/B and X/Y are swapped.
    pub fn pad_swap(&self) -> bool {
        self.state.pad_swap
    }

    pub fn set_print(&self) -> Option<&crate::set_print::SetPrint> {
        self.set_print.as_ref()
    }

    pub fn set_print_mut(&mut self) -> Option<&mut crate::set_print::SetPrint> {
        self.set_print.as_mut()
    }

    pub fn set_core_board_faces(&mut self, board: TexId, lid: TexId) {
        self.core_board_face = Some(board);
        self.core_lid_face = Some(lid);
        self.core_faces_for = self.selected_cart().map(|c| (c.platform, c.stem.clone()));
    }

    pub fn set_core_part_faces(
        &mut self,
        sockets: Vec<TexId>,
        chips: Vec<TexId>,
        blank: TexId,
        shadow: TexId,
    ) {
        self.core_socket_faces = sockets;
        self.core_chip_faces = chips;
        self.core_blank_chip_face = Some(blank);
        self.core_chip_shadow_face = Some(shadow);
    }

    pub fn set_core_gb_part_faces(&mut self, sockets: Vec<TexId>, chips: Vec<TexId>, blank: TexId) {
        self.core_gb_socket_faces = sockets;
        self.core_gb_chip_faces = chips;
        self.core_gb_blank_chip_face = Some(blank);
    }

    pub fn set_core_legend_faces(&mut self, dark: Vec<(TexId, u32)>, light: Vec<(TexId, u32)>) {
        self.core_legend_faces = [dark, light];
    }

    pub fn set_link_menu_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.link_menu_faces = faces;
    }

    pub fn set_link_linked_face(&mut self, face: (TexId, u32, u32)) {
        self.link_linked_face = Some(face);
    }

    pub fn set_link_step_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.link_step_faces = faces;
    }

    pub fn set_link_fail_faces(
        &mut self,
        faces: Vec<(TexId, u32, u32)>,
        hints: Vec<Option<(TexId, u32, u32)>>,
    ) {
        self.link_fail_faces = faces;
        self.link_fail_hint_faces = hints;
    }

    pub fn set_link_fail_wireless_faces(&mut self, faces: Vec<Option<(TexId, u32, u32)>>) {
        self.link_fail_wireless_faces = faces;
    }

    pub fn set_link_legend_faces(&mut self, faces: Vec<(TexId, u32)>) {
        self.link_legend_faces = faces;
    }

    pub fn set_link_sprites(&mut self, sprites: LinkSprites) {
        self.link_sprites = Some(sprites);
    }

    pub fn set_link_shot(&mut self, tex: Option<TexId>) {
        self.link_shot = tex;
    }

    pub fn set_link_port(&mut self, tex: TexId) {
        if let Some(sprites) = &mut self.link_sprites {
            sprites.port.tex = tex;
        }
    }

    pub fn link_sprites_ready(&self) -> bool {
        self.link_sprites.is_some()
    }

    fn core_picker_shown(&self) -> Option<Picker<Seat>> {
        self.core_picker.filter(|p| !p.waiting())
    }

    fn hold_picker_shown(&self) -> Option<HoldPicker> {
        self.hold_picker.filter(|p| !p.waiting())
    }

    pub fn hold_picker(&self) -> Option<Hold> {
        self.hold_picker.map(|p| p.seat())
    }

    /// The Lynx cart comes up off the shelf to the middle of the screen,
    /// turning over on the way: front first, then its back with the sockets.
    fn draw_hold_picker(&self, picker: &HoldPicker, out: &mut Vec<Draw>) {
        let now = self.now();
        let progress = ease(picker.openness(now));
        let platform = self.selected_cart().map_or(Platform::Lynx, |c| c.platform);
        let turn_only = platform != Platform::Lynx;
        let (cw, ch) = slot_ui::cart_box(platform);
        let (cw, ch) = (cw as f32, ch as f32);
        let (rest_x, scale) = self.shelf().selected_at(self.canvas());
        let from = Placed {
            x: rest_x,
            y: slot_ui::foot_y(self.canvas(), ch) - ch * scale,
            w: cw * scale,
            h: ch * scale,
        };
        // slotPlus (GKD): where carts open in place, a card turns over where it stands, at
        // its shelf size, as the screen is too tall for the RG SP's spot and size.
        let in_place = slot_ui::opens_in_place();
        let to = match in_place {
            true => from,
            false => Placed {
                x: self.canvas().centred(cw),
                y: ((HOLD_CART_FOOT - ch) / 2.0).round(),
                w: cw,
                h: ch,
            },
        };
        let legend_y = match in_place {
            true => self.legend_y(),
            false => LINK_LEGEND_Y,
        };
        let at = Placed {
            x: from.x + (to.x - from.x) * progress,
            y: from.y + (to.y - from.y) * progress
                - HOLD_FLIP_RISE * (std::f32::consts::PI * progress).sin(),
            w: from.w + (to.w - from.w) * progress,
            h: from.h + (to.h - from.h) * progress,
        };
        // Turning over: the cart narrows to an edge halfway and widens again
        // showing its back.
        let squeeze = (std::f32::consts::PI * progress).cos();
        let seen = squeeze.abs().max(0.02);
        let drawn = Placed {
            x: at.x + at.w * (1.0 - seen) / 2.0,
            w: at.w * seen,
            ..at
        };
        let ready = self.core_faces_ready();
        let shown_back = squeeze < 0.0;
        if shown_back && ready {
            if let Some(tex) = self.core_board_face {
                out.push(Draw::Tex {
                    x: drawn.x,
                    y: drawn.y,
                    w: drawn.w,
                    h: drawn.h,
                    tex,
                    alpha: 1.0,
                });
            }
            if !turn_only {
                self.draw_hold_chip(picker, drawn, cw, out);
            }
        } else {
            let front = match ready {
                true => self.core_lid_face.map(|tex| (tex, TURN_PAD as f32)),
                false => self
                    .selected_stem()
                    .and_then(|stem| self.shelf().find(stem))
                    .and_then(|(_, tex)| tex)
                    .map(|tex| (tex, 0.0)),
            };
            if let Some((tex, pad)) = front {
                let k = drawn.w / cw;
                let pad_x = pad * k;
                let pad_y = pad * drawn.h / ch;
                out.push(Draw::Tex {
                    x: drawn.x - pad_x,
                    y: drawn.y - pad_y,
                    w: drawn.w + 2.0 * pad_x,
                    h: drawn.h + 2.0 * pad_y,
                    tex,
                    alpha: 1.0,
                });
            }
        }
        // Cancel, the four-way Swap and Choose, along the foot as the core picker's are;
        // a HuCard only has Back.
        if let [cancel, _, choose, swap, ..] =
            self.core_legend_faces[self.light() as usize].as_slice()
        {
            match turn_only {
                true => self.draw_spread_legends(&[*cancel], legend_y, progress, out),
                false => {
                    self.draw_spread_legends(&[*cancel, *swap, *choose], legend_y, progress, out)
                }
            }
        }
    }

    /// The chip on the back of the Lynx cart, seated in its socket or hopping
    /// between two, squeezed with the cart while it turns.
    fn draw_hold_chip(&self, picker: &HoldPicker, back: Placed, cart_w: f32, out: &mut Vec<Draw>) {
        let chip = picker.chip(self.now());
        let (fx, fy) = slot_ui::hold_chip_at(chip.from.index());
        let (tx, ty) = slot_ui::hold_chip_at(chip.to.index());
        let (u, v) = (fx + (tx - fx) * chip.t, fy + (ty - fy) * chip.t);
        let kx = back.w / cart_w;
        let ky = back.h / slot_ui::cart_box(Platform::Lynx).1 as f32;
        if chip.lift > 0.0 {
            if let Some(tex) = self.core_chip_shadow_face {
                let (w, h) = (SHADOW_W as f32 * kx, SHADOW_H as f32 * ky);
                let cx = back.x + (u + CHIP_W as f32 / 2.0) * kx;
                let cy = back.y + (v + CHIP_H as f32 - 4.0) * ky;
                out.push(Draw::Tex {
                    x: cx - w / 2.0,
                    y: cy - h / 2.0,
                    w,
                    h,
                    tex,
                    alpha: 0.6 * chip.lift,
                });
            }
        }
        let Some(tex) = self.core_blank_chip_face else {
            return;
        };
        let body = Placed {
            x: back.x + u * kx + chip.shake,
            y: back.y + (v - HOP_LIFT * chip.lift) * ky,
            w: CHIP_W as f32 * kx,
            h: CHIP_H as f32 * ky,
        };
        let at = grown(body, TURN_PAD as f32 * kx);
        out.push(Draw::Turned {
            x: at.x.round(),
            y: at.y.round(),
            w: at.w,
            h: at.h,
            tex,
            alpha: 1.0,
            turn: chip.tip,
        });
    }

    /// Where the opened cart's lid is, and how far it has turned.
    fn lid_of(&self, shell: Option<GbShell>, shelf: Placed, progress: f32) -> (Placed, f32) {
        if slot_ui::opens_in_place() {
            // A cart may fill only the foot of its system's box (a Famicom cassette in the
            // pak's, a Genesis cart in the box of its tallest).
            let filled = self
                .selected_cart()
                .map_or(1.0, |c| slot_ui::mould_filled(slot_ui::mould_of(c)));
            return slot_ui::lid_lifted(shelf, filled, progress);
        }
        lid_from_shaped(self.canvas(), shell, self.selected_box(), shelf, progress)
    }

    fn draw_lid_shadow(
        &self,
        shell: Option<GbShell>,
        shelf: Placed,
        progress: f32,
        out: &mut Vec<Draw>,
    ) {
        let Some(tex) = self.core_chip_shadow_face else {
            return;
        };
        // A cart opened in place has its lid just above it, with no room for a shadow between.
        if slot_ui::opens_in_place() {
            return;
        }
        let lift = lift_of(progress);
        let (lid, _) = self.lid_of(shell, shelf, progress);
        let k = lid.w / lid_at(self.canvas(), 1.0).0.w;
        let (w, h) = (LID_SHADOW_W * k, LID_SHADOW_H * k);
        out.push(Draw::Tex {
            x: lid.x + (lid.w - w) / 2.0,
            y: lid.y + lid.h + LID_SHADOW_DROP * k - h / 2.0,
            w,
            h,
            tex,
            alpha: LID_SHADOW_ALPHA * lift,
        });
    }

    #[allow(clippy::too_many_arguments)]
    /// `face` gives a choice's place in `sockets` and `faces`.
    fn draw_board_chip<T: Copy>(
        &self,
        board: Placed,
        seats: Seats,
        cores: &[T],
        face: impl Fn(T) -> usize,
        sockets: &[TexId],
        chip: Chip<T>,
        faces: &[TexId],
        blank: Option<TexId>,
        lift: f32,
        out: &mut Vec<Draw>,
    ) {
        let zoom = seats.zoom(board);
        let n = cores.len();
        for (place, core) in cores.iter().enumerate() {
            let Some(tex) = sockets.get(face(*core)).copied() else {
                continue;
            };
            let (u, v) = seats.socket_uv(place, n);
            let (x, y) = seats.at(board, u, v);
            out.push(Draw::Tex {
                x: x.round(),
                y: y.round(),
                w: seats.socket_size.0 * zoom,
                h: seats.socket_size.1 * zoom,
                tex,
                alpha: 1.0,
            });
        }
        // slotPlus 3.3: from one socket's spot to the other's, across the board or up and
        // down the triangle.
        let (u0, v0) = seats.chip_uv(chip.from, n);
        let (u1, v1) = seats.chip_uv(chip.to, n);
        let (u, v) = (u0 + (u1 - u0) * chip.along, v0 + (v1 - v0) * chip.along);
        if chip.lift > 0.0 {
            if let Some(tex) = self.core_chip_shadow_face {
                let (du, dv) = seats.shadow_uv;
                let (cx, cy) = seats.at(board, u + du, v + dv);
                let (w, h) = (SHADOW_W as f32 * zoom, SHADOW_H as f32 * zoom);
                out.push(Draw::Tex {
                    x: cx - w / 2.0,
                    y: cy - h / 2.0,
                    w,
                    h,
                    tex,
                    alpha: 0.6 * chip.lift * lift,
                });
            }
        }
        let face = match chip.seated {
            Some(core) => faces.get(face(core)).copied(),
            None => blank,
        };
        if let Some(tex) = face {
            let (x, y) = seats.at(board, u, v - HOP_LIFT * chip.lift);
            let body = Placed {
                x: x + chip.shake,
                y,
                w: seats.chip_size.0 * zoom,
                h: seats.chip_size.1 * zoom,
            };
            let at = grown(body, TURN_PAD as f32 * zoom);
            out.push(Draw::Turned {
                x: at.x.round(),
                y: at.y.round(),
                w: at.w,
                h: at.h,
                tex,
                alpha: 1.0,
                turn: chip.tip,
            });
        }
    }

    /// slotPlus: the selected cart's own size, which shapes how it opens.
    fn selected_box(&self) -> (u32, u32) {
        slot_ui::cart_box(self.selected_cart().map_or(Platform::Gba, |c| c.platform))
    }

    fn draw_core_picker(&self, picker: &Picker<Seat>, out: &mut Vec<Draw>) {
        let now = self.now();
        let progress = picker.openness(now);
        let lift = lift_of(progress);
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        let shell = self.shelf().selected_shell();
        let size = self.selected_box();
        let shelf = shelf_cart_shaped(self.canvas(), shell, size, rest, scale);
        let board = board_from_shaped(self.canvas(), shell, size, shelf, progress);
        let ready = self.core_faces_ready();

        if ready {
            if let Some(tex) = self.core_interior_face {
                out.push(Draw::Tex {
                    x: board.x,
                    y: board.y,
                    w: board.w,
                    h: board.h,
                    tex,
                    alpha: 1.0,
                });
            }
            if let Some(tex) = self.core_board_face {
                out.push(Draw::Tex {
                    x: board.x,
                    y: board.y,
                    w: board.w,
                    h: board.h,
                    tex,
                    alpha: 1.0,
                });
            }
            let (sockets, chips, blank) = match shell {
                Some(_) => (
                    &self.core_gb_socket_faces,
                    &self.core_gb_chip_faces,
                    self.core_gb_blank_chip_face,
                ),
                None => (
                    &self.core_socket_faces,
                    &self.core_chip_faces,
                    self.core_blank_chip_face,
                ),
            };
            if !picker.alone() {
                // slotPlus 3.3: the Splore cart's sockets sit on the PICO-8 board.
                // slotPlus (GKD): a memory pack's sit under its flash chip.
                let seats = match self.selected_cart() {
                    Some(c) => slot_ui::seats_for_cart(c, shell),
                    None => slot_ui::seats_for(Platform::Gba, shell),
                };
                let chip = picker.chip(now);
                self.draw_board_chip(
                    board,
                    seats,
                    picker.cores(),
                    Seat::face,
                    sockets,
                    chip,
                    chips,
                    blank,
                    lift,
                    out,
                );
                // slotPlus 3.3: A's sparks round the chip in the socket it was soldered into.
                if let Some(q) = picker.solder(now) {
                    let zoom = seats.zoom(board);
                    let (u, v) = seats.chip_uv(chip.to, picker.cores().len());
                    let (x, y) = seats.at(board, u, v);
                    let body = Placed {
                        x,
                        y,
                        w: seats.chip_size.0 * zoom,
                        h: seats.chip_size.1 * zoom,
                    };
                    out.extend(slot_ui::solder_sparks(body, zoom, q));
                }
            }
        }

        self.draw_lid_shadow(shell, shelf, progress, out);

        if ready {
            if let Some(tex) = self.core_lid_face {
                let (lid, turn) = self.lid_of(shell, shelf, progress);
                let at = grown(lid, TURN_PAD as f32 * lid.w / CART_W as f32);
                out.push(Draw::Turned {
                    x: at.x,
                    y: at.y,
                    w: at.w,
                    h: at.h,
                    tex,
                    alpha: 1.0,
                    turn,
                });
            }
        } else if let Some((_, Some(tex))) = self
            .selected_stem()
            .and_then(|stem| self.shelf().find(stem))
        {
            let (lid, turn) = self.lid_of(shell, shelf, progress);
            out.push(Draw::Turned {
                x: lid.x,
                y: lid.y,
                w: lid.w,
                h: lid.h,
                tex,
                alpha: 1.0,
                turn,
            });
        }

        // The first three: the fourth is the Lynx hold picker's four-way Swap.
        let legends = &self.core_legend_faces[self.light() as usize];
        // slotPlus: SELECT Print, when the game's achievement set is on the card.
        let print = legends.get(4).copied().filter(|_| self.can_print_set());
        if picker.alone() {
            if let Some(&back) = legends.first() {
                let shown: Vec<_> = std::iter::once(back).chain(print).collect();
                self.draw_spread_legends(&shown, self.legend_y(), lift, out);
            }
        } else if legends.len() >= 3 {
            let shown: Vec<_> = legends[..3].iter().copied().chain(print).collect();
            self.draw_spread_legends(&shown, self.legend_y(), lift, out);
        }
    }

    fn draw_game_menu(&self, menu: GameMenu, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        if let Some(tex) = self.link_shot {
            out.push(Draw::Tex {
                x: 0.0,
                y: 0.0,
                w: canvas.w,
                h: self.canvas().h,
                tex,
                alpha: 1.0,
            });
        }
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: self.canvas().h,
            colour: LINK_SCRIM,
        });
        if let Some(sprites) = &self.link_sprites {
            crate::link_screen::draw_link_art(
                self.canvas(),
                menu,
                self.link_hardware,
                self.now(),
                sprites,
                out,
            );
        }
        let line = match menu {
            GameMenu::Pick(role) => self.link_menu_faces.get(role.index()).copied(),
            GameMenu::Working { step, .. } => self
                .link_step_faces
                .get(step.shown(self.radio.warmed()).index())
                .copied(),
            GameMenu::Linked { .. } => self.link_linked_face,
            GameMenu::Failed { fail, .. } => fail.shown().and_then(|i| {
                let wireless = match self.link_hardware {
                    LinkKind::Wireless => self.link_fail_wireless_faces.get(i).copied().flatten(),
                    LinkKind::Cable => None,
                };
                wireless.or_else(|| self.link_fail_faces.get(i).copied())
            }),
            GameMenu::Unplug { .. } => None,
        };
        if let Some((tex, w, h)) = line {
            out.push(Draw::Tex {
                x: canvas.centred(w as f32).round(),
                y: LINK_TEXT_Y,
                w: w as f32,
                h: h as f32,
                tex,
                alpha: 1.0,
            });
            let hint = match menu {
                GameMenu::Failed { fail, .. } => fail
                    .shown()
                    .and_then(|i| self.link_fail_hint_faces.get(i).copied().flatten()),
                _ => None,
            };
            if let Some((hint_tex, hw, hh)) = hint {
                out.push(Draw::Tex {
                    x: canvas.centred(hw as f32).round(),
                    y: LINK_TEXT_Y + h as f32 + REPAIR_GAP as f32,
                    w: hw as f32,
                    h: hh as f32,
                    tex: hint_tex,
                    alpha: 1.0,
                });
            }
        }
        let switchable = self.seated().is_some_and(|stem| self.link_switchable(stem));
        let (left, right): (&[LinkLegend], &[LinkLegend]) = match menu {
            GameMenu::Pick(_) if switchable => (&[LinkLegend::Cancel], &[LinkLegend::Mode]),
            GameMenu::Pick(_) => (&[LinkLegend::Cancel], &[LinkLegend::Link]),
            GameMenu::Working { .. } => (&[LinkLegend::Cancel], &[]),
            GameMenu::Linked { opened: true, .. } => (&[LinkLegend::Back], &[LinkLegend::EndLink]),
            GameMenu::Linked { .. } => (&[], &[]),
            GameMenu::Failed { .. } => (&[], &[LinkLegend::Ok]),
            GameMenu::Unplug { .. } => (&[], &[]),
        };
        let (left, right) = (self.link_faces(left), self.link_faces(right));
        let room = self.canvas().w - 2.0 * LINK_LEGEND_EDGE;
        if link_keys_w(&left) + link_keys_w(&right) + LINK_LEGEND_GAP <= room {
            self.draw_link_keys(&left, false, out);
            self.draw_link_keys(&right, true, out);
            return;
        }
        let all: Vec<(TexId, u32)> = left.into_iter().chain(right).collect();
        let seen = |w: u32| w.saturating_sub(HINT_EDGE) as f32;
        let gap = (room - all.iter().map(|(_, w)| seen(*w)).sum::<f32>())
            / all.len().saturating_sub(1).max(1) as f32;
        let mut x = LINK_LEGEND_EDGE;
        for (tex, w) in all {
            out.push(Draw::Tex {
                x: x.round(),
                y: self.legend_y(),
                w: w as f32,
                h: MOUTH_H,
                tex,
                alpha: 1.0,
            });
            x += seen(w) + gap;
        }
    }

    fn link_faces(&self, keys: &[LinkLegend]) -> Vec<(TexId, u32)> {
        keys.iter()
            .filter_map(|k| self.link_legend_faces.get(k.index()).copied())
            .collect()
    }

    fn draw_link_keys(&self, faces: &[(TexId, u32)], right: bool, out: &mut Vec<Draw>) {
        if faces.is_empty() {
            return;
        }
        let seen = |w: u32| w.saturating_sub(HINT_EDGE) as f32;
        let total = link_keys_w(faces);
        let mut x = if right {
            (self.canvas().w - LINK_LEGEND_EDGE - total).round()
        } else {
            LINK_LEGEND_EDGE
        };
        for &(tex, w) in faces {
            out.push(Draw::Tex {
                x,
                y: self.legend_y(),
                w: w as f32,
                h: MOUTH_H,
                tex,
                alpha: 1.0,
            });
            x += seen(w) + LINK_LEGEND_GAP;
        }
    }

    fn auto_link(&self, stem: &str) -> Option<(&Cart, LinkKind)> {
        let cart = self
            .shelf()
            .carts
            .iter()
            .find(|c| c.stem == stem && self.seated_platform.is_none_or(|p| c.platform == p))?;
        let auto = link_kind(&cart.code, &cart.title, slot_store::header_clean(&cart.rom));
        Some((cart, auto))
    }

    fn on_shelf(&self) -> bool {
        matches!(self.phase, Phase::Shelf)
    }

    pub fn browsed_rom(&self) -> Option<&std::path::Path> {
        if !self.on_shelf() {
            return None;
        }
        let shelf = self.shelf();
        shelf.carts.get(shelf.index).map(|c| c.rom.as_path())
    }

    fn insert(&mut self, clean: bool) {
        if !self.on_shelf() {
            return;
        }
        if self.kid_bedtime_now() {
            self.hud.toast(Toast::KidBedtime, self.now());
            return self.refuse();
        }
        if self.kid_time_up() {
            self.hud.toast(Toast::KidTimeUp, self.now());
            return self.refuse();
        }
        if self.start_tear(clean) {
            return;
        }
        self.settle_saves();
        let at = self.shelf().index;
        let adapters = (self.bsx_adapter, self.x32_adapter);
        let Some((cart, platform, turned, docks)) = self.shelf_mut().carts.get_mut(at).map(|c| {
            c.read_header();
            (
                c.stem.clone(),
                c.platform,
                slot_ui::inserts_turned(c),
                match Self::dock_kind(c) {
                    Some(slot_ui::Dock::Satellaview) => adapters.0.is_some(),
                    Some(slot_ui::Dock::Sega32x) => adapters.1.is_some(),
                    None => false,
                },
            )
        }) else {
            return;
        };
        self.seated_platform = Some(platform);
        self.note_inserted(platform, &cart);
        eprintln!(
            "slot: launch: insert {cart} at {:.1} ms",
            crate::boot_time::ms()
        );
        self.play_held = None;
        self.refusal = None;
        self.refused_from = None;
        self.sunlight_manual = None;
        self.stop_romm();
        if let Some(mark) = &self.loading {
            mark.set(&cart);
            self.marked = true;
            self.playing_since = None;
        }
        // A cart that goes in upside down turns over first.
        let t = match (turned, docks) {
            (true, _) => -TURN_S,
            // slotPlus (GKD): a memory pack docks in its adapter cart first.
            (false, true) => -DOCK_S,
            (false, false) => 0.0,
        };
        self.phase = Phase::Inserting {
            cart,
            t,
            core_ready: false,
            resumed: false,
            clean,
        };
    }

    pub fn starting_clean(&self) -> bool {
        matches!(self.phase, Phase::Inserting { clean: true, .. })
    }

    /// slotPlus Shelf Life: a wrapped cart has its film torn off first, and goes in after.
    /// True when a tear has started. The rip waits for the film, `set_tear_film`: until
    /// then the cart stays as it is, wrapped.
    fn start_tear(&mut self, clean: bool) -> bool {
        if self.tear.is_some() || !self.shows_tears || !self.state.clock_set {
            return false;
        }
        let Some(cart) = self.selected_cart().cloned() else {
            return false;
        };
        let saved = self
            .root
            .as_deref()
            .is_some_and(|root| crate::persist::has_save(root, cart.platform, &cart.stem));
        if saved || !self.face_look(&cart).wrap {
            return false;
        }
        self.play_held = None;
        self.tear = Some(Tear {
            asked: self.now(),
            at: None,
            clean,
            cart,
            film: None,
        });
        true
    }

    /// Once the film is off, the cart goes in.
    fn tear_step(&mut self) {
        let now = self.now();
        let Some(tear) = &mut self.tear else {
            return;
        };
        let done = match tear.at {
            Some(at) => now.saturating_sub(at) >= TEAR_MS,
            // The film is there from the last frame: its time starts now, however long
            // that frame took.
            None if tear.film.is_some() => {
                tear.at = Some(now);
                self.sfx = Some(Sfx::WrapTear);
                false
            }
            None => now.saturating_sub(tear.asked) >= FILM_WAIT_MS,
        };
        if !done && self.on_shelf() {
            return;
        }
        if let Some(tear) = self.tear.take() {
            self.orphaned.extend(tear.film);
            if tear.film.is_none() {
                self.note_inserted(tear.cart.platform, &tear.cart.stem);
            }
            if self.on_shelf() {
                self.insert(tear.clean);
            }
        }
    }

    /// Cart faces are being drawn, so a wrapped cart's film can be shown tearing off.
    pub fn show_tears(&mut self) {
        self.shows_tears = true;
    }

    pub fn tearing(&self) -> bool {
        self.tear.is_some()
    }

    /// The cart whose film is wanted as a texture, for the tear.
    pub fn tear_wants(&self) -> Option<&Cart> {
        self.tear
            .as_ref()
            .filter(|t| t.film.is_none())
            .map(|t| &t.cart)
    }

    pub fn set_tear_film(&mut self, tex: TexId) {
        let cart = match &mut self.tear {
            Some(tear) if tear.film.is_none() => {
                tear.film = Some(tex);
                tear.cart.clone()
            }
            _ => return self.orphaned.push(tex),
        };
        // The film is drawn apart from here on, over the cart without it.
        self.note_inserted(cart.platform, &cart.stem);
    }

    /// The wrapped cart whose film would come off next, and how it looks without it, so
    /// both can be drawn before A is pressed.
    pub fn tear_next(&self) -> Option<(&Cart, slot_ui::shelf_life::Look)> {
        let cart = match &self.tear {
            Some(t) if t.film.is_none() => &t.cart,
            Some(_) => return None,
            None if self.on_shelf() && self.state.clock_set => self.selected_cart()?,
            None => return None,
        };
        let look = self.face_look(cart);
        let bare = slot_ui::shelf_life::Look {
            wrap: false,
            dust: 0,
            ..look
        };
        look.wrap.then_some((cart, bare))
    }

    /// The selected cart's seat, as (shelf, index).
    pub fn selected_seat(&self) -> (usize, usize) {
        (self.shelf_at, self.shelf().index)
    }

    /// The film splitting down the middle and peeling off to both sides, top first.
    fn draw_tear(&self, out: &mut Vec<Draw>) {
        let Some(Tear {
            at,
            cart,
            film: Some(tex),
            ..
        }) = &self.tear
        else {
            return;
        };
        let gone = at.map_or(0, |at| self.now().saturating_sub(at));
        let t = (gone as f32 / TEAR_MS as f32).clamp(0.0, 1.0);
        let canvas = self.canvas();
        let (x, scale) = self.shelf().selected_at(canvas);
        let (cw, ch) = slot_ui::cart_box(cart.platform);
        let (w, h) = (cw as f32 * scale, ch as f32 * scale);
        let top = slot_ui::foot_y(canvas, ch as f32) - h;
        let seed = slot_ui::shelf_life::seed_of(cart);
        let jag = |i: usize| {
            let n = seed.rotate_left(i as u32 * 7) ^ (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            0.5 + ((n >> 20) % 1000) as f32 / 1000.0 * 0.10 - 0.05
        };
        // Each half swings out about its outer bottom corner, so the rip opens from the
        // top, then slides away and fades.
        let open = ease((t / 0.75).min(1.0));
        let away = ease(((t - 0.2) / 0.8).clamp(0.0, 1.0));
        let alpha = (1.0 - ((t - 0.45) / 0.55).clamp(0.0, 1.0).powi(2)).clamp(0.0, 1.0);
        for side in [-1.0f32, 1.0] {
            let pivot = [if side < 0.0 { x } else { x + w }, top + h];
            let (sin, cos) = (side * open * 0.62).sin_cos();
            let (dx, dy) = (side * away * w * 0.22, away * away * h * 0.10);
            let place = |px: f32, py: f32| {
                let (rx, ry) = (px - pivot[0], py - pivot[1]);
                [
                    pivot[0] + rx * cos - ry * sin + dx,
                    pivot[1] + rx * sin + ry * cos + dy,
                ]
            };
            for i in 0..TEAR_STRIPS {
                let (v0, v1) = (
                    i as f32 / TEAR_STRIPS as f32,
                    (i + 1) as f32 / TEAR_STRIPS as f32,
                );
                // The rip wanders from row to row, a ragged edge down the middle.
                let (u0, u1) = if side < 0.0 {
                    (0.0, jag(i))
                } else {
                    (jag(i), 1.0)
                };
                let (xa, xb) = (x + w * u0, x + w * u1);
                let (ya, yb) = (top + h * v0, top + h * v1);
                out.push(Draw::Quad {
                    corners: [place(xa, ya), place(xb, ya), place(xb, yb), place(xa, yb)],
                    tex: *tex,
                    // Where the strip starts in the film, and its share of it.
                    uv: [u0, v0, u1 - u0, v1 - v0],
                    alpha,
                });
            }
        }
    }

    /// slotPlus: holding B wipes a cart, unless Clean Button Resets turns it off, or
    /// there's nothing it's set to take off that Shelf Life shows.
    fn can_wipe(&self) -> bool {
        let r = self.state.clean_resets;
        (r.dust() && self.state.dust) || (r.wear() && self.state.wear)
    }

    fn wipe_hold(&mut self) {
        let now = self.now();
        if !matches!(self.phase, Phase::Shelf) || self.picker_open() || self.edit.is_some() {
            self.wipe = None;
            return;
        }
        match self.wipe {
            Some(Wipe::Holding(at)) if now.saturating_sub(at) >= WIPE_HOLD_MS => {
                self.wipe = self.clean_selected().then_some(Wipe::Shining(now));
            }
            Some(Wipe::Shining(at)) if now.saturating_sub(at) >= WIPE_SHINE_MS => {
                self.wipe = None;
            }
            _ => {}
        }
    }

    /// The shine left across a cart just wiped.
    fn draw_wipe(&self, out: &mut Vec<Draw>) {
        let Some(Wipe::Shining(at)) = self.wipe else {
            return;
        };
        let Some(cart) = self.selected_cart() else {
            return;
        };
        let t = (self.now().saturating_sub(at) as f32 / WIPE_SHINE_MS as f32).clamp(0.0, 1.0);
        let canvas = self.canvas();
        let (x, scale) = self.shelf().selected_at(canvas);
        let (cw, ch) = slot_ui::cart_box(cart.platform);
        let (w, h) = (cw as f32 * scale, ch as f32 * scale);
        let top = slot_ui::foot_y(canvas, ch as f32) - h;
        // A soft band of light crossing the cart, inset from its rounded corners.
        let band = w * 0.16;
        let inset = h * 0.06;
        let centre = x - band + (w + 2.0 * band) * ease(t);
        let fade = (1.0 - t).min(t * 4.0).clamp(0.0, 1.0);
        for (k, alpha) in [(-1.0, 0.10), (0.0, 0.28), (1.0, 0.10)] {
            let left = (centre + k * band / 3.0 - band / 6.0).max(x + inset);
            let right = (centre + k * band / 3.0 + band / 6.0).min(x + w - inset);
            if right <= left {
                continue;
            }
            out.push(Draw::Rect {
                x: left,
                y: top + inset,
                w: right - left,
                h: h - 2.0 * inset,
                colour: [1.0, 1.0, 1.0, alpha * fade],
            });
        }
    }

    fn play_hold(&mut self) {
        let Some(at) = self.play_held else {
            return;
        };
        if !self.on_shelf() {
            self.play_held = None;
            return;
        }
        if self.now().saturating_sub(at) >= PLAY_HOLD_MS && !self.unwrap_seated() {
            self.insert(!self.kid_locked() || !self.selected_play().resume_insert);
        }
    }

    fn eject(&mut self) {
        if self.single_cart() {
            return self.refuse();
        }
        self.shot_wanted = false;
        self.eject_overlay = match self.shows_game() {
            true => self.overlay_slide(),
            false => 0.0,
        };
        self.in_game_menu = None;
        let cart = match &mut self.phase {
            Phase::Playing { cart } | Phase::Inserting { cart, .. } => std::mem::take(cart),
            _ => return,
        };
        self.end_link();
        self.close_game_menu();
        self.flush_eject(&cart);
        self.pending = None;
        self.refusal = None;
        self.refused_from = None;
        self.phase = Phase::Ejecting {
            cart,
            t: -EJECT_HOLD_S,
        };
    }

    fn flush_eject(&mut self, stem: &str) {
        self.settle_saves();
        let (Some(root), Some(snapshot)) = (&self.root, &self.snapshot) else {
            return;
        };
        let began = std::time::Instant::now();
        let (state, sav) = match snapshot.state() {
            Some(state) => trusted_write(snapshot.as_ref(), state, "eject"),
            None => {
                eprintln!("slot: eject: the core gave up no state");
                (None, None)
            }
        };
        // slotPlus 3.4: the picture the resume state leaves, for the cart switcher.
        let thumb = state.as_ref().and_then(|_| snapshot.thumb());
        let got = began.elapsed();
        self.state_writer.flush();
        let flushed = began.elapsed();
        let (root, platform, core, stem, slot) = (
            root.clone(),
            self.platform,
            self.core,
            stem.to_owned(),
            self.state.clone(),
        );
        let card_writes = self.card_writes.clone();
        let write = move || {
            let written = persist::eject(
                &root,
                platform,
                core,
                &stem,
                state.as_deref(),
                sav.as_deref(),
                &slot,
            );
            eprintln!(
                "slot: eject: state {} bytes in {:.0} ms, writer flushed at {:.0} ms, written at {:.0} ms",
                state.as_ref().map_or(0, |s| s.len()),
                got.as_secs_f64() * 1e3,
                flushed.as_secs_f64() * 1e3,
                began.elapsed().as_secs_f64() * 1e3
            );
            if let Err(e) = &written {
                eprintln!("slot: eject: {e}");
            }
            if let (Ok(()), Some(png)) = (&written, thumb.filter(|t| !t.is_empty())) {
                let ring = slot_store::StateRing::new(&root, platform, core, &stem);
                if let Err(e) = ring.write_resume_thumb(&png) {
                    eprintln!("slot: eject: the resume picture: {e}");
                }
            }
            card_writes.wrote("eject", &written);
            written.is_ok()
        };
        match std::thread::Builder::new()
            .name("slot-eject".into())
            .spawn(write)
        {
            Ok(h) => self.eject_write = Some(h),
            Err(e) => eprintln!("slot: eject: no writer thread: {e}"),
        }
    }

    fn take_eject_write(&mut self, wait: bool) {
        let done = self
            .eject_write
            .as_ref()
            .is_some_and(|h| wait || h.is_finished());
        if !done {
            return;
        }
        if let Some(h) = self.eject_write.take() {
            if h.join().unwrap_or(false) {
                self.state.cart = None;
                self.state.cart_platform = None;
            }
        }
    }

    fn updating(&self) -> bool {
        matches!(
            self.update,
            Some(
                UpdateState::Downloading(..)
                    | UpdateState::Cancelling(..)
                    | UpdateState::Closing(_)
            )
        )
    }

    fn doze(&mut self) {
        self.music_dark = false;
        self.cancel_fetch_art();
        self.stop_romm();
        self.abandon_server();
        if !self.updating() {
            self.release_radio();
        }
        if self.link_active() {
            self.end_link();
        }
        self.radio_down();
        if !self.updating() {
            self.update = None;
        }
        self.close_game_menu();
        self.core_picker = None;
        self.hold_picker = None;
        self.keyboard = None;
        self.forget_prompt = false;
        self.shot_wanted = false;
        if matches!(self.phase, Phase::Doze { .. }) {
            return;
        }
        self.state_writer.flush();
        self.flush_resume();
        let cart = match &mut self.phase {
            Phase::Playing { cart } | Phase::Polaroids { cart } => Some(std::mem::take(cart)),
            _ => None,
        };
        let row = self.album_row();
        self.shut_guide();
        self.shot_viewer = None;
        if std::mem::take(&mut self.states_from_menu) {
            self.in_game_menu = Some(row);
        }
        self.polaroids = None;
        self.phase = Phase::Doze { cart };
        self.dozed_at = self.now();
        self.radio.ask(RadioJob::Cool);
        if let Some(power) = &mut self.power {
            power.on_close();
        }
    }

    /// slotPlus: the music cart is in and a song is playing, so shutting the lid should
    /// only turn the screen off.
    fn music_plays_on(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
            && self.seated_cart().is_some_and(slot_store::music::is_music)
            && self.root.as_deref().is_some_and(crate::music::playing)
    }

    fn darken_for_music(&mut self) {
        self.close_game_menu();
        self.music_dark = true;
        self.music_dark_at = self.now();
        if let Some(power) = &mut self.power {
            power.darken();
        }
    }

    fn light_music(&mut self) {
        self.music_dark = false;
        if let Some(power) = &mut self.power {
            power.on_open();
        }
    }

    /// slotPlus: with the lid shut on the music cart, once the music stops (paused from
    /// outside, or the last song over), the handheld goes to sleep as a shut lid would.
    fn music_dark_ends(&mut self) {
        crate::music::lid_keys::publish_dark(self.music_dark);
        if !self.music_dark || self.root.as_deref().is_some_and(crate::music::playing) {
            self.music_paused_at = None;
            return;
        }
        // Paused with a shoulder button: stay up a while for the press that plays it again.
        if crate::music::lid_keys::paused() {
            let now = self.now();
            let at = *self.music_paused_at.get_or_insert(now);
            if now < at + LID_PAUSE_MS {
                return;
            }
        }
        self.music_paused_at = None;
        self.music_dark = false;
        self.doze();
    }

    pub fn music_dark(&self) -> bool {
        self.music_dark
    }

    /// slotPlus 3.3: the shoulder buttons do Play-On's lid jobs: the lid has been shut on a
    /// playing song for a moment, so a press made shutting it or slipping it into a pocket
    /// doesn't count.
    pub fn lid_keys_live(&self) -> bool {
        self.music_dark && self.now() >= self.music_dark_at + LID_KEYS_AFTER_MS
    }

    /// slotPlus: while Play-On plays with the lid shut, keep `lid.sh`'s backstop from
    /// powering off at the lid setting: it waits while the heartbeat is fresh. Once the
    /// music stops or the lid opens, the heartbeat goes and the watcher counts as ever.
    fn beat_lid_awake(&mut self) {
        use crate::music::lid_awake;
        let now = self.now();
        match self.music_dark {
            true => {
                if self
                    .lid_awake_at
                    .is_some_and(|at| now < at + lid_awake::EVERY_MS as Millis)
                {
                    return;
                }
                self.lid_awake_at = Some(now);
                if let Some(at) = lid_awake::path() {
                    lid_awake::beat(&at, std::path::Path::new("/proc/uptime"));
                }
            }
            false => {
                if self.lid_awake_at.take().is_some() {
                    if let Some(at) = lid_awake::path() {
                        lid_awake::clear(&at);
                    }
                }
            }
        }
    }

    /// When the heartbeat for `lid.sh` was last written (Play-On, lid shut).
    pub fn lid_awake_at(&self) -> Option<Millis> {
        self.lid_awake_at
    }

    fn wake(&mut self) {
        let Phase::Doze { cart } = &mut self.phase else {
            return;
        };
        self.phase = match cart.take() {
            Some(cart) => Phase::Playing { cart },
            None => Phase::Shelf,
        };
        if let Some(power) = &mut self.power {
            power.on_open();
        }
    }

    pub fn on_doze_timeout(&mut self) {
        if !matches!(self.phase, Phase::Doze { .. }) {
            return;
        }
        self.begin_power_off();
    }

    fn power_press(&mut self) {
        if std::mem::take(&mut self.woke_on_press) {
            return;
        }
        match self.phase {
            Phase::Doze { .. } => self.wake(),
            _ => self.doze(),
        }
    }

    /// slotPlus 3.3: back from the player's own PICO-8 with Power held there, or asleep too
    /// long: power off as if here.
    pub fn power_off_now(&mut self) {
        self.begin_power_off();
    }

    fn hold_power(&mut self) {
        self.flush_resume();
        self.begin_power_off();
    }

    fn begin_repair(&mut self) {
        self.repair_prompt = false;
        if self.shutting_down() {
            return;
        }
        self.repairing = true;
        self.act_at = self.now() + SHUTDOWN_SHOW_MS;
        self.set_led(LedState::Off);
    }

    fn begin_restart(&mut self) {
        self.release_radio();
        if self.shutting_down() {
            return;
        }
        self.remember_shelf();
        self.restarting = true;
        self.act_at = self.now() + SHUTDOWN_SHOW_MS;
        self.set_led(LedState::Off);
    }

    fn open_core_picker(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        // A Lynx card turns over to the sockets for how it is held; slotPlus: a HuCard
        // has nothing inside, so it turns over just to show its back.
        // slotPlus: so does a disk card, to its B side.
        let disk = slot_ui::mould_of(cart) == slot_ui::Mould::Disk;
        if matches!(cart.platform, Platform::Lynx | Platform::Tg16) || disk {
            let seat = match cart.platform {
                Platform::Lynx => hold_picker::hold_for(&root, &cart.stem, &cart.rom),
                _ => Hold::Upright,
            };
            let now = self.now();
            let mut picker = HoldPicker::open(seat, now);
            if self.core_faces_ready() {
                picker.start(now);
            }
            self.hold_picker = Some(picker);
            self.shelf_mut().release_hold();
            self.play_held = None;
            return;
        }
        let now = self.now();
        // slotPlus 3.3: the Splore cart's board has how PICO-8 draws its screen to pick.
        if slot_store::pico8::is_splore(cart) {
            use slot_store::pico8::SploreScreen;
            let seat = Seat::Splore(SploreScreen::of(self.state.splore_fill));
            let both = SploreScreen::BOTH.map(Seat::Splore);
            let mut picker = Picker::open(&both, seat, now);
            if self.core_faces_ready() {
                picker.start(now);
            }
            self.core_picker = Some(picker);
            self.shelf_mut().release_hold();
            self.play_held = None;
            return;
        }
        // slotPlus: a system with one core has nothing to pick, though a WonderSwan cart
        // still opens to show its board.
        if Core::choices(cart.platform).len() < 2 && !slot_ui::shows_board_alone(cart.platform) {
            return;
        }
        let seat =
            slot_store::core_for_platform(&root, &cart.stem, cart.platform, self.state.gb_core);
        let mut board = Core::board(cart.platform);
        // slotPlus 3.3: a PICO-8 cart's second socket is for the player's own PICO-8, only when
        // it's on the card; without it the board is fake-08's alone.
        if cart.platform == Platform::Pico8 && slot_store::pico8::native(&root).is_none() {
            board = vec![Core::Fake08; 2];
        }
        // slotPlus (GKD): a Satellaview memory pack plays on Snes9x alone if arqSNES is on the
        // board (it starts the BS-X cartridge, not the pack's game).
        if slot_store::is_memory_pack(&root, &cart.stem, cart.platform)
            && Core::pair(cart.platform).contains(&Core::ArqSnes)
        {
            board = vec![Core::Snes9x; 2];
        }
        let cores: Vec<Seat> = board.into_iter().map(Seat::Core).collect();
        let mut picker = Picker::open(&cores, Seat::Core(seat), now);
        // slotPlus 3.3: a Game Boy board's three sockets are side by side along its foot.
        if matches!(cart.platform, Platform::Gb | Platform::Gbc) {
            picker = picker.in_a_row();
        }
        if self.core_faces_ready() {
            picker.start(now);
        }
        self.core_picker = Some(picker);
        self.shelf_mut().release_hold();
        self.play_held = None;
    }

    fn picker_open(&self) -> bool {
        self.core_picker.is_some() || self.hold_picker.is_some()
    }

    fn hold_picker_input(&mut self, action: Action) {
        use hold_picker::{Outcome as HoldOutcome, Press as HoldPress};
        let turn_only = self.selected_cart().map(|c| c.platform) != Some(Platform::Lynx);
        let press = match action {
            // slotPlus: a HuCard's back has nothing to choose; A or B puts it back.
            Action::GbaDown(Btn::A | Btn::B) if turn_only => HoldPress::Back,
            _ if turn_only => return,
            Action::GbaDown(Btn::Up) => HoldPress::Toward(Hold::Upright),
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => HoldPress::Toward(Hold::Left),
            Action::GbaDown(Btn::Right) | Action::ShelfRight => HoldPress::Toward(Hold::Right),
            Action::GbaDown(Btn::Down) => HoldPress::Toward(Hold::Flipped),
            Action::GbaDown(Btn::A) => HoldPress::Keep,
            Action::GbaDown(Btn::B) => HoldPress::Back,
            _ => return,
        };
        let now = self.now();
        let Some(picker) = &mut self.hold_picker else {
            return;
        };
        if let HoldOutcome::Write(hold) = picker.press(press, now) {
            let (Some(root), Some(cart)) = (
                self.root.clone(),
                self.shelf().carts.get(self.shelf().index),
            ) else {
                return;
            };
            if let Err(e) = hold_picker::write_hold(&root, &cart.stem, hold) {
                eprintln!(
                    "slot: lynx: could not write {}: {e}",
                    hold_picker::LYNX_HOLD_FILE
                );
            }
        }
    }

    fn core_faces_ready(&self) -> bool {
        let (Some((platform, stem)), Some(cart)) = (&self.core_faces_for, self.selected_cart())
        else {
            return false;
        };
        cart.platform == *platform && cart.stem == *stem
    }

    fn core_picker_input(&mut self, action: Action) {
        // The opened cart is a Menu context for the gestures, which send SELECT there as a
        // plain press when it's let go (SelectTap is only made on the shelf itself).
        if matches!(action, Action::SelectTap | Action::GbaDown(Btn::Select)) {
            return self.print_set();
        }
        let triangle = self.core_picker.as_ref().is_some_and(Picker::triangle);
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            // slotPlus 3.3: Up and Down reach the top of the GBA's triangle.
            Action::GbaDown(Btn::Up) if triangle => Press::Up,
            Action::GbaDown(Btn::Down) if triangle => Press::Down,
            Action::GbaDown(Btn::A) => Press::Keep,
            Action::GbaDown(Btn::B) => Press::Back,
            _ => return,
        };
        let now = self.now();
        let Some(picker) = &mut self.core_picker else {
            return;
        };
        // slotPlus: a board with only its own core on it: A or B closes it, nothing to move.
        let press = match (picker.alone(), press) {
            (true, Press::Left | Press::Right | Press::Up | Press::Down) => return,
            (true, _) => Press::Back,
            (false, press) => press,
        };
        let outcome = picker.press(press, now);
        // slotPlus 3.3: A solders the chip in, with a sizzle under the sparks.
        if matches!(outcome, Outcome::Write(_)) {
            self.sfx = Some(Sfx::Solder);
        }
        match outcome {
            Outcome::Write(Seat::Core(core)) => self.write_core(core),
            Outcome::Write(Seat::Splore(screen)) => {
                self.state.splore_fill = screen == slot_store::pico8::SploreScreen::Fill;
                self.persist();
            }
            _ => {}
        }
    }

    /// slotPlus 3.3: the seated game's link family (`link_family`), with its game code.
    fn seated_family(&self) -> Option<(Family, String)> {
        let cart = self.seated_cart()?;
        Family::of(cart.platform, &cart.code, &cart.title).map(|f| (f, cart.code.clone()))
    }

    /// slotPlus 3.3: the seated game's link family, and whether it has a Wireless Adapter.
    fn seated_link_family(&self) -> (Option<Family>, bool) {
        match self.seated_family() {
            Some((family, code)) => (Some(family), family.takes(&code, LinkKind::Wireless)),
            None => (None, false),
        }
    }

    fn open_game_menu(&mut self) {
        if self.game_menu.is_some() {
            return;
        }
        if self.link_active() {
            return self.refuse();
        }
        if matches!(
            self.core,
            Core::Cygne | Core::Lynx | Core::Gearsystem | Core::Ngp | Core::Pce
        ) {
            return self.refuse();
        }
        // slotPlus 3.4: PokeDaisy's games don't link (its Gen 3 games would otherwise take the
        // Pokémon link, which reloads them on armGBA, a core the PokeDaisy shelf doesn't run).
        if self.platform.is_pokedaisy() {
            self.hud.toast(Toast::NoLink, self.now());
            return;
        }
        if !self.has_wifi_hardware() {
            self.hud.toast(Toast::NoWifi, self.now());
            return;
        }
        // slotPlus 3.3: a game on armGBA, or a Pokémon game on any core, links on armGBA's
        // Separate link: each handheld runs its own game, so different carts of a generation
        // trade (`link_family`).
        let runs = self.core.runs(self.platform);
        if runs && (self.core == Core::Armgba || self.seated_family().is_some()) {
            let kind = self
                .seated()
                .map_or(LinkKind::Cable, |stem| self.link_mode(stem).0);
            self.link_hardware = kind;
            self.radio_down();
            self.radio.ask(RadioJob::Warm);
            self.learn_game();
            self.game_menu = Some(GameMenu::Pick(self.last_role));
            return;
        }
        if self.core == Core::Gambatte {
            self.hud.toast(Toast::NeedsMgba, self.now());
            return;
        }
        if self.core == Core::Mgba {
            let wireless = self
                .seated()
                .is_some_and(|stem| self.link_mode(stem).0 == LinkKind::Wireless);
            if wireless {
                self.hud.toast(Toast::NeedsGpsp, self.now());
                return;
            }
            self.link_hardware = LinkKind::Cable;
            self.radio_down();
            self.radio.ask(RadioJob::Warm);
            self.learn_game();
            self.game_menu = Some(GameMenu::Pick(self.last_role));
            return;
        }
        if self.platform != Platform::Gba {
            self.hud.toast(Toast::NoLink, self.now());
            return;
        }
        let carried = self
            .seated()
            .and_then(|stem| self.auto_link(stem))
            .is_some_and(|(cart, _)| link_carried(&cart.code, &cart.title));
        if !carried {
            self.hud.toast(Toast::NoLink, self.now());
            return;
        }
        if self.core != Core::Gpsp {
            self.hud.toast(Toast::NeedsGpsp, self.now());
            return;
        }
        let hardware = self
            .seated()
            .map_or(LinkKind::Cable, |stem| self.link_mode(stem).0);
        self.link_hardware = hardware;
        self.radio_down();
        self.radio.ask(RadioJob::Warm);
        self.learn_game();
        self.game_menu = Some(GameMenu::Pick(self.last_role));
    }

    fn game_menu_shortcut(&mut self) {
        let Some(client_id) = self.link_client_id() else {
            return self.open_game_menu();
        };
        let now = self.now();
        self.game_menu = Some(GameMenu::Linked {
            role: LinkRow::from_client_id(client_id),
            worked: now,
            since: now,
            opened: true,
        });
    }

    fn end_link_from_menu(&mut self) {
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::LinkEnded, self.now());
        self.unplug(role);
    }

    fn unplug(&mut self, role: LinkRow) {
        self.game_menu = Some(GameMenu::Unplug {
            role,
            since: self.now(),
        });
    }

    pub fn set_radio_jobs(&mut self, jobs: Box<dyn RadioJobs>) {
        self.radio = jobs;
    }

    pub fn set_update_jobs(&mut self, jobs: Box<dyn UpdateJobs>) {
        self.update_jobs = jobs;
    }

    pub fn studio(&self) -> Option<&crate::studio::Studio> {
        self.studio.as_ref()
    }

    fn open_studio(&mut self) {
        let wifi = self.wifi_up();
        let shelf = self.shelf();
        let picked = shelf.carts.get(shelf.index).cloned();
        if picked
            .as_ref()
            .is_some_and(|c| self.studio_saving.as_deref() == Some(c.stem.as_str()))
        {
            return;
        }
        let face = shelf.face(shelf.index);
        let under = picked
            .as_ref()
            .map_or([None; 2], |cart| shelf.behind(&cart.stem));
        if let Some(cart) = picked {
            self.studio_from = crate::studio_view::shelf_rect(self.canvas(), &cart);
            self.studio_shelf_face = face;
            self.studio_shelf_under = under;
            self.studio_opened = self.now();
            self.studio_marker = None;
            use slot_ui::house_label::LabelTag;
            let mut studio = crate::studio::Studio::new(cart, wifi);
            studio.marker_below =
                crate::studio_view::marker_rest(self.canvas().w, &studio.cart).deg != 0.0;
            let tag = self.root.as_deref().and_then(|root| {
                let label = crate::art::make::label_path(root, &studio.cart);
                slot_ui::house_label::label_tag(&std::fs::read(label).ok()?)
            });
            match tag {
                Some(LabelTag::Logo(ground)) => studio.adopt_logo(ground),
                Some(LabelTag::Text(ground)) => studio.adopt_text(ground),
                None => {}
            }
            self.studio = Some(studio);
            self.studio_art = None;
            self.studio_session += 1;
            self.studio_tex = None;
            self.studio_chips = None;
            self.studio_scene = None;
            self.studio_slips.clear();
            self.studio_prints = 0;
            self.studio_shuffled = f64::NEG_INFINITY;
            self.shelf_mut().release_hold();
            self.play_held = None;
            self.studio_fetched = false;
            self.studio_applied = false;
            if wifi {
                self.fetch_studio_art();
            }
        }
    }

    fn fetch_studio_art(&mut self) {
        // slotPlus (GKD): for the shape the player has chosen, so a made label fits it.
        let Some(cart) = self.studio.as_ref().map(|s| s.shaped()) else {
            return;
        };
        self.studio_fetched = true;
        self.art_pending += 1;
        self.hold_wifi();
        self.art_jobs.ask(ArtJob::StudioFetch(cart));
    }

    pub fn set_wifi(&mut self, wifi: crate::wifi::Wifi) {
        self.wifi = Some((wifi, std::time::Instant::now(), self.now()));
        self.wifi_held = false;
        self.wifi_scanning = false;
        self.wifi_boot_blocked = false;
    }

    pub fn wifi(&self) -> &crate::wifi::Snapshot {
        static NONE: std::sync::OnceLock<crate::wifi::Snapshot> = std::sync::OnceLock::new();
        match &self.wifi {
            Some((w, _, _)) => w.snapshot(),
            None => NONE.get_or_init(crate::wifi::Snapshot::default),
        }
    }

    pub fn wifi_send(&mut self, cmd: crate::wifi::Cmd) {
        if let Some((w, _, _)) = &mut self.wifi {
            w.send(cmd);
        }
    }

    fn hold_wifi(&mut self) {
        if !std::mem::replace(&mut self.wifi_held, true) {
            self.wifi_send(crate::wifi::Cmd::Hold);
        }
    }

    fn poll_wifi(&mut self) {
        let now = self.now();
        let Some((w, at, from)) = &mut self.wifi else {
            return;
        };
        w.poll(*at + std::time::Duration::from_millis(now.saturating_sub(*from)));
        if self.wifi_held && !w.busy() && !w.snapshot().held {
            self.wifi_held = false;
            self.wifi_wanted_at = Some(now + WIFI_RETRY_MS);
        }
        if let Phase::QuickMenu { row } = self.phase {
            if row.page() == QuickRow::ROMM && self.update.is_none() && !self.wifi_up() {
                self.keyboard = None;
                self.phase = Phase::QuickMenu {
                    row: QuickRow::Romm,
                };
                self.set_update(Some(UpdateState::Notice(NetNotice::NoNetwork)));
            }
        }
        if matches!(self.phase, Phase::RommPair) && self.update.is_none() && !self.wifi_up() {
            let row = match self.pair_for {
                PairFor::Romm => {
                    self.romm_jobs.ask(RommJob::CancelPair);
                    QuickRow::Romm
                }
                PairFor::RetroShelf => {
                    self.shelf_jobs.ask(crate::retroshelf::ShelfJob::CancelPair);
                    QuickRow::ShelfLink
                }
            };
            self.phase = Phase::QuickMenu { row };
            self.set_update(Some(UpdateState::Notice(NetNotice::NoNetwork)));
        }
    }

    pub fn take_core_stale(&mut self) -> bool {
        std::mem::take(&mut self.core_stale)
    }

    pub fn release_radio(&mut self) {
        self.wifi_wanted_at = None;
        if std::mem::take(&mut self.wifi_held) {
            self.wifi_send(if self.state.wifi_off {
                crate::wifi::Cmd::PowerOff
            } else {
                crate::wifi::Cmd::Release
            });
        }
    }

    pub fn wifi_up(&self) -> bool {
        let snap = self.wifi();
        snap.status.state == crate::wifi::State::Completed && snap.status.ip.is_some()
    }

    fn wifi_wanted(&self) -> bool {
        // slotPlus 3.4: a game with a set keeps Wi-Fi up while its badges are fetched (and
        // as it goes in, till the worker has looked), then lets it go.
        let fetching = self.badges_wanted
            || (matches!(self.phase, Phase::Inserting { .. })
                && self
                    .seated_cart()
                    .is_some_and(|c| self.achievement_sets.contains(&c.rom)));
        if fetching
            && matches!(self.phase, Phase::Inserting { .. } | Phase::Playing { .. })
            && crate::achievements_on()
            && !self.link_active()
            && !self.shutting_down()
            && !self.state.wifi_off
            && self.has_saved()
        {
            return true;
        }
        // slotPlus 3.3: Splore browses the BBS once slot has stepped aside, so Wi-Fi comes up
        // while its cart goes in, and stays up through the hand-off.
        if matches!(self.phase, Phase::Inserting { .. })
            && self.seated_cart().is_some_and(slot_store::pico8::is_splore)
        {
            return !self.shutting_down() && !self.state.wifi_off && self.has_saved();
        }
        matches!(
            self.phase,
            Phase::Shelf
                | Phase::QuickMenu { .. }
                | Phase::About
                | Phase::SetClock { .. }
                | Phase::Networks { .. }
                | Phase::NetworkScan { .. }
                | Phase::NetworkPage { .. }
                | Phase::RommPair
                | Phase::Unwrap { .. }
        ) && self.seated_cart().is_none()
            && !self.link_active()
            && self.prejoin.is_none()
            && !self.shutting_down()
            && !self.state.wifi_off
            && (self.has_saved()
                || matches!(
                    self.phase,
                    Phase::Networks { .. } | Phase::NetworkScan { .. } | Phase::NetworkPage { .. }
                ))
    }

    pub fn gb_core(&self) -> Core {
        self.state.gb_core
    }

    pub fn wifi_is_off(&self) -> bool {
        self.state.wifi_off
    }

    pub fn set_wifi_off(&mut self, off: bool) {
        if self.state.wifi_off == off {
            return;
        }
        self.state.wifi_off = off;
        self.persist();
        if off {
            self.wifi_wanted_at = None;
            self.wifi_held = false;
            self.wifi_boot_blocked = true;
            self.wifi_send(crate::wifi::Cmd::PowerOff);
        } else if self.wifi_wanted() {
            self.hold_wifi();
        }
    }

    pub fn wifi_configured(&self) -> bool {
        self.root.as_deref().is_some_and(crate::update::wifi_conf)
    }

    pub fn connect_wifi(&mut self) {
        if self.wifi_wanted() {
            self.hold_wifi();
        }
    }

    pub fn set_wifi_probe(&mut self, wlan0: PathBuf) {
        self.wifi_probe = Some((wlan0, 0));
    }

    fn has_wifi_hardware(&mut self) -> bool {
        if self.wifi_probe.as_ref().is_some_and(|(p, _)| p.exists()) {
            self.wifi_probe = None;
        }
        self.wifi_probe.is_none()
    }

    fn probe_wifi(&mut self) {
        let now = self.now();
        let Some((path, next)) = &mut self.wifi_probe else {
            return;
        };
        if now < *next {
            return;
        }
        match path.exists() {
            true => self.wifi_probe = None,
            false => *next = now + WIFI_PROBE_MS,
        }
    }

    fn steer_wifi(&mut self) {
        self.probe_wifi();
        let scan = matches!(self.phase, Phase::NetworkScan { .. })
            && self.keyboard.is_none()
            && !self.state.wifi_off;
        if scan != self.wifi_scanning {
            self.wifi_scanning = scan;
            if let Some((w, _, _)) = &mut self.wifi {
                w.want_scans(scan);
            }
        }
        self.poll_wifi();
        if self.state.wifi_off
            && !self.wifi_boot_blocked
            && self.wifi.is_some()
            && matches!(self.phase, Phase::Shelf)
        {
            self.wifi_boot_blocked = true;
            self.wifi_send(crate::wifi::Cmd::PowerOff);
        }
        if !self.wifi_wanted() {
            if !self.updating() {
                self.release_radio();
            }
            return;
        }
        let now = self.now();
        if self.wifi_up() && now.saturating_sub(self.wifi_sampled) >= WIFI_SAMPLE_MS {
            self.wifi_sampled = now;
            if let Some(rssi) = crate::update::wifi_rssi() {
                self.wifi_bars = crate::update::signal_bars(rssi);
            }
        }
        if self.wifi_held {
            return;
        }
        let now = self.now();
        let since = *self.wifi_wanted_at.get_or_insert(now);
        if now.saturating_sub(since) >= WIFI_SETTLE_MS {
            self.hold_wifi();
        }
    }

    /// slotPlus Shelf Life: every face is drawn again, as a setting changed how carts look.
    fn reface_all(&mut self) {
        for (_, shelf) in self.shelves.iter_mut() {
            for i in 0..shelf.carts.len() {
                self.orphaned.extend(shelf.take_face(i));
            }
        }
        self.core_stale = true;
    }

    fn reface(&mut self, stem: &str) {
        for (_, shelf) in self.shelves.iter_mut() {
            for i in 0..shelf.carts.len() {
                if shelf.carts[i].stem == stem {
                    self.orphaned.extend(shelf.take_face(i));
                }
            }
        }
        self.core_stale = true;
    }

    fn tick_marker(&mut self, now: f64) {
        let want = self.studio_writing.is_some()
            || self.studio.as_ref().is_some_and(|s| {
                matches!(s.screen, crate::studio::Screen::Sheet { .. })
                    && s.sheet.contains(&crate::studio::LabelKind::Hand)
            });
        let ready = self.studio_tex.as_ref().is_some_and(|t| t.hand.is_some());
        let out = self.studio_marker.is_some_and(|(out, _)| out);
        let want = want && (out || self.studio_scene.is_none());
        match self.studio_marker {
            None if ready => {
                let since = if want { now } else { f64::NEG_INFINITY };
                self.studio_marker = Some((want, since));
            }
            Some((was, _)) if was != want => self.studio_marker = Some((want, now)),
            _ => {}
        }
    }

    fn marker_out(&self) -> (f32, f32) {
        use crate::studio::{MARKER_SLIDE_MS, UNCAP_MS};
        let Some((out, since)) = self.studio_marker else {
            return (0.0, 0.0);
        };
        let t = (self.now() as f64 - since) as f32;
        let part = |from: f32, len: f32| ease(((t - from) / len).clamp(0.0, 1.0));
        if out {
            (part(0.0, MARKER_SLIDE_MS), part(MARKER_SLIDE_MS, UNCAP_MS))
        } else {
            (
                1.0 - part(UNCAP_MS, MARKER_SLIDE_MS),
                1.0 - part(0.0, UNCAP_MS),
            )
        }
    }

    fn tick_tray(&mut self, now: f64) {
        use crate::studio::LabelKind;
        if let Some(t0) = self.studio_writing {
            let writing = self.studio.as_ref().is_some_and(|s| s.writing());
            if !writing {
                self.studio_writing = None;
            } else if now - t0 >= crate::studio::WRITE_MS + self.write_lead() {
                self.studio_writing = None;
                let done = self.studio.as_mut().and_then(|s| s.written());
                if let Some(crate::studio::Effect::Apply(kind)) = done {
                    self.studio_apply(kind);
                }
            }
        }
        self.tick_marker(now);
        if self.studio_scene.is_some() {
            return;
        }
        let Some(studio) = &self.studio else {
            return;
        };
        if !matches!(studio.screen, crate::studio::Screen::Sheet { .. }) {
            self.studio_slips.clear();
            return;
        }
        let picked = match studio.screen {
            crate::studio::Screen::Sheet { at } => studio.sheet.get(at).copied(),
            _ => None,
        };
        if picked != self.studio_picked.map(|(kind, _)| kind) {
            self.studio_picked = picked.map(|kind| (kind, now));
        }
        let Some(studio) = &self.studio else {
            return;
        };
        let t = crate::studio_view::tray(self.canvas().w, &studio.shaped());
        let sheet = studio.sheet.clone();
        let ready: Vec<LabelKind> = [
            LabelKind::Existing,
            LabelKind::Real,
            LabelKind::Logo,
            LabelKind::Hand,
        ]
        .into_iter()
        .filter(|k| self.studio_face(*k).is_some())
        .collect();
        let before = self.studio_slips.len();
        crate::studio::tray_step(
            &mut self.studio_slips,
            &sheet,
            &|k| ready.contains(&k),
            now,
            t.slip_h,
            t.bottom,
        );
        if self.studio_slips.len() > before {
            self.studio_prints += 1;
        }
    }

    pub fn studio_slip_count(&self) -> usize {
        self.studio_slips.len()
    }

    pub fn studio_session(&self) -> u64 {
        self.studio_session
    }

    pub fn studio_preview(&self) -> Option<crate::studio_faces::PreviewJob> {
        let studio = self.studio.as_ref()?;
        let mut cart = studio.cart.clone();
        cart.shell = studio.shell;
        cart.label = None;
        let art = self.studio_art.as_ref();
        Some(crate::studio_faces::PreviewJob {
            session: self.studio_session,
            gen: 0,
            cart,
            ground: studio.preview_ground(),
            text: studio.wearing_text(),
            marker: studio.writing() || studio.sheet.contains(&crate::studio::LabelKind::Hand),
            real: art.and_then(|a| a.real.clone()),
            logo: art.and_then(|a| a.logo.clone()),
            wheel: art.and_then(|a| a.wheel.clone()),
            existing: studio.cart.label.clone(),
            look: art.and_then(|a| a.look.clone()),
        })
    }

    pub fn set_studio_tex(&mut self, tex: StudioTex) {
        let worn = tex
            .faces
            .iter()
            .any(|(k, _)| *k == crate::studio::LabelKind::Existing);
        if let Some(studio) = self.studio.as_mut().filter(|s| s.cart.label.is_some()) {
            if !worn {
                studio.label_unreadable();
            }
        }
        self.studio_tex = Some(tex);
    }

    pub fn studio_tex(&self) -> Option<&StudioTex> {
        self.studio_tex.as_ref()
    }

    pub fn set_studio_chips(&mut self, chips: (TexId, u32, u32)) {
        self.studio_chips = Some(chips);
    }

    pub fn set_studio_paper(&mut self, liner: TexId, disc: TexId) {
        self.studio_liner = Some(liner);
        self.studio_disc = Some(disc);
    }

    pub fn set_studio_legend(
        &mut self,
        key: (crate::studio::Legend, bool, bool),
        face: (TexId, u32),
    ) {
        self.studio_legends.insert(key, face);
    }

    pub fn studio_wanted_text(&self) -> Vec<(String, crate::studio_view::Style)> {
        use crate::studio_view::{view, Item};
        let Some(studio) = &self.studio else {
            return Vec::new();
        };
        let mut wanted: Vec<_> = view(studio, self.canvas().w)
            .items
            .into_iter()
            .filter_map(|i| match i {
                Item::Text { text, style, .. } => Some((text, style)),
                _ => None,
            })
            .collect();
        wanted.retain(|k| !self.studio_text.contains_key(k));
        wanted
    }

    pub fn set_studio_text(
        &mut self,
        key: (String, crate::studio_view::Style),
        face: (TexId, u32, u32),
    ) {
        if key.0.len() == 7 && key.0.starts_with('#') {
            if let Some(old) = self.studio_hex.replace(key.clone()) {
                self.orphaned
                    .extend(self.studio_text.remove(&old).map(|f| f.0));
            }
        }
        self.studio_text.insert(key, face);
    }

    fn studio_face(&self, kind: crate::studio::LabelKind) -> Option<TexId> {
        use crate::studio::LabelKind;
        let tex = self.studio_tex.as_ref()?;
        let find = |k| tex.faces.iter().find(|(f, _)| *f == k).map(|(_, t)| *t);
        match kind {
            LabelKind::Existing => find(LabelKind::Existing).or(find(LabelKind::Hand)),
            _ => find(kind),
        }
    }

    fn studio_shown(&self) -> crate::studio::LabelKind {
        self.studio
            .as_ref()
            .map_or(crate::studio::LabelKind::Hand, |s| s.shown_label())
    }

    fn studio_cart_rect(&self) -> [f32; 4] {
        let Some(studio) = &self.studio else {
            return [0.0; 4];
        };
        let l = crate::studio_view::layout(self.canvas().w, studio.cart.platform);
        [
            l.cart_x,
            l.cart_y + self.canvas().inset_y(),
            l.cart_w,
            l.cart_h,
        ]
    }

    #[allow(clippy::too_many_arguments)]
    fn studio_put_text(
        &self,
        text: &str,
        style: crate::studio_view::Style,
        align: crate::studio_view::Align,
        x: f32,
        y: f32,
        alpha: f32,
        scale: f32,
        out: &mut Vec<Draw>,
    ) {
        use crate::studio_view::Align;
        let Some(&(tex, w, h)) = self.studio_text.get(&(text.to_string(), style)) else {
            return;
        };
        let (w, h) = (w as f32 * scale, h as f32 * scale);
        let pad = slot_ui::MENU_PAD as f32 * scale;
        let x = match align {
            Align::Left => x - pad,
            Align::Center => x - w / 2.0,
            Align::Right => x - w + pad,
        };
        out.push(Draw::Tex {
            x: x.floor(),
            y,
            w,
            h,
            tex,
            alpha,
        });
    }

    /// How far down the label printer and its slips are drawn: with the 480 band, but on a
    /// canvas whose band rests on the footer (the GKD) the printer hangs from the top of
    /// the screen, not from the middle of it.
    fn sheet_shift(&self) -> f32 {
        match slot_gfx::low_band() {
            true => 0.0,
            false => self.canvas().inset_y(),
        }
    }

    fn draw_studio(&self, out: &mut Vec<Draw>) {
        use crate::studio_view::{view, Item};
        let Some(studio) = &self.studio else {
            return;
        };
        let canvas = self.canvas();
        let since = self.studio_closing.unwrap_or(self.studio_opened);
        let t = (self.now().saturating_sub(since) as f32 / STUDIO_SLIDE_MS).min(1.0);
        if self.studio_closing.is_some() || t < 1.0 {
            let e = if self.studio_closing.is_some() {
                1.0 - ease(t)
            } else {
                ease(t)
            };
            self.draw_background(out);
            self.shelf()
                .draw_row(canvas, Some(&studio.cart.stem), 0.0, 0.0, 1.0, out);
            self.draw_studio_ground((e - 1.0) * self.canvas().h, out);
            self.draw_studio_cart(out);
            return draw_empty_slot(canvas, self.slot_faces, out);
        }
        self.draw_studio_ground(0.0, out);
        let shown = view(studio, canvas.w);
        let applying = self.studio_scene.is_some()
            && matches!(studio.screen, crate::studio::Screen::Sheet { .. });
        for item in &shown.items {
            let start = out.len();
            match item {
                Item::Cart => self.draw_studio_cart(out),
                Item::Sheet => self.draw_studio_sheet(out),
                Item::Text { .. } if applying => {}
                Item::Text {
                    text,
                    style,
                    align,
                    x,
                    y,
                    alpha,
                    scale,
                } => self.studio_put_text(text, *style, *align, *x, *y, *alpha, *scale, out),
                Item::Rect { x, y, w, h, color } => out.push(Draw::Rect {
                    x: *x,
                    y: *y,
                    w: *w,
                    h: *h,
                    colour: *color,
                }),
                Item::Chip {
                    cell,
                    row,
                    x,
                    y,
                    selected,
                } => self.draw_studio_chip(*cell, *row, *x, *y, *selected, out),
                Item::Dot { x, y, size, alpha } => {
                    if let Some(disc) = self.studio_disc {
                        out.push(Draw::Tex {
                            x: *x,
                            y: *y,
                            w: *size,
                            h: *size,
                            tex: disc,
                            alpha: *alpha,
                        });
                    }
                }
            }
            match item {
                Item::Cart => {}
                Item::Sheet => shift_down(&mut out[start..], self.sheet_shift()),
                _ => shift_down(&mut out[start..], canvas.inset_y()),
            }
        }
        if shown.closed_bar {
            slot_ui::draw_plugged_slot(canvas, self.plugged_face, 1.0, out);
        } else {
            draw_empty_slot(canvas, self.slot_faces, out);
        }
        if let (Some(scene), Some(tex)) = (&self.studio_scene, &self.studio_tex) {
            self.draw_apply_cart(scene, tex, true, out);
        }
        self.draw_studio_legends(studio, out);
    }

    fn draw_studio_chip(
        &self,
        cell: u32,
        row: u32,
        x: f32,
        y: f32,
        selected: bool,
        out: &mut Vec<Draw>,
    ) {
        let Some((tex, w, h)) = self.studio_chips else {
            return;
        };
        let size = crate::studio_faces::CHIP as f32;
        let grow = if selected { 3.0 } else { 0.0 };
        if let (true, Some(disc)) = (selected, self.studio_disc) {
            let ring = size + 2.0 * grow + 6.0;
            out.push(Draw::Tex {
                x: x - grow - 3.0,
                y: y - grow - 3.0,
                w: ring,
                h: ring,
                tex: disc,
                alpha: 1.0,
            });
        }
        let cell_w = crate::studio_faces::CHIP as f32 / w as f32;
        let cell_h = crate::studio_faces::CHIP as f32 / h as f32;
        out.push(Draw::Part {
            x: x - grow,
            y: y - grow,
            w: size + 2.0 * grow,
            h: size + 2.0 * grow,
            tex,
            alpha: 1.0,
            uv: [cell as f32 * cell_w, row as f32 * cell_h, cell_w, cell_h],
        });
    }

    fn draw_studio_legends(&self, studio: &crate::studio::Studio, out: &mut Vec<Draw>) {
        use crate::studio::{Legend, Screen};
        let mut legends = studio.legends();
        if let Screen::Sheet { at } = studio.screen {
            let now = self.now() as f64;
            let picked = studio.sheet.get(at).copied();
            let ready = self
                .studio_slips
                .iter()
                .any(|s| Some(s.kind) == picked && !s.moving(now));
            if !ready || self.studio_scene.is_some() {
                legends.retain(|l| *l != Legend::Apply);
            }
            if self.studio_scene.is_some() {
                legends.retain(|l| *l != Legend::Write);
            }
        }
        let n = legends.len();
        let light = self.light();
        if n <= 2 {
            for (i, legend) in legends.iter().enumerate() {
                if let Some(face) = self.studio_legends.get(&(*legend, i == 0, light)) {
                    self.draw_side_legend(*face, i == 1, self.legend_y(), out);
                }
            }
            return;
        }
        let faces: Vec<_> = legends
            .iter()
            .enumerate()
            .filter_map(|(i, l)| self.studio_legends.get(&(*l, i < n / 2, light)).copied())
            .collect();
        let total: f32 = faces.iter().map(|f| f.1 as f32).sum();
        let gap = (self.canvas().w - total) / (faces.len() + 1) as f32;
        let mut x = gap;
        for (tex, w) in faces {
            out.push(Draw::Tex {
                x: x.floor(),
                y: self.legend_y(),
                w: w as f32,
                h: MOUTH_H,
                tex,
                alpha: 1.0,
            });
            x += w as f32 + gap;
        }
    }

    fn draw_studio_cart(&self, out: &mut Vec<Draw>) {
        let since = self.studio_closing.unwrap_or(self.studio_opened);
        let t = (self.now().saturating_sub(since) as f32 / STUDIO_SLIDE_MS).min(1.0);
        let e = if self.studio_closing.is_some() {
            1.0 - ease(t)
        } else {
            ease(t)
        };
        let (from, to) = (self.studio_from, self.studio_cart_rect());
        let at = |i: usize| from[i] + (to[i] - from[i]) * e;
        let rect = [at(0), at(1), at(2), at(3)];
        let centre = [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0];
        let corners = crate::studio_view::turned(rect, centre, crate::studio_view::CART_TILT * e);
        let quad = |tex: TexId| Draw::Quad {
            corners,
            tex,
            uv: [0.0, 0.0, 1.0, 1.0],
            alpha: 1.0,
        };
        let Some(tex) = &self.studio_tex else {
            for under in self.studio_shelf_under.into_iter().flatten() {
                out.push(quad(under));
            }
            if let Some(face) = self.studio_shelf_face {
                out.push(quad(face));
            }
            return;
        };
        for under in tex.under.into_iter().flatten() {
            out.push(quad(under));
        }
        if let Some(scene) = &self.studio_scene {
            return self.draw_apply_cart(scene, tex, false, out);
        }
        if let (Some(t0), Some(hand)) = (self.studio_writing, &tex.hand) {
            let gone = self.now() as f64 - t0;
            let peel = crate::studio::PEEL_MS;
            if gone < peel {
                out.push(quad(tex.bare));
                let worn = self.studio.as_ref().map(|s| s.wearing);
                let worn = worn.and_then(|k| self.studio_face(k));
                if let Some(old) = worn.or(self.studio_face(crate::studio::LabelKind::Existing)) {
                    self.draw_peel(tex, old, gone, out);
                }
                return;
            }
            out.push(quad(hand.blank));
            return self.draw_ink(hand, tex, rect, t0, out);
        }
        let shown = self.studio_face(self.studio_shown());
        if let Some(face) = shown.or(self.studio_face(crate::studio::LabelKind::Existing)) {
            out.push(quad(face));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn studio_sticker(
        &self,
        face: TexId,
        tex: &StudioTex,
        well: [u32; 4],
        rect: [f32; 4],
        flat: f32,
        curl: f32,
        pose: slot_ui::sticker_curl::Pose,
        out: &mut Vec<Draw>,
    ) {
        let (fw, fh) = (tex.w as f32, tex.h as f32);
        let focus = [self.canvas().w / 2.0, 240.0];
        for strip in slot_ui::sticker_curl::strips(rect, flat, curl, &pose, focus) {
            let (t, uv) = match (strip.back, self.fetch_paper) {
                (true, Some(paper)) => (paper, [0.0, 0.0, 1.0, 1.0]),
                _ => (
                    face,
                    [
                        (well[0] as f32 + strip.uv[0] * well[2] as f32) / fw,
                        well[1] as f32 / fh,
                        strip.uv[2] * well[2] as f32 / fw,
                        well[3] as f32 / fh,
                    ],
                ),
            };
            out.push(Draw::Quad {
                corners: strip.corners,
                tex: t,
                uv,
                alpha: 1.0,
            });
        }
    }

    fn draw_peel(&self, tex: &StudioTex, old: TexId, gone: f64, out: &mut Vec<Draw>) {
        use crate::studio::{apply_stage, ApplyStage};
        use crate::studio_view::well_of;
        use slot_ui::sticker_curl::Pose;
        let Some(studio) = &self.studio else {
            return;
        };
        let [x, y, w, h] = self.studio_cart_rect();
        let well = well_of(&studio.shaped());
        let (sx, sy) = (w / tex.w as f32, h / tex.h as f32);
        let rect = [
            x + well[0] as f32 * sx,
            y + well[1] as f32 * sy,
            well[2] as f32 * sx,
            well[3] as f32 * sy,
        ];
        let centre = [x + w / 2.0, y + h / 2.0];
        let tilt = crate::studio_view::CART_TILT;
        let seat = crate::studio_view::turned(rect, centre, tilt)[0];
        let (dx, dy) = (seat[0] - rect[0], seat[1] - rect[1]);
        let (stage, p) = apply_stage(gone);
        let (flat, curl, pose) = match stage {
            ApplyStage::Peel => {
                let q = p * p;
                let seated = Pose {
                    x: dx,
                    y: dy,
                    z: 0.0,
                    turn_deg: tilt,
                    scale: 1.0,
                };
                (1.0 - q, 150.0 + 270.0 * q, seated)
            }
            ApplyStage::Toss => {
                let (q, arc) = (p * p, (p * std::f32::consts::PI).sin());
                let pose = Pose {
                    x: dx - 520.0 * q,
                    y: dy - 60.0 * q - 50.0 * arc,
                    z: 90.0 * arc,
                    turn_deg: tilt - 24.0 * q,
                    scale: 1.0,
                };
                (0.0, 420.0, pose)
            }
            _ => return,
        };
        self.studio_sticker(old, tex, well, rect, flat, curl, pose, out);
    }

    fn draw_apply_cart(
        &self,
        scene: &crate::studio::ApplyScene,
        tex: &StudioTex,
        top: bool,
        out: &mut Vec<Draw>,
    ) {
        use crate::studio::{apply_stage, ApplyStage};
        use crate::studio_view::{tray, well_of, SLIP_PAD, TRAY_TOP};
        use slot_ui::sticker_curl::Pose;
        let Some(studio) = &self.studio else {
            return;
        };
        let [x, y, w, h] = self.studio_cart_rect();
        let well = well_of(&studio.shaped());
        let (sx, sy) = (w / tex.w as f32, h / tex.h as f32);
        let rect = [
            x + well[0] as f32 * sx,
            y + well[1] as f32 * sy,
            well[2] as f32 * sx,
            well[3] as f32 * sy,
        ];
        let t = tray(self.canvas().w, &studio.shaped());
        let spot = [
            t.x + SLIP_PAD,
            TRAY_TOP + self.sheet_shift() + scene.used_y + SLIP_PAD,
        ];
        let centre = [x + w / 2.0, y + h / 2.0];
        let tilt = crate::studio_view::CART_TILT;
        let cart = crate::studio_view::turned([x, y, w, h], centre, tilt);
        let seat = crate::studio_view::turned(rect, centre, tilt)[0];
        let (dx, dy) = (seat[0] - rect[0], seat[1] - rect[1]);
        let seated = Pose {
            x: dx,
            y: dy,
            z: 0.0,
            turn_deg: tilt,
            scale: 1.0,
        };
        let pose_at = |p: f32| {
            let arc = (p * std::f32::consts::PI).sin();
            Pose {
                x: dx + (spot[0] - seat[0]) * p,
                y: dy + (spot[1] - seat[1]) * p - 30.0 * arc,
                z: 90.0 * arc,
                turn_deg: tilt * (1.0 - p),
                scale: 1.0 + (t.sticker_w / rect[2] - 1.0) * p,
            }
        };
        let (stage, p) = apply_stage(self.now() as f64 - scene.started);
        let (Some(old), Some(new)) = (self.studio_face(scene.was), self.studio_face(scene.chosen))
        else {
            return;
        };
        let inked = match scene.was {
            crate::studio::LabelKind::Hand => true,
            crate::studio::LabelKind::Existing => {
                self.studio.as_ref().is_some_and(|s| s.cart.label.is_none())
            }
            _ => false,
        };
        let base = if inked { old } else { tex.bare };
        if !top {
            out.push(Draw::Quad {
                corners: cart,
                tex: base,
                uv: [0.0, 0.0, 1.0, 1.0],
                alpha: 1.0,
            });
            return;
        }
        let stick = |t: TexId, flat: f32, curl: f32, pose: Pose, out: &mut Vec<Draw>| {
            self.studio_sticker(t, tex, well, rect, flat, curl, pose, out)
        };
        match stage {
            ApplyStage::Peel | ApplyStage::Toss if inked => {}
            ApplyStage::Peel => {
                let q = p * p;
                stick(old, 1.0 - q, 150.0 + 270.0 * q, seated, out);
            }
            ApplyStage::Toss => {
                let (q, arc) = (p * p, (p * std::f32::consts::PI).sin());
                let pose = Pose {
                    x: dx - 520.0 * q,
                    y: dy - 60.0 * q - 50.0 * arc,
                    z: 90.0 * arc,
                    turn_deg: tilt - 24.0 * q,
                    scale: 1.0,
                };
                stick(old, 0.0, 420.0, pose, out);
            }
            ApplyStage::Lift => stick(new, 1.0 - p, 150.0, pose_at(1.0), out),
            ApplyStage::ToCart => stick(new, 0.0, 150.0, pose_at(1.0 - p), out),
            ApplyStage::Roll => stick(new, p, 150.0, seated, out),
        }
    }

    fn draw_studio_ground(&self, top: f32, out: &mut Vec<Draw>) {
        let w = self.canvas().w;
        let h = self.canvas().h;
        out.push(Draw::Rect {
            x: 0.0,
            y: top,
            w,
            h,
            colour: [0.122, 0.267, 0.216, 1.0],
        });
        let line = |x: f32, y: f32, w: f32, h: f32, a: f32| Draw::Rect {
            x,
            y,
            w,
            h,
            colour: [0.82, 0.92, 0.78, a],
        };
        for i in 0..(w as usize / 24 + 1) {
            let a = if i % 5 == 0 { 0.34 } else { 0.13 };
            out.push(line(i as f32 * 24.0, top, 1.0, h, a));
        }
        for i in 0..(h as usize / 24 + 1) {
            let a = if i % 5 == 0 { 0.34 } else { 0.13 };
            out.push(line(0.0, top + i as f32 * 24.0, w, 1.0, a));
        }
    }

    fn draw_slip(
        &self,
        kind: Option<crate::studio::LabelKind>,
        y: f32,
        shift: f32,
        zoom: f32,
        out: &mut Vec<Draw>,
    ) {
        use crate::studio_view::{tray, well_of, SLIP_PAD};
        let (Some(studio), Some(liner)) = (&self.studio, self.studio_liner) else {
            return;
        };
        let t = tray(self.canvas().w, &studio.shaped());
        let (w, h) = (t.slip_w * zoom, t.slip_h * zoom);
        let (x, y) = (t.x + shift - (w - t.slip_w) / 2.0, y - (h - t.slip_h) / 2.0);
        out.push(Draw::Rect {
            x: x + 1.0,
            y: y + 3.0,
            w,
            h,
            colour: [0.0, 0.0, 0.0, 0.4],
        });
        out.push(Draw::Tex {
            x,
            y,
            w,
            h,
            tex: liner,
            alpha: 1.0,
        });
        let (Some(kind), Some(tex)) = (kind, &self.studio_tex) else {
            return;
        };
        let Some(face) = self.studio_face(kind) else {
            return;
        };
        let well = well_of(&studio.shaped());
        let (fw, fh) = (tex.w as f32, tex.h as f32);
        out.push(Draw::Part {
            x: x + SLIP_PAD * zoom,
            y: y + SLIP_PAD * zoom,
            w: t.sticker_w * zoom,
            h: t.sticker_h * zoom,
            tex: face,
            alpha: 1.0,
            uv: [
                well[0] as f32 / fw,
                well[1] as f32 / fh,
                well[2] as f32 / fw,
                well[3] as f32 / fh,
            ],
        });
    }

    fn write_lead(&self) -> f64 {
        crate::studio::PEEL_MS
    }

    fn write_progress(&self, t0: f64) -> f32 {
        ((self.now() as f64 - t0 - self.write_lead()) / crate::studio::WRITE_MS).clamp(0.0, 1.0)
            as f32
    }

    fn label_quad(&self, tex: &StudioTex, rect: [f32; 4]) -> ([f32; 4], [f32; 2], f32) {
        let Some(studio) = &self.studio else {
            return ([0.0; 4], [0.0; 2], 0.0);
        };
        let well = crate::studio_view::well_of(&studio.shaped());
        let (sx, sy) = (rect[2] / tex.w as f32, rect[3] / tex.h as f32);
        let label = [
            rect[0] + well[0] as f32 * sx,
            rect[1] + well[1] as f32 * sy,
            well[2] as f32 * sx,
            well[3] as f32 * sy,
        ];
        (
            label,
            [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0],
            crate::studio_view::CART_TILT,
        )
    }

    fn draw_ink(
        &self,
        hand: &HandTex,
        tex: &StudioTex,
        rect: [f32; 4],
        t0: f64,
        out: &mut Vec<Draw>,
    ) {
        let frames = hand.pens.len();
        if frames == 0 {
            return;
        }
        let ink_p = ((self.write_progress(t0) - WRITE_LEAD) / WRITE_SPAN).clamp(0.0, 1.0);
        if ink_p <= 0.0 {
            return;
        }
        let f = ((ink_p * frames as f32).ceil() as usize).clamp(1, frames) - 1;
        let cols = crate::studio_faces::HAND_COLS;
        let (cw, ch) = hand.cell;
        let (aw, ah) = (hand.size.0 as f32, hand.size.1 as f32);
        let (cx, cy) = ((f as u32 % cols) * cw, (f as u32 / cols) * ch);
        let (label, centre, tilt) = self.label_quad(tex, rect);
        out.push(Draw::Quad {
            corners: crate::studio_view::turned(label, centre, tilt),
            tex: hand.atlas,
            uv: [
                cx as f32 / aw,
                cy as f32 / ah,
                cw as f32 / aw,
                ch as f32 / ah,
            ],
            alpha: 1.0,
        });
    }

    fn draw_marker(&self, out: &mut Vec<Draw>) {
        use crate::studio_view::{marker_len, marker_rest, turned};
        let (Some(studio), Some(tex)) = (&self.studio, &self.studio_tex) else {
            return;
        };
        let Some(hand) = tex.hand.as_ref() else {
            return;
        };
        let mh = marker_len(self.canvas().w, studio.cart.platform);
        let mw = mh * slot_ui::hand::MARKER_W as f32 / slot_ui::hand::MARKER_H as f32;
        let laid = marker_rest(self.canvas().w, &studio.shaped());
        let rest = [laid.at[0], laid.at[1] + self.canvas().inset_y()];
        let small = laid.len / mh;
        let cap = [laid.cap[0], laid.cap[1] + self.canvas().inset_y()];
        let picked = match studio.screen {
            crate::studio::Screen::Sheet { at } => studio.sheet.get(at).copied(),
            _ => None,
        };
        let held = picked == Some(crate::studio::LabelKind::Hand);
        let sprite = |centre: [f32; 2], deg: f32, k: f32, tex: TexId, out: &mut Vec<Draw>| {
            let (w, h) = (mw * k, mh * k);
            let box_ = [centre[0] - w / 2.0, centre[1] - h / 2.0, w, h];
            out.push(Draw::Quad {
                corners: turned(box_, centre, deg),
                tex,
                uv: [0.0, 0.0, 1.0, 1.0],
                alpha: 1.0,
            });
        };
        let Some(t0) = self.studio_writing else {
            let (slide, uncap) = self.marker_out();
            if slide <= 0.0 {
                return;
            }
            let settled = slide >= 1.0 && uncap >= 1.0;
            let held = held && settled;
            let lift = if held { -10.0 } else { 0.0 };
            if !settled {
                let drop = (1.0 - slide) * (self.canvas().h - rest[1] + mh * small);
                let body = [rest[0], rest[1] + drop];
                let r = laid.deg.to_radians();
                let pull = (uncap * std::f32::consts::PI).sin() * mh * small * 0.12;
                let off = [
                    body[0] - r.sin() * pull + (cap[0] - body[0]) * uncap,
                    body[1] + r.cos() * pull + (cap[1] - body[1]) * uncap,
                ];
                let deg = laid.deg + (laid.cap_deg - laid.deg) * uncap;
                sprite(body, laid.deg, small, hand.body, out);
                sprite(off, deg, small, hand.cap, out);
                return;
            }
            if held {
                let (gw, gh) = slot_ui::hand::glow_size();
                let (sw, sh) = slot_ui::hand::marker_size();
                let (kx, ky) = (gw as f32 / sw as f32, gh as f32 / sh as f32);
                for (at, deg, tex) in [
                    (cap, laid.cap_deg, hand.cap_glow),
                    (rest, laid.deg, hand.body_glow),
                ] {
                    let (w, h) = (mw * small * kx, mh * small * ky);
                    let c = [at[0], at[1] + lift];
                    out.push(Draw::Quad {
                        corners: turned([c[0] - w / 2.0, c[1] - h / 2.0, w, h], c, deg),
                        tex,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        alpha: MARKER_GLOW,
                    });
                }
            }
            sprite([cap[0], cap[1] + lift], laid.cap_deg, small, hand.cap, out);
            sprite([rest[0], rest[1] + lift], laid.deg, small, hand.body, out);
            return;
        };
        let frames = hand.pens.len();
        if frames == 0 {
            return;
        }
        let p = self.write_progress(t0);
        let ink_p = ((p - WRITE_LEAD) / WRITE_SPAN).clamp(0.0, 1.0);
        let at = ink_p * (frames - 1) as f32;
        let lo = at.floor() as usize;
        let hi = (lo + 1).min(frames - 1);
        let fr = at - at.floor();
        let pen = [
            hand.pens[lo][0] + (hand.pens[hi][0] - hand.pens[lo][0]) * fr,
            hand.pens[lo][1] + (hand.pens[hi][1] - hand.pens[lo][1]) * fr,
        ];
        let (label, centre, tilt) = self.label_quad(tex, self.studio_cart_rect());
        let (cw, ch) = hand.cell;
        let flat = [
            label[0] + pen[0] * label[2] / cw as f32,
            label[1] + pen[1] * label[3] / ch as f32,
        ];
        let tip = turned([flat[0], flat[1], 0.0, 0.0], centre, tilt)[0];
        let away = if p < WRITE_LEAD {
            1.0 - p / WRITE_LEAD
        } else if p > WRITE_LEAD + WRITE_SPAN {
            (p - WRITE_LEAD - WRITE_SPAN) / (1.0 - WRITE_LEAD - WRITE_SPAN)
        } else {
            0.0
        };
        let e = away * away * (3.0 - 2.0 * away);
        let r = laid.deg.to_radians();
        let half = laid.len / 2.0;
        let end = [rest[0] - r.sin() * half, rest[1] + r.cos() * half];
        let nib = [
            tip[0] + (end[0] - tip[0]) * e,
            tip[1] + (end[1] - tip[1]) * e,
        ];
        let deg = 24.0 + (laid.deg - 24.0) * e;
        let k = 1.0 + (small - 1.0) * e;
        let r = deg.to_radians();
        let half = mh * k / 2.0;
        let centre = [nib[0] + r.sin() * half, nib[1] - r.cos() * half];
        sprite(cap, laid.cap_deg, small, hand.cap, out);
        sprite(centre, deg, k, hand.body, out);
    }

    pub fn studio_apart(&self) -> f32 {
        let Some(studio) = &self.studio else {
            return 0.0;
        };
        let t = crate::studio_view::tray(self.canvas().w, &studio.shaped());
        if t.bottom >= t.slip_h {
            return 0.0;
        }
        crate::studio::slip_shuffle(self.now() as f64 - self.studio_shuffled) * SLIP_SHUFFLE_PX
    }

    fn draw_studio_sheet(&self, out: &mut Vec<Draw>) {
        use crate::studio::{apply_stage, ApplyStage, Screen};
        use crate::studio_view::{tray, TRAY_TOP};
        let Some(studio) = &self.studio else {
            return;
        };
        let t = tray(self.canvas().w, &studio.shaped());
        let now = self.now() as f64;
        let picked = match studio.screen {
            Screen::Sheet { at } => studio.sheet.get(at).copied(),
            _ => None,
        };
        let used = self.studio_scene.as_ref().map(|scene| scene.chosen);
        let held = |s: &crate::studio::Slip| {
            Some(s.kind) == picked && !s.moving(now) && self.studio_scene.is_none()
        };
        let slips = || self.studio_slips.iter().filter(|s| Some(s.kind) != used);
        let piled = t.bottom < t.slip_h;
        let since = self.studio_picked.map_or(now, |(_, at)| at);
        let elapsed = now - since;
        let apart = self.studio_apart();
        let dim = self.studio_scene.is_some() || slips().any(held);
        let rest = |out: &mut Vec<Draw>| {
            for slip in slips().filter(|s| !held(s)) {
                let y = TRAY_TOP + slip.y(now);
                self.draw_slip(Some(slip.kind), y, apart, 1.0, out);
                if dim && !slip.moving(now) {
                    out.push(Draw::Rect {
                        x: t.x + apart,
                        y,
                        w: t.slip_w,
                        h: t.slip_h,
                        colour: [0.0, 0.0, 0.0, 0.5],
                    });
                }
            }
        };
        let swapped = !piled || now - self.studio_shuffled >= crate::studio::SLIP_SHUFFLE_MS / 2.0;
        if swapped {
            rest(out);
        }
        for slip in slips().filter(|s| held(s)) {
            let zoom = if piled {
                1.0
            } else {
                crate::studio::slip_zoom(elapsed)
            };
            let (w, h) = (t.slip_w * zoom, t.slip_h * zoom);
            let x = t.x - apart - (w - t.slip_w) / 2.0;
            let y = TRAY_TOP + slip.y(now) - (h - t.slip_h) / 2.0;
            for (grow, colour) in [(6.0, [0.0, 0.0, 0.0, 0.85]), (4.0, [1.0, 1.0, 1.0, 1.0])] {
                out.push(Draw::Rect {
                    x: x - grow,
                    y: y - grow,
                    w: w + 2.0 * grow,
                    h: h + 2.0 * grow,
                    colour,
                });
            }
            self.draw_slip(Some(slip.kind), TRAY_TOP + slip.y(now), -apart, zoom, out);
        }
        if !swapped {
            rest(out);
        }
        if let Some(scene) = &self.studio_scene {
            let (stage, p) = apply_stage(now - scene.started);
            let lifted = !matches!(stage, ApplyStage::Peel | ApplyStage::Toss);
            let kind = (!lifted).then_some(scene.chosen);
            let shift = match stage {
                ApplyStage::Roll => crate::studio::backing_shift(p, self.canvas().w - t.x),
                _ => 0.0,
            };
            self.draw_slip(kind, TRAY_TOP + scene.used_y, shift, 1.0, out);
        }
        let printing = self.studio_slips.iter().find(|s| s.printing(now));
        let travel =
            self.studio_prints as f32 * t.slip_h + printing.map_or(0.0, |s| s.y(now) - s.y1);
        if let Some(liner) = self.studio_liner {
            let tile = 60.0 / 121.0;
            out.push(Draw::Part {
                x: t.x,
                y: 0.0,
                w: t.slip_w,
                h: 24.0,
                tex: liner,
                alpha: 1.0,
                uv: [
                    0.0,
                    1.0 - tile - (travel.rem_euclid(60.0) / 121.0),
                    1.0,
                    24.0 / 121.0,
                ],
            });
        }
        let (px, pw) = (t.printer_x, t.printer_w);
        out.push(Draw::Rect {
            x: px,
            y: 20.0,
            w: pw,
            h: 34.0,
            colour: [0.0, 0.0, 0.0, 0.45],
        });
        if let Some(body) = self.studio_printer {
            out.push(Draw::Part {
                x: px,
                y: 16.0,
                w: pw,
                h: 32.0,
                tex: body,
                alpha: 1.0,
                uv: [0.1, 0.1, pw / 720.0, 32.0 / 58.0],
            });
        }
        let waiting = !studio.art_ready() && !studio.art_failed;
        let lit = self.studio_slips.iter().any(|s| s.lit(now));
        let colour = match crate::studio::printer_light(lit, waiting, now) {
            crate::studio::Light::Printing => [0.37, 0.88, 0.48, 1.0],
            crate::studio::Light::Waiting => [0.25, 0.55, 1.0, 1.0],
            crate::studio::Light::Off => [0.25, 0.25, 0.25, 1.0],
        };
        out.push(Draw::Rect {
            x: px + pw - 18.0,
            y: 28.0,
            w: 7.0,
            h: 7.0,
            colour,
        });
        // The marker lies by the footer: it keeps to the band wherever the printer hangs.
        // It is drawn where it goes on the canvas (it writes on the cart, which is), so only
        // the sheet's own shift is taken back off. Moved down by the band as well it lay a
        // band too low on the GKD, its lower half under the footer (the user, 2026-12-19).
        let start = out.len();
        self.draw_marker(out);
        shift_down(&mut out[start..], -self.sheet_shift());
    }

    fn set_cart_label(&mut self, platform: Platform, stem: &str, label: Option<PathBuf>) {
        for (_, shelf) in self.shelves.iter_mut() {
            for i in 0..shelf.carts.len() {
                let cart = &mut shelf.carts[i];
                if cart.platform != platform || cart.stem != stem {
                    continue;
                }
                cart.label = label.clone();
                self.orphaned.extend(shelf.take_face(i));
            }
        }
        self.core_stale = true;
    }

    fn studio_apply(&mut self, kind: crate::studio::LabelKind) -> bool {
        use crate::studio::LabelKind;
        self.finish_studio_write(true);
        let (Some(root), Some(studio)) = (self.root.clone(), self.studio.as_mut()) else {
            return false;
        };
        let cart = studio.cart.clone();
        let art = self.studio_art.as_ref();
        let src = match kind {
            LabelKind::Real => art.and_then(|a| a.real.clone()),
            LabelKind::Logo => art.and_then(|a| a.logo.clone()),
            LabelKind::Existing => match crate::art::make::kept_label(&root, &cart) {
                Ok(kept) => kept,
                Err(_) => return false,
            },
            LabelKind::Hand => None,
        };
        if matches!(kind, LabelKind::Real | LabelKind::Logo) && src.is_none() {
            return false;
        }
        let undo = studio.clone();
        studio.applied(kind);
        self.studio_applied = true;
        let write = std::thread::spawn(move || {
            (cart.label.is_none() || crate::art::make::keep_existing(&root, &cart).is_ok())
                && crate::art::make::apply_label(&root, &cart, src.as_deref()).is_ok()
        });
        self.studio_write = Some((write, Box::new(undo)));
        true
    }

    fn finish_studio_write(&mut self, wait: bool) {
        if !wait
            && self
                .studio_write
                .as_ref()
                .is_some_and(|w| !w.0.is_finished())
        {
            return;
        }
        let Some((write, undo)) = self.studio_write.take() else {
            return;
        };
        if !write.join().unwrap_or(false) {
            self.studio = Some(*undo);
            self.studio_scene = None;
        }
    }

    pub fn close_studio(&mut self) {
        self.finish_studio_write(true);
        let Some(studio) = self.studio.take() else {
            return;
        };
        self.studio_closing = None;
        if self.studio_fetched && self.studio_art.is_none() {
            self.studio_stale += 1;
        }
        let (platform, stem) = (studio.cart.platform, studio.cart.stem.clone());
        if let Some(root) = self.root.clone() {
            if studio.shell != studio.cart.shell {
                let _ = slot_store::cart_shell::write_choice(&root, &stem, studio.shell.as_ref());
            }
            if self.studio_applied {
                let path = crate::art::make::label_path(&root, &studio.cart);
                self.set_cart_label(platform, &stem, path.is_file().then_some(path));
            }
            if studio.recolored() && studio.wearing_text() {
                let mut edited = studio.cart.clone();
                edited.shell = studio.shell;
                let png = studio
                    .ground
                    .map(|c| crate::art::make::text_label(&edited, c));
                let path = crate::art::make::label_path(&root, &studio.cart);
                let _ = match &png {
                    Some(png) => crate::art::make::relabel(&root, &studio.cart, png),
                    None => crate::art::make::apply_label(&root, &studio.cart, None),
                };
                self.set_cart_label(platform, &stem, path.is_file().then_some(path));
                let _ = std::fs::remove_dir_all(root.join(crate::art::make::STUDIO_CACHE));
            } else if studio.recolored() {
                self.art_pending += 1;
                self.studio_saving = Some(stem.clone());
                self.art_jobs.ask(ArtJob::StudioClose {
                    cart: studio.cart.clone(),
                    ground: studio.ground,
                    look: self.studio_art.as_ref().and_then(|a| a.look.clone()),
                });
            } else {
                let _ = std::fs::remove_dir_all(root.join(crate::art::make::STUDIO_CACHE));
            }
        }
        if studio.shell != studio.cart.shell {
            self.set_cart_shell(platform, &stem, studio.shell);
        }
    }

    fn studio_input(&mut self, action: Action) {
        let Action::GbaDown(btn) = action else {
            return;
        };
        if self.studio_scene.is_some() || self.studio_closing.is_some() {
            return;
        }
        let now = self.now();
        let (last, at, run) = self.studio_repeat;
        let run = if last == Some(btn) && now.saturating_sub(at) < 300 {
            run + 1
        } else {
            0
        };
        self.studio_repeat = (Some(btn), now, run);
        let Some(studio) = &mut self.studio else {
            return;
        };
        if matches!(studio.screen, crate::studio::Screen::Custom { .. })
            && matches!(btn, Btn::Left | Btn::Right)
        {
            let step = if run > 8 { 5 } else { 1 };
            return studio.nudge(if btn == Btn::Left { -step } else { step });
        }
        let was = studio.wearing;
        let used_y = match studio.screen {
            crate::studio::Screen::Sheet { at } => {
                let picked = studio.sheet.get(at).copied();
                let slip = self.studio_slips.iter().find(|s| Some(s.kind) == picked);
                let resting = slip.filter(|s| !s.moving(now as f64));
                let marker = picked == Some(crate::studio::LabelKind::Hand);
                if btn == Btn::A && resting.is_none() && !marker {
                    return;
                }
                resting.map_or(0.0, |s| s.y1)
            }
            _ => 0.0,
        };
        let from = studio.screen;
        let outline = studio.current_shell().outline;
        let effect = studio.press(btn);
        // slotPlus (GKD): a new NES or SNES cart shape wants labels made for it: fetch them
        // again when the printer next opens.
        let reshaped = studio.current_shell().outline != outline
            && slot_ui::shape_choices(&studio.cart).is_some();
        if reshaped {
            studio.reshaped();
            if self.studio_fetched {
                if self.studio_art.is_none() {
                    self.studio_stale += 1;
                }
                self.studio_fetched = false;
                self.studio_art = None;
            }
        }
        if let (crate::studio::Screen::Sheet { at: a }, crate::studio::Screen::Sheet { at: b }) =
            (from, studio.screen)
        {
            if a != b && effect.is_none() {
                self.studio_shuffled = now as f64;
            }
        }
        match effect {
            Some(crate::studio::Effect::Close) => self.studio_closing = Some(now),
            Some(crate::studio::Effect::Fetch) if !self.studio_fetched => self.fetch_studio_art(),
            Some(crate::studio::Effect::Write) => self.studio_writing = Some(now as f64),
            Some(crate::studio::Effect::Apply(kind)) if self.studio_apply(kind) => {
                self.studio_scene = Some(crate::studio::ApplyScene {
                    chosen: kind,
                    was,
                    used_y,
                    started: now as f64,
                });
            }
            _ => {}
        }
    }

    pub fn set_art_jobs(&mut self, jobs: Box<dyn ArtJobs>) {
        self.art_jobs = jobs;
    }

    pub fn set_romm_jobs(&mut self, jobs: Box<dyn RommJobs>) {
        self.romm_jobs = jobs;
        if self.romm.paired() {
            self.romm_jobs.ask(RommJob::Start(self.romm.clone()));
        }
    }

    pub fn fetch_art(&self) -> Option<&FetchArt> {
        self.fetch_art.as_ref()
    }

    pub fn fetch_landed(&self) -> &[ArtLanded] {
        &self.fetch_landed
    }

    pub fn open_fetch_art(&mut self) {
        let missing = self
            .root
            .as_deref()
            .map_or(0, |r| crate::art::rom::missing_art(r).len());
        self.fetch_art = Some(FetchArt::Choice {
            pick: ArtKind::Real,
            missing,
        });
    }

    #[cfg(feature = "nds")]
    fn open_fetch_box_art(&mut self) {
        if self.link_active() {
            return;
        }
        self.art_pending += 1;
        self.hold_wifi();
        self.art_jobs.ask(ArtJob::FetchBoxArt);
        self.fetch_art = Some(FetchArt::Running(ArtRun::boxes()));
    }

    fn cancel_fetch_art(&mut self) {
        if let Some(FetchArt::Running(run)) = &mut self.fetch_art {
            if !run.stopping {
                self.art_jobs.ask(ArtJob::Cancel);
                let rest = run.stop();
                self.fetch_landed.extend(rest);
            }
        }
    }

    fn fetch_art_input(&mut self, action: Action) {
        let Action::GbaDown(btn) = action else {
            return;
        };
        match (&mut self.fetch_art, btn) {
            (Some(FetchArt::Choice { pick, .. }), Btn::Left | Btn::Right) => {
                *pick = match pick {
                    ArtKind::Real => ArtKind::Logo,
                    ArtKind::Logo => ArtKind::Real,
                };
            }
            (Some(FetchArt::Choice { pick, .. }), Btn::A) => {
                let kind = *pick;
                self.art_pending += 1;
                self.hold_wifi();
                self.art_jobs.ask(ArtJob::FetchMissing(kind));
                self.fetch_art = Some(FetchArt::Running(ArtRun::new(kind)));
            }
            (Some(FetchArt::Choice { .. }), Btn::B) => self.fetch_art = None,
            (Some(FetchArt::Running(_)), Btn::B) => self.cancel_fetch_art(),
            (Some(FetchArt::Running(run)), Btn::X)
                if run.scene.is_some() && !run.stopping && !run.skipping =>
            {
                let rest = run.skip();
                self.fetch_landed.extend(rest);
            }
            (Some(FetchArt::Summary { .. }), Btn::A | Btn::B) => self.fetch_art = None,
            _ => {}
        }
    }

    pub fn art_busy(&self) -> bool {
        self.art_pending > 0
    }

    pub fn require_fetch_faces(&mut self) {
        self.fetch_faces_required = true;
    }

    pub fn fetch_wanted(&self) -> Vec<ArtLanded> {
        if let Some(FetchArt::Summary { featured, .. }) = &self.fetch_art {
            return featured.iter().cloned().collect();
        }
        let Some(FetchArt::Running(run)) = &self.fetch_art else {
            return Vec::new();
        };
        if let Some((cart, _)) = &run.closing {
            return vec![cart.clone()];
        }
        if run.skipping {
            return Vec::new();
        }
        run.scene
            .iter()
            .map(|s| s.cart.clone())
            .chain(run.queue.iter().cloned())
            .take(2)
            .collect()
    }

    pub fn fetch_cart(&self, platform: Platform, stem: &str) -> Option<Cart> {
        self.carts()
            .find(|c| c.platform == platform && c.stem == stem)
            .cloned()
    }

    pub fn set_fetch_tex(&mut self, platform: Platform, stem: &str, tex: FetchTex) {
        let wanted = self.fetch_wanted();
        self.fetch_tex
            .retain(|(p, s, _)| wanted.iter().any(|l| l.platform == *p && l.stem == *s));
        self.fetch_tex
            .retain(|(p, s, _)| !(*p == platform && s == stem));
        self.fetch_tex.push((platform, stem.to_string(), tex));
    }

    pub fn set_fetch_example_tex(&mut self, tex: [(TexId, u32, u32); 2]) {
        self.fetch_example_tex = Some(tex);
    }

    pub fn fetch_can_skip(&self) -> bool {
        matches!(
            &self.fetch_art,
            Some(FetchArt::Running(r)) if r.scene.is_some() && !r.skipping && !r.stopping
        )
    }

    pub fn fetch_featured_ready(&self) -> bool {
        match &self.fetch_art {
            Some(FetchArt::Summary {
                featured: Some(cart),
                ..
            }) => self
                .fetch_tex
                .iter()
                .any(|(p, s, _)| *p == cart.platform && *s == cart.stem),
            _ => false,
        }
    }

    pub fn fetch_examples_ready(&self) -> bool {
        self.fetch_example_tex.is_some()
    }

    pub fn set_fetch_legends(&mut self, legends: [[(TexId, u32); 5]; 2]) {
        self.fetch_legends = Some(legends);
    }

    pub fn set_fetch_text(&mut self, text: Vec<(TexId, u32, u32)>) {
        self.fetch_text = text;
    }

    pub fn set_fetch_paper(&mut self, tex: TexId) {
        self.fetch_paper = Some(tex);
    }

    pub fn fetch_art_lines(&self) -> Vec<String> {
        let missing_art = |n: usize| match n {
            1 => t("1 cart has no art").to_string(),
            n => tf("{n} carts have no art", &[("n", &n.to_string())]),
        };
        let of = |n: usize, all: usize| {
            tf("{n} of {all}", &[("n", &n.to_string()), ("all", &all.to_string())])
        };
        match &self.fetch_art {
            None => Vec::new(),
            Some(FetchArt::Choice { missing, .. }) => vec![
                t("Fetch Missing Art").into(),
                missing_art(*missing),
                t("Real Label").into(),
                t("Logo Only").into(),
            ],
            Some(FetchArt::Running(run)) if run.boxes => match (run.stopping, run.counted) {
                (true, _) => vec![t("Stopping").into()],
                (false, true) => vec![
                    t("Fetching Box Art").into(),
                    of(run.landed + run.missed.len(), run.total),
                ],
                (false, false) if !self.wifi_up() => vec![t("Connecting to Wi-Fi").into()],
                (false, false) => vec![t("Fetching Box Art").into()],
            },
            Some(FetchArt::Running(run)) => match &run.scene {
                None if (run.skipping || run.closing.is_some()) && !run.stopping => vec![
                    t("Applying Labels").into(),
                    of(run.landed + run.missed.len(), run.total),
                ],
                Some(scene) => vec![
                    t("Applying Labels").into(),
                    slot_ui::clean_label(&scene.cart.stem),
                    of(scene.number, run.total.max(scene.number)),
                ],
                None if run.stopping => vec![t("Stopping").into()],
                None if !run.counted && !self.wifi_up() => vec![t("Connecting to Wi-Fi").into()],
                None => vec![t("Fetching Art").into()],
            },
            Some(FetchArt::Summary {
                stopped,
                landed,
                missed,
                failed,
                ..
            }) => {
                let heading = match failed {
                    Some(UpdateFail::Offline | UpdateFail::NoWifi) => t("Wi-Fi Lost"),
                    Some(UpdateFail::Clock) => t("Clock Not Set"),
                    Some(_) => t("Stopped"),
                    None if *stopped => t("Stopped"),
                    None => t("All Done"),
                };
                let mut lines = vec![heading.into(), t("Added").into(), landed.to_string()];
                if !missed.is_empty() {
                    lines.push(t("No Art Found").into());
                    lines.push(missed.len().to_string());
                }
                lines
            }
        }
    }

    fn draw_fetch_text(&self, line: usize, cx: f32, y: f32, out: &mut Vec<Draw>) {
        let Some(&(tex, w, h)) = self.fetch_text.get(line) else {
            return;
        };
        out.push(Draw::Tex {
            x: (cx - w as f32 / 2.0).floor(),
            y,
            w: w as f32,
            h: h as f32,
            tex,
            alpha: 1.0,
        });
    }

    fn draw_fetch_progress(&self, done: usize, total: usize, out: &mut Vec<Draw>) {
        const BAR_W: f32 = 420.0;
        const BAR_H: f32 = 14.0;
        const LINE_H: f32 = 40.0;
        const GAP: f32 = 18.0;
        let mid = self.canvas().w / 2.0;
        let room = self.canvas().h - MOUTH_H;
        let top = ((room - (2.0 * LINE_H + BAR_H + 2.0 * GAP)) / 2.0).floor();
        let (x, y) = ((mid - BAR_W / 2.0).floor(), top + LINE_H + GAP);
        self.draw_fetch_text(0, mid, top, out);
        out.push(Draw::Rect {
            x,
            y,
            w: BAR_W,
            h: BAR_H,
            colour: [1.0, 1.0, 1.0, 0.2],
        });
        let filled = done.min(total) as f32 / total.max(1) as f32;
        if filled > 0.0 {
            out.push(Draw::Rect {
                x,
                y,
                w: BAR_W * filled,
                h: BAR_H,
                colour: [1.0, 1.0, 1.0, 1.0],
            });
        }
        self.draw_fetch_text(1, mid, y + BAR_H + GAP, out);
    }

    fn draw_fetch_art(&self, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        slot_ui::draw_menu_ground(canvas, self.menu_ground(), out);
        let mid = canvas.w / 2.0;
        let legend = match &self.fetch_art {
            Some(FetchArt::Choice { pick, .. }) => {
                self.draw_fetch_text(0, mid, 26.0, out);
                self.draw_fetch_choice(*pick, out);
                0
            }
            Some(FetchArt::Running(run)) => {
                match run.scene.as_ref() {
                    None if run.boxes && run.counted && !run.stopping => {
                        let done = run.landed + run.missed.len();
                        self.draw_fetch_progress(done, run.total, out);
                    }
                    None if (run.skipping || run.closing.is_some()) && !run.stopping => {
                        let done = run.landed + run.missed.len();
                        self.draw_fetch_progress(done, run.total, out);
                    }
                    Some(scene) => {
                        self.draw_fetch_scene(scene, out);
                        self.draw_fetch_text(0, mid, 26.0, out);
                        self.draw_fetch_text(
                            1,
                            mid,
                            slot_ui::slot_name_y(self.canvas()) - 30.0,
                            out,
                        );
                        self.draw_fetch_text(2, mid, slot_ui::slot_name_y(self.canvas()), out);
                    }
                    None => {
                        let lines = self.fetch_text.len().min(2) as f32;
                        let top = ((self.canvas().h - MOUTH_H - 40.0 * lines) / 2.0).floor();
                        self.draw_fetch_text(0, mid, top, out);
                        self.draw_fetch_text(1, mid, top + 40.0, out);
                    }
                }
                2
            }
            Some(FetchArt::Summary { featured, .. }) => {
                self.draw_fetch_summary(featured.as_ref(), out);
                3
            }
            None => return,
        };
        draw_empty_slot(canvas, self.slot_faces, out);
        if let Some(legends) = self.fetch_legends {
            let legends = legends[usize::from(self.light())];
            self.draw_side_legend(legends[legend], false, self.legend_y(), out);
            if legend == 0 {
                self.draw_side_legend(legends[1], true, self.legend_y(), out);
            }
            if self.fetch_can_skip() {
                self.draw_side_legend(legends[4], true, self.legend_y(), out);
            }
        }
    }

    fn draw_fetch_summary(&self, featured: Option<&ArtLanded>, out: &mut Vec<Draw>) {
        const MARGIN: f32 = 44.0;
        const COLUMN: f32 = 288.0;
        const ROW: f32 = 40.0;
        let ground = self.canvas().h - MOUTH_H;
        let canvas_w = self.canvas().w;
        let (left, right) = match featured {
            Some(_) => (MARGIN + COLUMN + 40.0, canvas_w - MARGIN),
            None => (canvas_w / 2.0 - 152.0, canvas_w / 2.0 + 152.0),
        };
        let tex = featured.and_then(|cart| {
            self.fetch_tex
                .iter()
                .find(|(p, s, _)| *p == cart.platform && *s == cart.stem)
        });
        if let Some((_, _, tex)) = tex {
            let scale = (COLUMN / tex.w as f32).min(300.0 / tex.h as f32);
            let (w, h) = (tex.w as f32 * scale, tex.h as f32 * scale);
            let (x, y) = (MARGIN + (COLUMN - w) / 2.0, ((ground - h) / 2.0).floor());
            for under in tex.under.into_iter().flatten() {
                out.push(Draw::Tex {
                    x,
                    y,
                    w,
                    h,
                    tex: under,
                    alpha: 1.0,
                });
            }
            out.push(Draw::Tex {
                x,
                y,
                w,
                h,
                tex: tex.done,
                alpha: 1.0,
            });
        }
        let rows = (self.fetch_text.len().saturating_sub(1) / 2) as f32;
        let block = 64.0 + rows * ROW;
        let top = ((ground - block) / 2.0).floor();
        self.draw_fetch_text(0, (left + right) / 2.0, top, out);
        for row in 0..rows as usize {
            let y = top + 64.0 + row as f32 * ROW;
            if let Some(&(tex, w, h)) = self.fetch_text.get(1 + row * 2) {
                out.push(Draw::Tex {
                    x: left,
                    y,
                    w: w as f32,
                    h: h as f32,
                    tex,
                    alpha: 1.0,
                });
            }
            if let Some(&(tex, w, h)) = self.fetch_text.get(2 + row * 2) {
                out.push(Draw::Tex {
                    x: right - w as f32,
                    y,
                    w: w as f32,
                    h: h as f32,
                    tex,
                    alpha: 1.0,
                });
            }
        }
    }

    fn draw_fetch_choice(&self, pick: ArtKind, out: &mut Vec<Draw>) {
        const SCALE: f32 = 0.8;
        const TOP: f32 = 150.0;
        let Some(faces) = self.fetch_example_tex else {
            return;
        };
        self.draw_fetch_text(1, self.canvas().w / 2.0, 72.0, out);
        let [left, right] = crate::fetch_art::choice_xs(self.canvas().w);
        for (i, (x, kind)) in [(left, ArtKind::Real), (right, ArtKind::Logo)]
            .into_iter()
            .enumerate()
        {
            let (tex, w, h) = faces[i];
            let (w, h) = (w as f32 * SCALE, h as f32 * SCALE);
            let on = kind == pick;
            let y = if on { TOP - 10.0 } else { TOP };
            out.push(Draw::Tex {
                x,
                y,
                w,
                h,
                tex,
                alpha: if on { 1.0 } else { 0.6 },
            });
            self.draw_fetch_text(2 + i, x + w / 2.0, TOP + h + 16.0, out);
        }
    }

    fn draw_fetch_scene(&self, scene: &ArtScene, out: &mut Vec<Draw>) {
        let Some((_, _, tex)) = self
            .fetch_tex
            .iter()
            .find(|(p, s, _)| *p == scene.cart.platform && *s == scene.cart.stem)
        else {
            return;
        };
        // slotPlus 3.4.2: the well of the shell the cart really wears.
        let Some(cart) = self
            .carts()
            .find(|c| c.platform == scene.cart.platform && c.stem == scene.cart.stem)
        else {
            return;
        };
        let (scale, well) = crate::studio_view::peel_well(cart);
        // slotPlus (GKD): the cart's own size, whatever the picture's (three times it on the
        // GKD, where the carts overlapped and ran off the screen; the user, 2026-12-19).
        let k = slot_ui::face_scale() as f32;
        let (fw, fh) = (tex.w as f32 / k, tex.h as f32 / k);
        let (w, h) = (fw * scale, fh * scale);
        let x = ((self.canvas().w - w) / 2.0).floor();
        let y = ((self.canvas().h - MOUTH_H - h) / 2.0).floor();
        let rect = [
            x + well[0] as f32 * scale,
            y + well[1] as f32 * scale,
            well[2] as f32 * scale,
            well[3] as f32 * scale,
        ];
        let under = tex.under;
        let face = |t: TexId, dx: f32, alpha: f32, out: &mut Vec<Draw>| {
            for u in under.into_iter().flatten() {
                out.push(Draw::Tex {
                    x: x + dx,
                    y,
                    w,
                    h,
                    tex: u,
                    alpha,
                });
            }
            out.push(Draw::Tex {
                x: x + dx,
                y,
                w,
                h,
                tex: t,
                alpha,
            })
        };
        let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let (stage, p) = stage_at(self.now() as f64 - scene.started_ms);
        let sticker = |t: TexId,
                       flat: f32,
                       curl: f32,
                       pose: slot_ui::sticker_curl::Pose,
                       out: &mut Vec<Draw>| {
            let focus = [self.canvas().w / 2.0, 240.0];
            for strip in slot_ui::sticker_curl::strips(rect, flat, curl, &pose, focus) {
                let (tex, uv) = match (strip.back, self.fetch_paper) {
                    (true, Some(paper)) => (paper, [0.0, 0.0, 1.0, 1.0]),
                    _ => (
                        t,
                        [
                            (well[0] as f32 + strip.uv[0] * well[2] as f32) / fw,
                            well[1] as f32 / fh,
                            strip.uv[2] * well[2] as f32 / fw,
                            well[3] as f32 / fh,
                        ],
                    ),
                };
                out.push(Draw::Quad {
                    corners: strip.corners,
                    tex,
                    uv,
                    alpha: 1.0,
                });
            }
        };
        let rest = slot_ui::sticker_curl::Pose::REST;
        let base = if tex.inked { tex.title } else { tex.bare };
        match stage {
            Stage::Arrive => face(tex.title, -40.0 * (1.0 - p), p, out),
            Stage::Hold => face(tex.title, 0.0, 1.0, out),
            Stage::Peel | Stage::Toss if tex.inked => face(tex.title, 0.0, 1.0, out),
            Stage::Peel => {
                face(tex.bare, 0.0, 1.0, out);
                let q = p * p;
                sticker(tex.title, 1.0 - q, lerp(150.0, 420.0, q), rest, out);
            }
            Stage::Toss => {
                face(tex.bare, 0.0, 1.0, out);
                let (q, arc) = (p * p, (p * std::f32::consts::PI).sin());
                let pose = slot_ui::sticker_curl::Pose {
                    x: -600.0 * q,
                    y: -70.0 * q - 60.0 * arc,
                    z: 140.0 * arc,
                    turn_deg: -28.0 * q,
                    scale: 1.0,
                };
                sticker(tex.title, 0.0, 420.0, pose, out);
            }
            Stage::Fly => {
                face(base, 0.0, 1.0, out);
                let e = 1.0 - (1.0 - p).powi(3);
                let pose = slot_ui::sticker_curl::Pose {
                    x: lerp(680.0, 0.0, e),
                    y: lerp(-120.0, 0.0, e),
                    z: lerp(160.0, 0.0, e),
                    turn_deg: lerp(12.0, 0.0, e),
                    scale: 1.0,
                };
                sticker(tex.done, 0.0, 150.0, pose, out);
            }
            Stage::Roll => {
                face(base, 0.0, 1.0, out);
                sticker(tex.done, p, 150.0, rest, out);
            }
            Stage::Rest => face(tex.done, 0.0, 1.0, out),
            Stage::Leave => face(tex.done, 0.0, 1.0 - p, out),
        }
    }

    pub fn cart_shells(
        &self,
        platform: Platform,
        stem: &str,
    ) -> Vec<Option<slot_store::ShellChoice>> {
        self.shelves
            .iter()
            .flat_map(|(_, shelf)| shelf.carts.iter())
            .filter(|c| c.platform == platform && c.stem == stem)
            .map(|c| c.shell)
            .collect()
    }

    pub fn set_cart_shell(
        &mut self,
        platform: Platform,
        stem: &str,
        shell: Option<slot_store::ShellChoice>,
    ) {
        for (_, shelf) in self.shelves.iter_mut() {
            for i in 0..shelf.carts.len() {
                let cart = &mut shelf.carts[i];
                if cart.platform != platform || cart.stem != stem {
                    continue;
                }
                cart.shell = shell;
                self.orphaned.extend(shelf.take_face(i));
                self.orphaned.extend(shelf.take_interior(i));
            }
        }
        self.core_stale = true;
    }

    pub fn cart_labels(&self, platform: Platform, stem: &str) -> Vec<Option<PathBuf>> {
        self.shelves
            .iter()
            .flat_map(|(_, shelf)| shelf.carts.iter())
            .filter(|c| c.platform == platform && c.stem == stem)
            .map(|c| c.label.clone())
            .collect()
    }

    fn relabel_landed(&mut self) {
        while self.fetch_relabeled < self.fetch_landed.len() {
            let landed = self.fetch_landed[self.fetch_relabeled].clone();
            self.fetch_relabeled += 1;
            for (_, shelf) in self.shelves.iter_mut() {
                for i in 0..shelf.carts.len() {
                    let cart = &mut shelf.carts[i];
                    if cart.platform != landed.platform || cart.stem != landed.stem {
                        continue;
                    }
                    cart.label = Some(landed.path.clone());
                    self.orphaned.extend(shelf.take_face(i));
                }
            }
            self.core_stale = true;
        }
    }

    fn take_art_events(&mut self) {
        self.steer_wifi();
        let now = self.now() as f64;
        if self
            .studio_scene
            .as_ref()
            .is_some_and(|s| now - s.started >= crate::studio::APPLY_MS)
        {
            self.studio_scene = None;
        }
        if self
            .studio_closing
            .is_some_and(|at| now - at as f64 >= STUDIO_SLIDE_MS as f64)
        {
            self.close_studio();
        }
        self.finish_studio_write(false);
        self.tick_tray(now);
        if self.fetch_art.is_none() {
            self.relabel_landed();
        }
        while let Some(event) = self.art_jobs.take() {
            if matches!(
                event,
                ArtEvent::Done { .. }
                    | ArtEvent::Failed(_)
                    | ArtEvent::StudioArt(_)
                    | ArtEvent::StudioSaved(_)
            ) {
                self.art_pending = self.art_pending.saturating_sub(1);
            }
            match (&mut self.fetch_art, event) {
                (_, ArtEvent::StudioSaved(stem)) => {
                    self.studio_saving = None;
                    self.reface(&stem);
                }
                (_, ArtEvent::StudioArt(_)) if self.studio_stale > 0 => self.studio_stale -= 1,
                (_, ArtEvent::StudioArt(art)) => {
                    if let Some(studio) = &mut self.studio {
                        if studio.cart.stem == art.stem {
                            // slotPlus (GKD): a real label made for the other cart shape
                            // is not offered for the one chosen.
                            let shaped = studio.shaped();
                            let real = art.real.as_deref().is_some_and(|p| {
                                slot_ui::png_size(p)
                                    .is_none_or(|(w, h)| slot_ui::label_fits(&shaped, w, h))
                            });
                            studio.art_arrived(real, art.logo.is_some());
                            studio.art_failed = art.failed.is_some();
                            studio.duplicates = art.duplicates;
                            if let Some(ground) = art.logo_worn {
                                studio.adopt_logo(ground);
                            }
                            if art.wheel.is_some() {
                                studio.wheel_arrived();
                            }
                            self.studio_art = Some(art);
                        }
                    }
                }
                (Some(FetchArt::Running(run)), event) => run.event(event),
                _ => {}
            }
        }
        let now = self.now() as f64;
        let playable: Vec<(Platform, String)> = match &self.fetch_art {
            Some(FetchArt::Running(run)) if !run.queue.is_empty() => {
                self.carts().map(|c| (c.platform, c.stem.clone())).collect()
            }
            _ => Vec::new(),
        };
        let Some(FetchArt::Running(run)) = &mut self.fetch_art else {
            return;
        };
        let unplayable = run.drop_unplayable(&|l: &ArtLanded| {
            playable
                .iter()
                .any(|(p, s)| *p == l.platform && *s == l.stem)
        });
        self.fetch_landed.extend(unplayable);
        let Some(FetchArt::Running(run)) = &mut self.fetch_art else {
            return;
        };
        let required = self.fetch_faces_required;
        let ready: Vec<(Platform, String)> = self
            .fetch_tex
            .iter()
            .map(|(p, s, _)| (*p, s.clone()))
            .collect();
        let done = run.tick(now, &|l: &ArtLanded| {
            !required || ready.iter().any(|(p, s)| *p == l.platform && *s == l.stem)
        });
        let built = |l: &ArtLanded| ready.iter().any(|(p, s)| *p == l.platform && *s == l.stem);
        if run.over() && run.closing.is_none() {
            let shown: Vec<&ArtLanded> = run.carts.iter().filter(|l| built(l)).collect();
            let picked = match shown.is_empty() {
                true => run.carts.get(now as usize % run.carts.len().max(1)),
                false => shown.get(now as usize % shown.len()).copied(),
            };
            run.closing = picked.cloned().map(|cart| (cart, now));
        }
        let waiting = run
            .closing
            .as_ref()
            .is_some_and(|(cart, since)| required && !built(cart) && now - since < SUMMARY_WAIT_MS);
        let over = (run.over() && !waiting).then(|| FetchArt::Summary {
            featured: run.closing.as_ref().map(|(cart, _)| cart.clone()),
            stopped: run.stopping,
            landed: run.landed,
            missed: run.missed.clone(),
            failed: run.failed.clone(),
        });
        self.fetch_landed.extend(done);
        if let Some(summary) = over {
            self.fetch_art = Some(summary);
        }
    }

    pub fn restart_chord(&self) -> bool {
        matches!(self.phase, Phase::About) && self.update.is_none()
    }

    pub fn update_offered(&self) -> bool {
        !self.update_busy && !self.art_busy() && !self.link_active()
    }

    fn has_saved(&self) -> bool {
        match &self.wifi {
            Some((w, _, _)) => !w.snapshot().saved.is_empty(),
            None => self.wifi_configured(),
        }
    }

    fn server_allowed(&self) -> bool {
        !crate::edition::is_core()
            && self.root.is_some()
            && self.seated_cart().is_none()
            && !self.link_active()
    }

    fn open_server(&mut self) {
        let Some(root) = self.root.clone().filter(|_| self.server_allowed()) else {
            return;
        };
        self.persist();
        self.server = Some(ServerSession::open(root, self.server_net.clone()));
    }

    fn server_input(&mut self, action: Action) {
        let now = self.now();
        match (action, &mut self.server) {
            (Action::GbaDown(Btn::B), Some(server)) => server.stop(now),
            (Action::GbaDown(Btn::A), Some(server)) => server.skip(now),
            _ => {}
        }
    }

    fn step_server(&mut self) {
        let now = self.now();
        let Some(server) = &mut self.server else {
            return;
        };
        server.poll(now);
        self.print_cues.extend(server.cues(now));
        if !server.finished(now) {
            return;
        }
        let failed = server.failed();
        let hurried = server.hurried();
        let rescan = server.take_rescan();
        self.server = None;
        self.reload_server_edits();
        if let Some(root) = &self.root {
            self.gifts = crate::romm::Gifts::load(root);
        }
        match rescan {
            Some(rescan) => {
                self.adopt_rescan(rescan.carts);
                if !hurried {
                    self.stale_labels = rescan.stale;
                }
            }
            None => {
                self.restock_recents();
                self.restock_favorites();
                self.restock_all_games();
            }
        }
        if self.powering_off {
            self.remember_shelf();
        }
        self.persist();
        if failed {
            self.set_update(Some(UpdateState::Notice(NetNotice::ServerFailed)));
        }
    }

    fn abandon_server(&mut self) {
        let now = self.now();
        if let Some(server) = &mut self.server {
            server.abandon(now);
        }
    }

    pub fn end_server(&mut self) {
        self.abandon_server();
        while self.server.is_some() {
            self.step_server();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    fn reload_server_edits(&mut self) {
        let Some(root) = &self.root else {
            return;
        };
        let disk = read_slot_state(root);
        self.state.recents = disk.recents;
        self.state.favorites = disk.favorites;
        self.state.cart = disk.cart;
        self.state.cart_platform = disk.cart_platform;
        self.state.shelf_cart = disk.shelf_cart;
        let collections = slot_store::read_collections(root);
        self.install_collections(collections);
        self.restock_collections();
    }

    fn adopt_rescan(&mut self, carts: Vec<Cart>) {
        retain_headers(&carts);
        if let Some(root) = self.root.clone() {
            self.gifts.retain_games(&root, &carts);
            self.collection_pngs = crate::wallpaper::collection_list(&root);
        }
        let seats: Vec<(usize, Option<(Platform, String)>)> = self
            .shelves
            .iter()
            .map(|(_, shelf)| {
                let cart = shelf.carts.get(shelf.index);
                (shelf.index, cart.map(|c| (c.platform, c.stem.clone())))
            })
            .collect();
        for (at, (_, fresh)) in shelves_of(carts, self.collections.len())
            .into_iter()
            .enumerate()
        {
            let old = self.shelves[at].1.restock(fresh.carts);
            self.orphaned.extend(old);
        }
        self.restock_recents();
        self.restock_favorites();
        self.restock_all_games();
        self.restock_collections();
        self.see_carts();
        for ((_, shelf), (index, seat)) in self.shelves.iter_mut().zip(seats) {
            let found = shelf.carts.iter().position(|c| {
                seat.as_ref()
                    .is_some_and(|(p, s)| c.platform == *p && c.stem == *s)
            });
            if !shelf.carts.is_empty() {
                shelf.select(found.unwrap_or(index.min(shelf.carts.len() - 1)));
            }
        }
        if self.shelf().carts.is_empty() {
            self.shelf_at = self.fallback_shelf();
        }
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
        self.core_stale = true;
        self.rescanned = true;
        // slotPlus 3.4: the games that can be added to PokeDaisy, looked for again.
        self.find_daisy_games();
    }

    fn server_frame(&self) -> Option<(PrintFrame, PrintTextures)> {
        if self.shutting_down() {
            return None;
        }
        match &self.server {
            Some(server) => server.frame(self.now()),
            // slotPlus: the achievement printout uses the same printer.
            None => self.set_print.as_ref()?.frame(self.now()),
        }
    }

    fn draw_server(&self, frame: &PrintFrame, tex: &PrintTextures, out: &mut Vec<Draw>) {
        if frame.slide > 0.0 {
            self.draw_app(self.menu_on_bottom(), out);
            return print_draws(frame, tex, self.canvas(), out);
        }
        print_draws(frame, tex, self.canvas(), out);
        // slotPlus 3.4: the readable achievement list, over the paper.
        if self.server.is_none() {
            let alpha = self
                .set_print
                .as_ref()
                .map_or(0.0, |p| p.easy_alpha(self.now()));
            if alpha > 0.0 {
                out.push(tex.easy_draw(self.canvas(), alpha));
            }
        }
        self.hud.draw(self.canvas(), self.now(), out);
    }

    pub fn server_open(&self) -> bool {
        self.server.is_some()
    }

    pub fn server_scene_running(&self) -> bool {
        self.server
            .as_ref()
            .is_some_and(ServerSession::scene_running)
    }

    pub fn server_paper(&self) -> Option<&ServerPaper> {
        self.server.as_ref()?.paper()
    }

    pub fn set_server_net(&mut self, net: ServerNet) {
        self.server_net = net;
    }

    pub fn take_server_art(&mut self) -> PrintArtState {
        match &mut self.server {
            Some(server) => server.take_art(),
            None => PrintArtState::Pending,
        }
    }

    pub fn set_server_tex(&mut self, tex: PrintTextures) {
        if let Some(server) = &mut self.server {
            server.set_tex(tex);
        }
    }

    pub fn server_paper_ready(&self) -> bool {
        self.server.as_ref().is_some_and(ServerSession::paper_up)
    }

    pub fn server_paper_up(&mut self) {
        if let Some(server) = &mut self.server {
            server.set_paper_up();
        }
    }

    pub fn server_art_failed(&mut self) {
        let now = self.now();
        if let Some(server) = &mut self.server {
            server.fail(now);
        }
    }

    pub fn take_print_cues(&mut self) -> Vec<Cue> {
        std::mem::take(&mut self.print_cues)
    }

    pub fn take_rescanned(&mut self) -> bool {
        std::mem::take(&mut self.rescanned)
    }

    pub fn take_stale_labels(&mut self) -> Vec<Cart> {
        std::mem::take(&mut self.stale_labels)
    }

    pub fn is_favorite(&self, platform: Platform, stem: &str) -> bool {
        self.state.is_favorite(platform, stem)
    }

    fn open_check_for_updates(&mut self) {
        // slotPlus 3.4: opened, the dot for a newer version goes.
        if self.update_notice.seen != self.update_notice.version {
            self.update_notice.seen = self.update_notice.version.clone();
            self.write_update_notice();
        }
        // slotPlus 3.4: the shelf's own look is under way: its answer comes here.
        if self.quiet_checking {
            self.quiet_checking = false;
            self.other_edition = None;
            self.hold_wifi();
            self.set_update(Some(UpdateState::Checking));
            return;
        }
        if self.update_offered() {
            self.check_for_update();
        }
    }

    fn write_update_notice(&self) {
        if let Some(root) = &self.root {
            self.update_notice.write(root);
        }
    }

    /// slotPlus 3.4: the rows wearing the blue dot for something waiting: Check for Updates
    /// (and Online, on the way to it) when a newer version is out.
    fn alert_rows(&self) -> &'static [QuickRow] {
        let running = crate::build_info::Build::current().version;
        match self.update_notice.dot(running) {
            true => &[QuickRow::CheckUpdates],
            false => &[],
        }
    }

    /// slotPlus 3.4: once a day, while Wi-Fi is up on the shelf anyway, look for a newer
    /// version without a screen. Wi-Fi isn't brought up for it.
    fn quiet_update_check(&mut self) {
        let now = crate::update::now_unix();
        // A minute after slot starts, so it's not in the way of the first look round.
        // slotPlus (GKD): BasedOS is looked for only when asked.
        let ready = !crate::baseos::is_gkd()
            && matches!(self.phase, Phase::Shelf)
            && self.now() >= QUIET_CHECK_AFTER_MS
            && self.update.is_none()
            && !self.quiet_checking
            && self.update_offered()
            && self.update_notice.due(now)
            && !crate::update::clock_is_wrong(now)
            && self.wifi_up();
        if !ready {
            return;
        }
        self.quiet_checking = true;
        self.update_busy = true;
        self.update_notice.checked = now;
        self.write_update_notice();
        self.update_jobs.ask(UpdateJob::Check);
    }

    /// slotPlus 3.4: the answer to the shelf's own look.
    fn quiet_update_event(&mut self, event: UpdateEvent) {
        match event {
            UpdateEvent::Available(offers) => {
                let newest = offers
                    .iter()
                    .find(|o| o.kind == Kind::Slot)
                    .or(offers.first())
                    .map(|o| match o.kind {
                        Kind::Slot => o.version.clone(),
                        Kind::BaseOs => format!("baseos {}", o.version),
                        Kind::BasedOs => format!("basedos {}", o.version),
                    });
                if let Some(v) = newest {
                    if self.update_notice.found(&v, crate::update::now_unix()) {
                        self.hud.toast(Toast::UpdateAvailable, self.now());
                    }
                }
            }
            UpdateEvent::UpToDate => self.update_notice.up_to_date(),
            UpdateEvent::OtherEdition(_) => return,
            _ => {}
        }
        self.quiet_checking = false;
        self.update_busy = false;
        self.write_update_notice();
    }

    fn open_fetch_missing_art(&mut self) {
        if !self.link_active() {
            self.open_fetch_art();
        }
    }

    fn net_rows(&self) -> Vec<crate::networks::NetRow> {
        crate::networks::list_rows(self.wifi(), self.state.wifi_off)
    }

    fn open_networks(&mut self) {
        let joined = self.wifi().status.ssid.clone().filter(|_| self.wifi_up());
        self.phase = Phase::Networks {
            pick: joined.map_or(
                crate::networks::NetPick::Top,
                crate::networks::NetPick::Name,
            ),
        };
        if !self.state.wifi_off {
            self.hold_wifi();
        }
    }

    fn networks_input(&mut self, action: Action) {
        let rows = self.net_rows();
        let Phase::Networks { pick } = &self.phase else {
            return;
        };
        let at = crate::networks::selected(&rows, pick);
        let n = rows.len();
        let to = match action {
            Action::GbaDown(Btn::Up) if n > 0 => (at + n - 1) % n,
            Action::GbaDown(Btn::Down) if n > 0 => (at + 1) % n,
            Action::GbaDown(Btn::A) => {
                if let Some(row) = rows.get(at).cloned() {
                    self.pick_network(row);
                }
                return;
            }
            Action::GbaDown(Btn::B) | Action::QuickMenu => {
                self.phase = Phase::QuickMenu {
                    row: QuickRow::Networks,
                };
                return;
            }
            _ => return,
        };
        self.phase = Phase::Networks {
            pick: crate::networks::NetPick::of(&rows[to]),
        };
    }

    fn network_scan_input(&mut self, action: Action) {
        use crate::networks::NetPick;
        let rows = crate::networks::scan_rows(self.wifi());
        let Phase::NetworkScan { pick } = &self.phase else {
            return;
        };
        let at = crate::networks::selected(&rows, pick);
        let n = rows.len();
        let to = match action {
            Action::GbaDown(Btn::Up) if n > 0 => (at + n - 1) % n,
            Action::GbaDown(Btn::Down) if n > 0 => (at + 1) % n,
            Action::GbaDown(Btn::A) => {
                if let Some(row) = rows.get(at).cloned() {
                    self.pick_network(row);
                }
                return;
            }
            Action::GbaDown(Btn::B) | Action::QuickMenu => {
                self.phase = Phase::Networks {
                    pick: NetPick::Scan,
                };
                return;
            }
            _ => return,
        };
        self.phase = Phase::NetworkScan {
            pick: NetPick::of(&rows[to]),
        };
    }

    fn pick_network(&mut self, row: crate::networks::NetRow) {
        use crate::networks::{NetPick, NetRow, NAME_TITLE, PASSWORD_TITLE};
        match row {
            NetRow::Scan => {
                self.wifi_send(crate::wifi::Cmd::ClearScan);
                self.phase = Phase::NetworkScan { pick: NetPick::Top };
            }
            NetRow::Saved(s) => {
                self.phase = Phase::NetworkPage {
                    ssid: s.ssid,
                    row: 0,
                }
            }
            NetRow::Nearby(n) if n.secured => self.open_keyboard(
                PASSWORD_TITLE,
                Some(&n.ssid),
                KeyboardFor::Password {
                    ssid: n.ssid.clone(),
                    hidden: false,
                },
                slot_ui::Layout::General,
                "",
            ),
            NetRow::Nearby(n) => self.join_network(n.ssid, String::new(), false),
            NetRow::Other => self.open_keyboard(
                NAME_TITLE,
                None,
                KeyboardFor::NetworkName,
                slot_ui::Layout::General,
                "",
            ),
        }
    }

    fn open_keyboard(
        &mut self,
        title: &str,
        subtitle: Option<&str>,
        task: KeyboardFor,
        layout: slot_ui::Layout,
        text: &str,
    ) {
        let kb = slot_ui::Keyboard::new(layout, title, subtitle, text);
        self.keyboard = Some((kb, task));
    }

    fn save_romm(&self) {
        if let Some(root) = &self.root {
            let _ = self.romm.save(root);
        }
    }

    fn pair_romm(&mut self) {
        if self.romm.server.trim().is_empty() {
            self.set_update(Some(UpdateState::Notice(NetNotice::RommNoServer)));
            return;
        }
        self.start_pairing();
    }

    fn start_pairing(&mut self) {
        if let Some(root) = &self.root {
            if self.romm.save(root).is_ok() {
                self.romm = crate::romm::RommConf::load(root);
            }
        }
        self.pair_for = PairFor::Romm;
        self.pair_screen = PairScreen::Starting;
        self.phase = Phase::RommPair;
        self.romm_jobs.ask(RommJob::Pair(self.romm.clone()));
    }

    fn leave_pairing(&mut self) {
        self.romm_jobs.ask(RommJob::CancelPair);
        self.phase = Phase::QuickMenu {
            row: QuickRow::RommPair,
        };
    }

    fn pair_retryable(&self) -> bool {
        matches!(
            self.pair_screen,
            PairScreen::Failed(
                PairFail::Offline
                    | PairFail::Denied
                    | PairFail::Expired
                    | PairFail::NoAddress
                    | PairFail::Refused
                    | PairFail::Busy
            )
        )
    }

    fn pair_input(&mut self, action: Action) {
        if self.shelf_pair_input(action) {
            return;
        }
        match action {
            Action::GbaDown(Btn::B) | Action::QuickMenu => self.leave_pairing(),
            Action::GbaDown(Btn::A) if self.pair_retryable() => self.start_pairing(),
            _ => {}
        }
    }

    fn romm_busy(&self) -> bool {
        self.romm.paired()
    }

    fn stop_romm(&mut self) {
        self.romm_open = false;
        if self.romm_busy() {
            self.romm_jobs.ask(RommJob::Stop);
        }
    }

    fn romm_quiet(&self) -> bool {
        self.seated_cart().is_none() && !matches!(self.phase, Phase::Doze { .. })
    }

    fn romm_tick(&mut self, now: Millis) {
        if !self.romm_quiet() {
            if self.romm_open {
                self.stop_romm();
            }
            return;
        }
        for (platform, stem) in std::mem::take(&mut self.romm_gifts) {
            self.gift_arrived(platform, &stem);
        }
        if !matches!(self.phase, Phase::Unwrap { .. }) {
            if let Some(carts) = self.romm_carts.take() {
                self.adopt_rescan(carts);
            }
        }
        if !self.romm.paired() || !self.wifi_up() {
            if self.romm_open {
                self.stop_romm();
            }
            return;
        }
        if !self.romm_open {
            self.romm_open = true;
            self.romm_poll_at = now;
        }
        if now >= self.romm_poll_at {
            self.romm_poll_at = now + ROMM_POLL_MS;
            self.romm_jobs.ask(RommJob::Claim);
        }
    }

    /// slotPlus 3.3: the games that have just arrived on the card, for the achievements
    /// service to fetch their sets.
    pub fn take_arrivals(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.arrivals)
    }

    fn gift_arrived(&mut self, platform: Platform, stem: &str) {
        if let Some(root) = self.root.clone() {
            self.gifts.add(&root, platform, stem);
        }
    }

    fn seated_gift(&self) -> Option<(Platform, String)> {
        let shelf = self.shelf();
        let cart = shelf.carts.get(shelf.index)?;
        self.gifts
            .holds(cart.platform, &cart.stem)
            .then(|| (cart.platform, cart.stem.clone()))
    }

    fn unwrap_seated(&mut self) -> bool {
        if !self.on_shelf() {
            return false;
        }
        let Some((_, stem)) = self.seated_gift() else {
            return false;
        };
        self.play_held = None;
        self.unwrap_scene = self.unwrap_tex.map(|_| UnwrapScene::new(self.now()));
        self.phase = Phase::Unwrap { stem };
        true
    }

    fn draw_unwrap(&self, out: &mut Vec<Draw>) -> bool {
        let (Phase::Unwrap { stem }, Some(scene), Some(tex)) =
            (&self.phase, &self.unwrap_scene, &self.unwrap_tex)
        else {
            return false;
        };
        let shelf = self.shelf();
        let Some(cart) = shelf.carts.get(shelf.index) else {
            return false;
        };
        let canvas = self.canvas();
        shelf.draw_row(canvas, Some(stem), 0.0, 0.0, 1.0, out);
        unwrap_draws(
            &scene.frame(self.now()),
            tex,
            (cart.platform, stem),
            |rect, out| shelf.draw_cart_at(shelf.index, rect, out),
            canvas,
            out,
        );
        draw_empty_slot(canvas, self.slot_faces, out);
        true
    }

    pub fn set_unwrap_tex(&mut self, tex: UnwrapTextures) {
        self.unwrap_tex = Some(tex);
    }

    pub fn has_gifts(&self) -> bool {
        !self.gifts.is_empty()
    }

    pub fn gift_held(&self, platform: Platform, stem: &str) -> bool {
        self.gifts.holds(platform, stem)
    }

    pub fn gift_wants(&self) -> Vec<(usize, (Platform, String))> {
        let shelf = self.shelf();
        shelf
            .around(GIFT_REACH)
            .into_iter()
            .filter(|i| shelf.wrapped(*i).is_none())
            .filter_map(|i| {
                let cart = shelf.carts.get(i)?;
                self.gifts
                    .holds(cart.platform, &cart.stem)
                    .then(|| (i, (cart.platform, cart.stem.clone())))
            })
            .collect()
    }

    pub fn set_gift_box(&mut self, i: usize, tex: TexId) {
        self.shelf_mut().set_wrapped(i, Some(tex));
    }

    fn finish_unwrap(&mut self, stem: &str) {
        let platform = self
            .shelf()
            .carts
            .get(self.shelf().index)
            .filter(|c| c.stem == stem)
            .map(|c| c.platform);
        if let (Some(root), Some(platform)) = (self.root.clone(), platform) {
            self.gifts.remove(&root, platform, stem);
        }
        for (_, shelf) in &mut self.shelves {
            for i in 0..shelf.carts.len() {
                if shelf.carts[i].stem == stem
                    && platform.is_none_or(|p| shelf.carts[i].platform == p)
                {
                    shelf.set_wrapped(i, None);
                }
            }
        }
        self.unwrap_scene = None;
        self.phase = Phase::Shelf;
    }

    fn romm_unpaired(&mut self) {
        self.romm.unpair();
        self.romm_note = None;
        self.romm_online = false;
        self.save_romm();
        if let Phase::QuickMenu { row } = self.phase {
            if row.page() == QuickRow::ROMM {
                let hidden = self.hidden_rows();
                self.phase = Phase::QuickMenu {
                    row: QuickRow::ROMM[0].shown(&hidden)[0],
                };
            }
        }
    }

    fn take_romm_events(&mut self) {
        while let Some(event) = self.romm_jobs.take() {
            match event {
                RommEvent::Paired { token, device_id } => {
                    self.romm.token = Some(token);
                    self.romm.device_id = Some(device_id);
                    self.romm_online = false;
                    self.save_romm();
                    self.romm_jobs.ask(RommJob::Start(self.romm.clone()));
                    if matches!(self.phase, Phase::RommPair) {
                        let hidden = self.hidden_rows();
                        self.phase = Phase::QuickMenu {
                            row: QuickRow::ROMM[0].shown(&hidden)[0],
                        };
                    }
                }
                RommEvent::Unpaired => self.romm_unpaired(),
                RommEvent::Installed {
                    carts,
                    platform,
                    stem,
                } => {
                    self.romm_carts = Some(carts);
                    self.romm_gifts.push((platform, stem));
                }
                RommEvent::Note(note) => self.romm_note = Some(t(&note).to_string()),
                RommEvent::NoteCleared => self.romm_note = None,
                RommEvent::Online(up) => self.romm_online = up,
                RommEvent::PairShow { url, code }
                    if matches!(self.phase, Phase::RommPair) && self.pair_for == PairFor::Romm =>
                {
                    self.pair_screen = PairScreen::Show { url, code };
                }
                RommEvent::PairFailed(fail)
                    if matches!(self.phase, Phase::RommPair) && self.pair_for == PairFor::Romm =>
                {
                    self.pair_screen = PairScreen::Failed(fail);
                }
                RommEvent::PairShow { .. } | RommEvent::PairFailed(_) => {}
            }
        }
    }

    pub fn pair_view(&self) -> Option<PairView> {
        use slot_ui::PairSlot::*;
        if !matches!(self.phase, Phase::RommPair) {
            return None;
        }
        let words = |slots: [(slot_ui::PairSlot, &str); 2]| {
            slots.into_iter().map(|(s, w)| (s, w.to_string())).collect()
        };
        Some(match &self.pair_screen {
            PairScreen::Starting => PairView {
                url: None,
                lines: vec![(Scan, t("Connecting").into())],
            },
            PairScreen::Show { url, code } => PairView {
                url: Some(url.clone()),
                lines: vec![
                    (Scan, t("Scan with").into()),
                    (Phone, t("Your phone").into()),
                    (Enter, t("Or enter").into()),
                    (Code, code.clone()),
                    (Status, t("Waiting").into()),
                ],
            },
            PairScreen::Failed(fail) => PairView {
                url: None,
                lines: match fail {
                    PairFail::Offline => {
                        words([(Scan, t("Can't reach")), (Phone, t("the server"))])
                    }
                    PairFail::TooOld => {
                        words([(Scan, "RomM 5.4.0"), (Phone, t("or later needed"))])
                    }
                    PairFail::Denied => words([(Scan, t("Pairing")), (Phone, t("was denied"))]),
                    PairFail::Expired => words([(Scan, t("Pairing")), (Phone, t("expired"))]),
                    // slotPlus 3.4.1: RetroShelf's own failures.
                    PairFail::NoAddress => {
                        words([(Scan, t("Can't read")), (Phone, t("the Wi-Fi address"))])
                    }
                    PairFail::Refused => {
                        words([(Scan, t("RetroShelf refused")), (Phone, t("the link"))])
                    }
                    PairFail::Busy => {
                        words([(Scan, t("RetroShelf is busy")), (Phone, t("Try again later."))])
                    }
                },
            },
        })
    }

    pub fn set_pair_faces(&mut self, faces: Option<PairFaces>) {
        self.pair_faces = faces;
    }

    fn draw_pair(&self, out: &mut Vec<Draw>) {
        let empty = [];
        let (qr, lines) = match &self.pair_faces {
            Some(f) => (f.qr, f.lines.as_slice()),
            None => (None, empty.as_slice()),
        };
        slot_ui::PairScreen {
            qr,
            lines,
            ground: self.menu_ground(),
            canvas: self.canvas(),
        }
        .draw(out);
        draw_empty_slot(self.canvas(), self.slot_faces, out);
        let Some(net) = self.net_legends.as_ref() else {
            return;
        };
        let light = self.light() as usize;
        self.draw_side_legend(net.cancel[light], false, self.legend_y(), out);
        if self.pair_retryable() {
            self.draw_side_legend(net.retry[light], true, self.legend_y(), out);
        }
    }

    fn join_network(&mut self, ssid: String, password: String, hidden: bool) {
        self.joined_hidden = Some((ssid.clone(), hidden));
        self.wifi_send(crate::wifi::Cmd::Join {
            ssid: ssid.clone(),
            password,
            hidden,
        });
        self.phase = Phase::NetworkPage { ssid, row: 0 };
    }

    fn keyboard_input(&mut self, action: Action) {
        let btn = match action {
            Action::GbaDown(b) => b,
            Action::QuickMenu => Btn::Menu,
            _ => return,
        };
        let Some((kb, _)) = self.keyboard.as_mut() else {
            return;
        };
        if kb.help() {
            self.held_dir = None;
        }
        match kb.press(btn) {
            slot_ui::Typed::Cancelled => self.keyboard = None,
            slot_ui::Typed::Done(text) => self.keyboard_done(text),
            _ => {}
        }
    }

    fn keyboard_done(&mut self, text: String) {
        use crate::networks::{OPEN_HINT, PASSWORD_TITLE};
        use crate::wifi::wpa::password_ok;
        let Some(task) = self.keyboard.as_ref().map(|k| k.1.clone()) else {
            return;
        };
        let refuse = |a: &mut App| a.set_update(Some(UpdateState::Notice(NetNotice::Password)));
        match task {
            KeyboardFor::NetworkName if text.is_empty() => {}
            KeyboardFor::NetworkName => self.open_keyboard(
                PASSWORD_TITLE,
                Some(OPEN_HINT),
                KeyboardFor::Password {
                    ssid: text,
                    hidden: true,
                },
                slot_ui::Layout::General,
                "",
            ),
            KeyboardFor::CollectionName => self.name_collection(text),
            KeyboardFor::CartName { platform, stem } => {
                self.keyboard = None;
                self.rename_cart(platform, &stem, &text);
            }
            KeyboardFor::RommServer => {
                self.romm.server = text.trim().to_string();
                self.keyboard = None;
                self.save_romm();
            }
            KeyboardFor::Nickname => {
                self.state.nickname = crate::invite::cut_name(text.trim()).to_string();
                self.keyboard = None;
                self.persist();
                // slotPlus: a HuCard's back has the name written on it.
                self.core_stale = true;
            }
            KeyboardFor::RommPort => {
                let port = match text.trim() {
                    "" => None,
                    t => match t.parse::<u16>() {
                        Ok(p) if p > 0 => Some(p),
                        _ => {
                            return self.set_update(Some(UpdateState::Notice(NetNotice::RommPort)))
                        }
                    },
                };
                self.romm.port = port;
                self.keyboard = None;
                self.save_romm();
            }
            KeyboardFor::Password { ssid, hidden } => {
                if !password_ok(&text, !hidden) {
                    return refuse(self);
                }
                self.keyboard = None;
                self.join_network(ssid, text, hidden);
            }
            KeyboardFor::AchievementsUser => {
                self.keyboard = None;
                let name = text.trim().to_string();
                if !name.is_empty() && name != self.achievement_settings.username {
                    self.save_achievements(slot_achievements::Change::Username(name));
                }
            }
            KeyboardFor::AchievementsPassword => {
                self.keyboard = None;
                if !text.is_empty() {
                    self.save_achievements(slot_achievements::Change::Password(text));
                }
            }
        }
    }

    fn network_page_input(&mut self, action: Action) {
        use crate::networks::{page_rows, PageRow};
        use crate::wifi::Cmd;
        let Phase::NetworkPage { ssid, row } = &self.phase else {
            return;
        };
        let (ssid, row) = (ssid.clone(), *row);
        let snap = self.wifi();
        let saved = snap.saved.iter().find(|s| s.ssid == ssid).cloned();
        let rows = page_rows(snap, &ssid, self.state.wifi_off);
        let n = rows.len();
        let at = row.min(n - 1);
        let to = match action {
            Action::GbaDown(Btn::Up) => (at + n - 1) % n,
            Action::GbaDown(Btn::Down) => (at + 1) % n,
            Action::GbaDown(Btn::B) | Action::QuickMenu => {
                self.phase = Phase::Networks {
                    pick: crate::networks::NetPick::Name(ssid),
                };
                return;
            }
            Action::GbaDown(Btn::A | Btn::Left | Btn::Right) => {
                let a = action == Action::GbaDown(Btn::A);
                if a && rows[at] == PageRow::Password {
                    let hidden = self
                        .joined_hidden
                        .as_ref()
                        .is_some_and(|(s, hidden)| *s == ssid && *hidden);
                    let task = KeyboardFor::Password {
                        ssid: ssid.clone(),
                        hidden,
                    };
                    return self.open_keyboard(
                        crate::networks::PASSWORD_TITLE,
                        Some(&ssid),
                        task,
                        slot_ui::Layout::General,
                        "",
                    );
                }
                let Some(saved) = saved else {
                    return;
                };
                match rows[at] {
                    PageRow::AutoJoin => self.wifi_send(Cmd::AutoJoin {
                        id: saved.id,
                        on: !saved.auto_join,
                    }),
                    PageRow::Connect if a => self.wifi_send(Cmd::Connect(saved.id)),
                    PageRow::Disconnect if a => self.wifi_send(Cmd::Disconnect),
                    PageRow::Forget if a => self.forget_prompt = true,
                    _ => {}
                }
                return;
            }
            _ => return,
        };
        self.phase = Phase::NetworkPage { ssid, row: to };
    }

    fn forget_input(&mut self, action: Action) {
        match action {
            Action::GbaDown(Btn::A) => {
                self.forget_prompt = false;
                let Phase::NetworkPage { ssid, .. } = &self.phase else {
                    return;
                };
                let ssid = ssid.clone();
                let mut ids: Vec<u32> = self
                    .wifi()
                    .saved
                    .iter()
                    .filter(|s| s.ssid == ssid)
                    .map(|s| s.id)
                    .collect();
                ids.sort_unstable_by(|a, b| b.cmp(a));
                for id in ids {
                    self.wifi_send(crate::wifi::Cmd::Forget(id));
                }
                let now = self.now();
                self.hud
                    .toast_saying(Toast::Forgotten, &format!("{ssid} was forgotten"), now);
                self.forgotten = Some(ssid.clone());
                self.phase = Phase::Networks {
                    pick: crate::networks::NetPick::Name(ssid),
                };
            }
            Action::GbaDown(Btn::B) => self.forget_prompt = false,
            _ => {}
        }
    }

    pub fn forgotten_network(&self) -> Option<&str> {
        self.forgotten.as_deref()
    }

    pub fn toast_tex(&self, toast: Toast) -> Option<TexId> {
        self.hud.toast_tex(toast)
    }

    pub fn forget_prompt(&self) -> Option<String> {
        match (&self.phase, self.forget_prompt) {
            (Phase::NetworkPage { ssid, .. }, true) => {
                Some(tf("Forget {name}?", &[("name", ssid)]))
            }
            _ => None,
        }
    }

    pub fn network_screen(&self) -> Option<crate::networks::NetScreen> {
        use crate::networks::{
            list_line, list_message, list_rows, page_line, page_rows, scan_message, scan_rows,
            selected, NetScreen,
        };
        let (snap, off) = (self.wifi(), self.state.wifi_off);
        match &self.phase {
            Phase::Networks { pick } => {
                let rows = list_rows(snap, off);
                Some(NetScreen {
                    selected: selected(&rows, pick),
                    lines: rows.iter().map(|r| list_line(r, snap)).collect(),
                    message: list_message(off),
                })
            }
            Phase::NetworkScan { pick } => {
                let rows = scan_rows(snap);
                Some(NetScreen {
                    selected: selected(&rows, pick),
                    lines: rows.iter().map(|r| list_line(r, snap)).collect(),
                    message: scan_message(snap),
                })
            }
            Phase::NetworkPage { ssid, row } => {
                let rows = page_rows(snap, ssid, off);
                Some(NetScreen {
                    selected: (*row).min(rows.len() - 1),
                    lines: rows
                        .iter()
                        .map(|r| page_line(*r, snap, ssid, off))
                        .collect(),
                    message: None,
                })
            }
            _ => None,
        }
    }

    pub fn network_action(&self) -> Option<&'static str> {
        use crate::networks::{list_rows, page_rows, scan_rows, selected, NetRow, PageRow};
        let (snap, off) = (self.wifi(), self.state.wifi_off);
        let pick_action = |row: &NetRow| match row {
            NetRow::Saved(_) => "Open",
            NetRow::Nearby(_) | NetRow::Other => "Join",
            NetRow::Scan => "Scan",
        };
        match &self.phase {
            Phase::Networks { pick } => {
                let rows = list_rows(snap, off);
                rows.get(selected(&rows, pick)).map(pick_action)
            }
            Phase::NetworkScan { pick } => {
                let rows = scan_rows(snap);
                rows.get(selected(&rows, pick)).map(pick_action)
            }
            Phase::NetworkPage { ssid, row } => {
                let rows = page_rows(snap, ssid, off);
                match rows[(*row).min(rows.len() - 1)] {
                    PageRow::Status | PageRow::Ip => None,
                    PageRow::Password => Some("Open"),
                    PageRow::Connect => Some("Connect"),
                    PageRow::Disconnect => Some("Disconnect"),
                    PageRow::AutoJoin => Some("Change"),
                    PageRow::Forget => Some("Forget"),
                }
            }
            _ => None,
        }
    }

    pub fn network_back(&self) -> &'static str {
        let scanning =
            matches!(self.phase, Phase::NetworkScan { .. }) && self.wifi().scan.is_none();
        if scanning {
            "Cancel"
        } else {
            "Back"
        }
    }

    pub fn keyboard(&self) -> Option<&slot_ui::Keyboard> {
        self.keyboard.as_ref().map(|k| &k.0)
    }

    pub fn keyboard_for(&self) -> Option<&KeyboardFor> {
        self.keyboard.as_ref().map(|k| &k.1)
    }

    pub fn take_keyboard_tex(&mut self) -> Option<slot_ui::KeyboardTex> {
        self.keyboard_tex.take()
    }

    pub fn set_keyboard_tex(&mut self, tex: Option<slot_ui::KeyboardTex>) {
        self.keyboard_tex = tex;
    }

    pub fn set_network_faces(
        &mut self,
        lines: Vec<slot_ui::NetLine>,
        message: Option<slot_ui::NetFace>,
    ) {
        self.net_lines = lines;
        self.net_message = message;
    }

    pub fn set_network_icons(&mut self, icons: slot_ui::NetIcons) {
        self.net_icons = Some(icons);
    }

    pub fn set_network_legends(&mut self, legends: NetLegends) {
        self.net_legends = Some(legends);
    }

    pub fn set_forget_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.forget_faces = faces;
    }

    /// The on-screen keyboard over the whole screen, once its faces are up. False while
    /// no keyboard is open.
    fn draw_keyboard_screen(&self, out: &mut Vec<Draw>) -> bool {
        let Some((kb, _)) = &self.keyboard else {
            return false;
        };
        let Some(tex) = &self.keyboard_tex else {
            // Its faces arrive next frame; until then, just the ground.
            slot_ui::draw_menu_ground(self.canvas(), self.menu_ground(), out);
            return true;
        };
        slot_ui::draw_keyboard(self.canvas(), self.menu_ground(), tex, kb, out);
        if kb.help() {
            return true;
        }
        // The shelf's own slot, as under the menu, so the legends' ink matches it.
        draw_empty_slot(self.canvas(), self.slot_now(), out);
        slot_ui::draw_keyboard_legends(self.canvas(), tex, out);
        true
    }

    fn draw_networks(&self, out: &mut Vec<Draw>) {
        if let (Some(_), Some(_)) = (&self.keyboard, &self.keyboard_tex) {
            self.draw_keyboard_screen(out);
            return;
        }
        slot_ui::NetworkList {
            lines: &self.net_lines,
            icons: self.net_icons,
            selected: self.network_screen().map_or(0, |s| s.selected),
            message: self.net_message,
            pointer: self.quick_menu_faces.as_ref().map(|f| f.pointer),
            ground: self.menu_ground(),
            canvas: self.canvas(),
        }
        .draw(out);
        draw_empty_slot(self.canvas(), self.slot_faces, out);
        let Some(faces) = &self.quick_menu_faces else {
            return;
        };
        let light = self.legends_light();
        let [back, change, open, ..] = match light {
            true => faces.legend_light,
            false => faces.legend,
        };
        let net = self.net_legends.as_ref();
        let left = match self.network_back() {
            "Cancel" => net.map_or(back, |n| n.cancel[light as usize]),
            _ => back,
        };
        self.draw_side_legend(left, false, self.legend_y(), out);
        let right = match self.network_action() {
            Some("Open") => Some(open),
            Some("Change") => Some(change),
            Some("Join") => net.map(|n| n.join[light as usize]),
            Some("Scan") => net.map(|n| n.scan[light as usize]),
            Some("Connect") => net.map(|n| n.connect[light as usize]),
            Some("Disconnect") => net.map(|n| n.disconnect[light as usize]),
            Some("Forget") => net.map(|n| n.forget[light as usize]),
            _ => None,
        };
        if let Some(right) = right {
            self.draw_side_legend(right, true, self.legend_y(), out);
        }
    }

    pub fn networks_value(&self) -> String {
        if self.state.wifi_off {
            return t("Off").into();
        }
        match &self.wifi().status.ssid {
            Some(ssid) if self.wifi_up() => ssid.clone(),
            _ => t("Not Connected").into(),
        }
    }

    pub fn update_shown(&self) -> bool {
        self.update.is_some()
    }

    pub fn update_progress(&self) -> Option<f32> {
        match self.update.as_ref()? {
            UpdateState::Downloading(r, got) | UpdateState::Cancelling(r, got) => {
                Some((*got as f32 / r.size.max(1) as f32).clamp(0.0, 1.0))
            }
            UpdateState::Closing(_) => Some(1.0),
            _ => None,
        }
    }

    fn set_update(&mut self, state: Option<UpdateState>) {
        self.update = state;
        self.update_at = self.now();
        self.update_back = false;
    }

    pub fn update_text(&self) -> Option<(String, String)> {
        let running = crate::build_info::Build::current().version;
        let retry = t("Nothing was changed. Try again later.");
        let (title, detail) = match self.update.as_ref()? {
            UpdateState::Checking => (t("Checking for updates").into(), String::new()),
            UpdateState::Available(offers, _) => (
                match offers.len() {
                    1 => t("An update is available"),
                    _ => t("Updates are available"),
                }
                .into(),
                // slotPlus (GKD): what it is and how big.
                match self.update_chosen() {
                    Some(Kind::BasedOs) => offers
                        .iter()
                        .find(|o| o.kind == Kind::BasedOs)
                        .map(|o| {
                            let mb = o.size.div_ceil(1_000_000);
                            format!("BasedOS {}, {mb} MB", o.version)
                        })
                        .unwrap_or_default(),
                    _ => String::new(),
                },
            ),
            UpdateState::Battery(r) => (
                t("Battery is low").into(),
                match r.kind {
                    Kind::BasedOs => t("Plug in before updating BasedOS. A installs anyway."),
                    _ => t("Plug in before updating BaseOS. A installs anyway."),
                }
                .into(),
            ),
            // slotPlus (GKD): only BasedOS was looked for.
            UpdateState::UpToDate if crate::baseos::is_gkd() => (
                tf("{name} is up to date", &[("name", "BasedOS")]),
                crate::baseos::basedos_running()
                    .map(|v| tf("{version} is the latest version.", &[("version", &v)]))
                    .unwrap_or_default(),
            ),
            UpdateState::UpToDate => (
                tf("{name} is up to date", &[("name", crate::edition::NAME)]),
                match &self.other_edition {
                    Some(_) => tf(
                        "{version}. X switches to {name}.",
                        &[("version", running), ("name", crate::edition::OTHER_NAME)],
                    ),
                    None => tf("{version} is the latest version.", &[("version", running)]),
                },
            ),
            UpdateState::Switch(r) => (
                tf("Switch to {name}?", &[("name", crate::edition::OTHER_NAME)]),
                // Moving to Core starts its settings fresh (`settle_edition`), so it says so
                // in place of the version.
                match crate::edition::OTHER_KEY {
                    "core" => t("Saves stay. Core starts on its own settings.").into(),
                    _ => tf("A installs {version}. Saves stay.", &[("version", &r.version)]),
                },
            ),
            UpdateState::CheckFailed => (
                t("Could not fetch update info").into(),
                t("Try again later.").into(),
            ),
            UpdateState::Notice(NetNotice::Password) => {
                (t("Invalid Password").into(), String::new())
            }
            UpdateState::Notice(NetNotice::RommPort) => (t("Invalid Port").into(), String::new()),
            UpdateState::Notice(NetNotice::NoClock) => (
                t("Clock Not Set").into(),
                t("Set the date and time, then try again.").into(),
            ),
            UpdateState::Notice(NetNotice::NoNetwork) => {
                (t("Not connected").into(), t("Join a Wi-Fi network first.").into())
            }
            UpdateState::Notice(NetNotice::RommNoServer) => (
                t("Enter a server first").into(),
                t("Set Server before pairing.").into(),
            ),
            UpdateState::Notice(NetNotice::ServerFailed) => {
                (t("Gamebit failed").into(), t("Gamebit has stopped.").into())
            }
            UpdateState::Downloading(..)
            | UpdateState::Cancelling(..)
            | UpdateState::Closing(_) => return None,
            UpdateState::Failed(f) => {
                let (title, detail) = match f {
                    UpdateFail::NoWifi => {
                        (t("Could not join Wi-Fi"), t("Check Wi-Fi in the Online menu."))
                    }
                    UpdateFail::Offline => (
                        t("Could not connect"),
                        t("Check the network has internet access."),
                    ),
                    UpdateFail::Clock => (
                        t("Could not check for updates"),
                        t("Set the date and time, then try again."),
                    ),
                    UpdateFail::Download => (t("Download failed"), retry),
                    UpdateFail::Checksum => (t("The download was damaged"), retry),
                    UpdateFail::Bad => (t("The update could not be read"), retry),
                    UpdateFail::Space => (
                        t("Not enough space on the card"),
                        t("Free some space, then try again."),
                    ),
                    UpdateFail::Rejected(why) if crate::baseos::is_gkd() => {
                        (t("BasedOS refused the update"), why.as_str())
                    }
                    UpdateFail::Rejected(why) => (t("BaseOS refused the update"), why.as_str()),
                };
                (title.into(), detail.into())
            }
        };
        Some((title, detail))
    }

    fn check_for_update(&mut self) {
        self.other_edition = None;
        self.hold_wifi();
        self.update_jobs.ask(UpdateJob::Check);
        self.update_busy = true;
        self.set_update(Some(UpdateState::Checking));
    }

    fn update_input(&mut self, action: Action) {
        if let (Some(UpdateState::Downloading(r, got)), Action::GbaDown(Btn::B)) =
            (&self.update, action)
        {
            let (r, got) = (r.clone(), *got);
            if self.update_jobs.cancel() {
                self.cancel_update(r, got);
            }
            return;
        }
        match (&mut self.update, action) {
            (Some(UpdateState::Available(offers, i)), Action::GbaDown(Btn::Left)) => {
                *i = i.saturating_sub(1).min(offers.len() - 1)
            }
            (Some(UpdateState::Available(offers, i)), Action::GbaDown(Btn::Right)) => {
                *i = (*i + 1).min(offers.len() - 1)
            }
            (Some(UpdateState::Available(offers, i)), Action::GbaDown(Btn::A)) => {
                let r = offers[*i].clone();
                match r.kind.is_system() && !self.charged_to_repair() {
                    true => self.set_update(Some(UpdateState::Battery(r))),
                    false => self.install_update(r),
                }
            }
            (Some(UpdateState::Battery(r)), Action::GbaDown(Btn::A)) => {
                let r = r.clone();
                self.install_update(r);
            }
            (Some(UpdateState::UpToDate), Action::GbaDown(Btn::X)) => {
                if let Some(r) = self.other_edition.clone() {
                    self.set_update(Some(UpdateState::Switch(r)));
                }
            }
            (Some(UpdateState::Switch(r)), Action::GbaDown(Btn::A)) => {
                let r = r.clone();
                self.install_update(r);
            }
            (Some(UpdateState::Switch(_)), Action::GbaDown(Btn::B)) => {
                self.set_update(Some(UpdateState::UpToDate));
            }
            (
                Some(
                    UpdateState::Downloading(..)
                    | UpdateState::Cancelling(..)
                    | UpdateState::Closing(_),
                ),
                _,
            ) => {}
            (_, Action::GbaDown(Btn::B)) => self.set_update(None),
            _ => {}
        }
    }

    fn install_update(&mut self, r: Release) {
        self.hold_wifi();
        self.update_jobs.ask(UpdateJob::Install(r.clone()));
        self.update_busy = true;
        // The update's own two-socket board: Slot's chip hops from mGBA's socket to gpSP's.
        let mut picker = CorePicker::open(&Core::pair(Platform::Gba), Core::Mgba, self.now());
        picker.start(self.now());
        self.update_picker = Some(picker);
        self.update_seat_at = None;
        self.set_update(Some(UpdateState::Downloading(r, 0)));
    }

    fn cancel_update(&mut self, r: Release, got: u64) {
        let now = self.now();
        if let Some(picker) = &mut self.update_picker {
            picker.press(Press::Back, now);
        }
        self.update_busy = false;
        self.set_update(Some(UpdateState::Cancelling(r, got)));
        let led = self.led_state();
        self.set_led(led);
    }

    fn take_update_events(&mut self) {
        while let Some(event) = self.update_jobs.take() {
            if event == UpdateEvent::Cancelled {
                continue;
            }
            if self.quiet_checking && self.update.is_none() {
                self.quiet_update_event(event);
                continue;
            }
            // slotPlus 3.4: what Check for Updates finds keeps the dot right too.
            match &event {
                UpdateEvent::UpToDate => {
                    self.update_notice.up_to_date();
                    self.write_update_notice();
                }
                UpdateEvent::Available(offers) => {
                    if let Some(o) = offers.iter().find(|o| o.kind == Kind::Slot) {
                        self.update_notice.version = o.version.clone();
                        self.update_notice.seen = o.version.clone();
                        self.write_update_notice();
                    }
                }
                _ => {}
            }
            self.update_busy &= matches!(event, UpdateEvent::Progress(_));
            match (&mut self.update, event) {
                (Some(UpdateState::Downloading(_, got)), UpdateEvent::Progress(n)) => *got = n,
                (Some(UpdateState::Downloading(r, _)), UpdateEvent::Staged) => {
                    let r = r.clone();
                    self.update_sounded = false;
                    self.set_update(Some(UpdateState::Closing(r)));
                    let led = self.led_state();
                    self.set_led(led);
                }
                (Some(UpdateState::Downloading(..)), UpdateEvent::Failed(f)) => {
                    self.set_update(Some(UpdateState::Failed(f)));
                    let led = self.led_state();
                    self.set_led(led);
                }
                (Some(UpdateState::Checking), UpdateEvent::Available(offers)) => {
                    self.update_offers = offers.clone();
                    self.set_update(Some(UpdateState::Available(offers, 0)))
                }
                (Some(UpdateState::Checking), UpdateEvent::OtherEdition(r)) => {
                    self.other_edition = Some(r.clone());
                }
                (Some(UpdateState::Checking), UpdateEvent::UpToDate) => {
                    self.set_update(Some(UpdateState::UpToDate))
                }
                (Some(UpdateState::Checking), UpdateEvent::Failed(f)) => {
                    self.set_update(Some(match f {
                        UpdateFail::Clock | UpdateFail::NoWifi => UpdateState::Failed(f),
                        _ => UpdateState::CheckFailed,
                    }))
                }
                _ => {}
            }
        }
        self.quiet_update_check();
        self.step_update();
    }

    fn step_update(&mut self) {
        let now = self.now();
        let t = now.saturating_sub(self.update_at);
        let closing = matches!(self.update, Some(UpdateState::Closing(_)));
        if let Some(picker) = &mut self.update_picker {
            if !picker.closing()
                && picker.seat() == Core::Mgba
                && t >= crate::core_picker::OPEN_MS + UPDATE_SWAP_PAUSE_MS
            {
                picker.press(Press::Right, now);
            }
            if closing && !picker.closing() && picker.chip(now).seated == Some(Core::Gpsp) {
                picker.press(Press::Back, now);
                self.update_seat_at = Some(now + crate::core_picker::CLOSE_MS);
            }
        }
        match self.update {
            Some(UpdateState::Downloading(..)) => {
                let led = match (t / UPDATE_BLINK_MS) % 2 {
                    0 => self.led_state(),
                    _ => LedState::Off,
                };
                self.set_led(led);
            }
            Some(UpdateState::Cancelling(ref r, _)) => {
                if self.update_picker.as_ref().is_none_or(|p| p.finished(now)) {
                    let offers = self.update_offers.clone();
                    let i = offers.iter().position(|o| o.kind == r.kind).unwrap_or(0);
                    self.update_picker = None;
                    self.set_update(Some(UpdateState::Available(offers, i)));
                    self.update_at = now.saturating_sub(UPDATE_DROP_MS);
                    self.update_back = true;
                }
            }
            Some(UpdateState::Closing(_)) => {
                let Some(inserting) = self.update_inserting() else {
                    return;
                };
                if !self.update_sounded && inserting >= SEATED_AT - Sfx::Insert.lead() {
                    self.update_sounded = true;
                    self.sfx = Some(Sfx::Insert);
                }
                if inserting >= INSERT_S + POWER_ON_S + UPDATE_HOLD_MS as f32 / 1000.0 {
                    match self.update_chosen() {
                        Some(k) if k.is_system() => self.begin_restart(),
                        _ => {
                            self.settle_saves();
                            self.relaunching = true;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn update_inserting(&self) -> Option<f32> {
        let at = self.update_seat_at?;
        let now = self.now();
        (now >= at).then(|| (now - at) as f32 / 1000.0)
    }

    fn update_openness(&self) -> f32 {
        self.update_picker
            .as_ref()
            .map_or(0.0, |p| p.openness(self.now()))
    }

    fn draw_update(&self, out: &mut Vec<Draw>) {
        if let (
            Some(scene),
            Some(
                UpdateState::Checking
                | UpdateState::Available(..)
                | UpdateState::Downloading(..)
                | UpdateState::Cancelling(..)
                | UpdateState::Closing(_),
            ),
        ) = (self.update_scene, &self.update)
        {
            return self.draw_update_scene(scene, out);
        }
        self.draw_update_prompt(out);
    }

    fn draw_update_scene(&self, scene: UpdateScene, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        let t = self.now().saturating_sub(self.update_at) as f32;
        slot_ui::draw_menu_ground(canvas, self.menu_ground(), out);
        if let (Some(UpdateState::Closing(_)), Some(inserting)) =
            (&self.update, self.update_inserting())
        {
            let screen = ((inserting - INSERT_S) / POWER_ON_S).clamp(0.0, 1.0);
            if screen > 0.0 {
                self.draw_update_logo(scene, screen, out);
            }
            let kind = self.update_chosen().unwrap_or(Kind::Slot);
            let cart = cart_for(kind);
            SlotChrome {
                cart: &cart,
                face: Some(scene.carts[kind.index()].face),
                rest: canvas.centred(CART_W as f32),
                scale: 1.0,
                seat: (inserting / SEATED_AT).clamp(0.0, 1.0),
                turn: 0.0,
                alert: None,
                dim: 0.0,
                screen,
                game: false,
                over: true,
                behind: [None, None],
                slot: self.slot_faces,
                under: None,
                dock: None,
                canvas,
            }
            .draw(out);
            return;
        }
        slot_ui::draw_slot_back(canvas, self.slot_faces, 1.0, out);
        let rest = slot_ui::shelf_cart(canvas);
        match &self.update {
            Some(UpdateState::Available(offers, chosen)) => {
                let u = (t / UPDATE_DROP_MS as f32).min(1.0) - 1.0;
                let k = UPDATE_OVERSHOOT;
                let drop = 1.0 + (k + 1.0) * u * u * u + k * u * u;
                let phase =
                    (t - UPDATE_DROP_MS as f32).max(0.0) / UPDATE_BOB_MS * std::f32::consts::TAU;
                let rests = match offers.len() {
                    1 => vec![rest],
                    n => {
                        let scales: Vec<f32> = (0..n)
                            .map(|i| match i == *chosen {
                                true => UPDATE_PAIR_SCALE,
                                false => UPDATE_PAIR_SCALE * UPDATE_PAIR_SIDE,
                            })
                            .collect();
                        let total = scales.iter().sum::<f32>() * CART_W as f32
                            + UPDATE_PAIR_GAP * (n - 1) as f32;
                        let mut x = canvas.centred(total);
                        scales
                            .iter()
                            .map(|&scale| {
                                let at = slot_ui::shelf_cart_at(self.canvas(), x, scale);
                                x += at.w + UPDATE_PAIR_GAP;
                                at
                            })
                            .collect()
                    }
                };
                let back = match self.update_back {
                    true => ease(((t - UPDATE_DROP_MS as f32) / UPDATE_BACK_MS).clamp(0.0, 1.0)),
                    false => 1.0,
                };
                for (i, (offer, at)) in offers.iter().zip(rests).enumerate() {
                    let at = match i == *chosen {
                        true => Placed {
                            x: rest.x + (at.x - rest.x) * back,
                            y: rest.y + (at.y - rest.y) * back,
                            w: rest.w + (at.w - rest.w) * back,
                            h: rest.h + (at.h - rest.h) * back,
                        },
                        false => at,
                    };
                    let alpha = match i == *chosen {
                        true => 1.0,
                        false => back,
                    };
                    let (bob, sway) = match i == *chosen {
                        true => (
                            (1.0 - phase.cos()) / 2.0 * UPDATE_BOB_PX,
                            phase.sin() * UPDATE_SWAY,
                        ),
                        false => (0.0, 0.0),
                    };
                    let y = at.y - (at.y + at.h) * (1.0 - drop) - bob;
                    let cart = scene.carts[offer.kind.index()];
                    self.draw_update_cart(cart, Placed { y, ..at }, sway, alpha, out);
                }
            }
            Some(
                UpdateState::Downloading(..)
                | UpdateState::Cancelling(..)
                | UpdateState::Closing(_),
            ) => self.draw_update_open(scene, self.update_openness(), out),
            _ => {}
        }
        slot_ui::draw_slot_front(canvas, self.slot_faces, 1.0, out);
        if let Some(&(tex, w, h)) = self.update_faces.first() {
            let y = match self.update {
                Some(UpdateState::Checking) => UPDATE_CHECK_Y + self.canvas().inset_y(),
                _ => UPDATE_TITLE_Y + self.canvas().inset_y(),
            };
            out.push(Draw::Tex {
                x: canvas.centred(w as f32).floor(),
                y,
                w: w as f32,
                h: h as f32,
                tex,
                alpha: 1.0,
            });
            // slotPlus (GKD): the version and size, under the title.
            if let Some(&(tex, dw, dh)) = self.update_faces.get(1) {
                out.push(Draw::Tex {
                    x: canvas.centred(dw as f32).floor(),
                    y: y + (h + REPAIR_GAP) as f32,
                    w: dw as f32,
                    h: dh as f32,
                    tex,
                    alpha: 1.0,
                });
            }
        }
        let Some([cancel, install, _]) = self.update_legends else {
            return;
        };
        match self.update {
            Some(UpdateState::Checking | UpdateState::Downloading(..)) => {
                self.draw_side_legend(cancel, false, self.legend_y(), out)
            }
            Some(UpdateState::Available(..)) => {
                self.draw_side_legend(cancel, false, self.legend_y(), out);
                self.draw_side_legend(install, true, self.legend_y(), out);
            }
            _ => {}
        }
    }

    fn draw_update_logo(&self, scene: UpdateScene, alpha: f32, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        let [r, g, b, _] = scene.logo_ground;
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: canvas.w,
            h: self.canvas().h,
            colour: [r, g, b, alpha],
        });
        let (tex, w, h) = scene.logo;
        out.push(Draw::Tex {
            x: canvas.centred(w as f32).floor(),
            y: ((self.canvas().h as u32 - h) / 2) as f32,
            w: w as f32,
            h: h as f32,
            tex,
            alpha,
        });
    }

    fn draw_update_cart(
        &self,
        cart: UpdateCart,
        at: Placed,
        turn: f32,
        alpha: f32,
        out: &mut Vec<Draw>,
    ) {
        let at = grown(at, TURN_PAD as f32 * at.w / CART_W as f32);
        out.push(Draw::Turned {
            x: at.x,
            y: at.y,
            w: at.w,
            h: at.h,
            tex: cart.cart,
            alpha,
            turn,
        });
    }

    fn draw_update_open(&self, scene: UpdateScene, open: f32, out: &mut Vec<Draw>) {
        let canvas = self.canvas();
        let board = slot_ui::board_at(canvas, open);
        let cart = scene.carts[self.update_chosen().unwrap_or(Kind::Slot).index()];
        for tex in [cart.interior, scene.board] {
            out.push(Draw::Tex {
                x: board.x,
                y: board.y,
                w: board.w,
                h: board.h,
                tex,
                alpha: 1.0,
            });
        }
        if let Some(picker) = &self.update_picker {
            self.draw_board_chip(
                board,
                GBA_SEATS,
                picker.cores(),
                Core::index,
                &self.update_sockets,
                picker.chip(self.now()),
                &self.update_chips,
                Some(scene.chip),
                lift_of(open),
                out,
            );
        }
        let lit = self.update_clean().unwrap_or(0.0) * slot_ui::FINGERS.len() as f32;
        let k = board.w / slot_ui::BOARD_W as f32;
        for (i, (x0, x1)) in slot_ui::FINGERS.iter().enumerate() {
            let clean = (lit - i as f32).clamp(0.0, 1.0);
            if clean >= 1.0 {
                continue;
            }
            let [r, g, b] = TARNISH;
            out.push(Draw::Rect {
                x: board.x + x0 * k,
                y: board.y + slot_ui::FINGER_Y * k,
                w: (x1 - x0 + 1.0) * k,
                h: slot_ui::FINGER_H * k,
                colour: [r, g, b, TARNISH_ALPHA * (1.0 - clean)],
            });
        }
        self.draw_lid_shadow(None, slot_ui::shelf_cart(canvas), open, out);
        let (lid, turn) = lid_at(canvas, open);
        self.draw_update_cart(cart, lid, turn, 1.0, out);
    }

    fn draw_update_prompt(&self, out: &mut Vec<Draw>) {
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: self.canvas().h,
            colour: [0.0, 0.0, 0.0, 1.0],
        });
        let lines = &self.update_faces;
        let gaps = REPAIR_GAP * lines.len().saturating_sub(1) as u32;
        let total = lines.iter().map(|l| l.2).sum::<u32>() + gaps;
        let mut y = ((self.canvas().h as u32).saturating_sub(total) / 2) as f32;
        for &(tex, w, h) in lines {
            out.push(Draw::Tex {
                x: self.canvas().centred(w as f32).floor(),
                y,
                w: w as f32,
                h: h as f32,
                tex,
                alpha: 1.0,
            });
            y += (h + REPAIR_GAP) as f32;
        }
        let Some([cancel, install, back]) = self.update_legends else {
            return;
        };
        match self.update {
            Some(UpdateState::Available(..)) => {
                self.draw_side_legend(cancel, false, self.legend_y(), out);
                self.draw_side_legend(install, true, self.legend_y(), out);
            }
            Some(UpdateState::Battery(_) | UpdateState::Switch(_)) => {
                self.draw_side_legend(cancel, false, self.legend_y(), out);
                self.draw_side_legend(install, true, self.legend_y(), out);
            }
            Some(
                UpdateState::UpToDate
                | UpdateState::Failed(_)
                | UpdateState::CheckFailed
                | UpdateState::Notice(_),
            ) => self.draw_side_legend(back, false, self.legend_y(), out),
            _ => {}
        }
    }

    pub fn set_update_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.update_faces = faces;
    }

    pub fn set_update_scene(&mut self, scene: UpdateScene) {
        self.update_scene = Some(scene);
    }

    pub fn update_chip(&self) -> Option<usize> {
        let picker = self.update_picker.as_ref()?;
        picker.chip(self.now()).seated.map(Core::index)
    }

    pub fn update_clean(&self) -> Option<f32> {
        match self.update_chip() {
            Some(1) => self.update_progress(),
            _ => self.update_progress().map(|_| 0.0),
        }
    }

    pub fn update_versions(&self) -> Option<(String, String)> {
        match self.update.as_ref()? {
            UpdateState::Available(offers, i) => offers.get(*i),
            UpdateState::Downloading(r, _)
            | UpdateState::Cancelling(r, _)
            | UpdateState::Closing(r) => Some(r),
            _ => None,
        }
        .map(|r| (format!("v{}", r.running), format!("v{}", r.version)))
    }

    pub fn update_chosen(&self) -> Option<Kind> {
        match self.update.as_ref()? {
            UpdateState::Available(offers, i) => offers.get(*i).map(|r| r.kind),
            UpdateState::Downloading(r, _)
            | UpdateState::Cancelling(r, _)
            | UpdateState::Closing(r) => Some(r.kind),
            _ => None,
        }
    }

    pub fn set_update_chips(&mut self, sockets: Vec<TexId>, chips: Vec<TexId>) {
        self.update_sockets = sockets;
        self.update_chips = chips;
    }

    pub fn update_headline(&self) -> bool {
        matches!(self.update, Some(UpdateState::Available(..)))
    }

    pub fn set_update_legends(&mut self, legends: [(TexId, u32); 3]) {
        self.update_legends = Some(legends);
    }

    fn game_menu_input(&mut self, action: Action) {
        let Some(menu) = self.game_menu else {
            return;
        };
        match menu {
            GameMenu::Pick(role) => match action {
                Action::GbaDown(Btn::Left) | Action::GbaDown(Btn::Right) => {
                    self.last_role = role.other();
                    self.game_menu = Some(GameMenu::Pick(role.other()));
                }
                Action::GbaDown(Btn::Select) => self.switch_hardware(),
                Action::GbaDown(Btn::A) => self.pick_link(role),
                Action::GbaDown(Btn::B) | Action::GameMenu => self.close_game_menu(),
                _ => {}
            },
            GameMenu::Working { .. } => {
                if action == Action::GbaDown(Btn::B) {
                    if self.join_wait.is_some() {
                        return self.close_game_menu();
                    }
                    if let Some(starting) = &mut self.starting {
                        starting.starter.cancel();
                    }
                    if let Some(reload) = &mut self.reload {
                        reload.cancelled = true;
                    }
                }
            }
            GameMenu::Linked { opened: true, .. } => match action {
                Action::GbaDown(Btn::A) => self.end_link_from_menu(),
                Action::GbaDown(Btn::B) | Action::GameMenu => self.close_game_menu(),
                _ => {}
            },
            GameMenu::Linked { .. } => {}
            GameMenu::Failed { .. } => {
                if matches!(
                    action,
                    Action::GbaDown(Btn::A) | Action::GbaDown(Btn::B) | Action::GameMenu
                ) {
                    self.close_game_menu();
                }
            }
            GameMenu::Unplug { .. } => {}
        }
    }

    pub fn start_link(&mut self, starter: LinkStarter, client_id: u16) {
        self.start_link_from(starter, client_id, self.now());
    }

    fn start_link_from(&mut self, starter: LinkStarter, client_id: u16, since: Millis) {
        if self.art_busy() {
            return self.refuse();
        }
        self.radio_down();
        self.stop_romm();
        self.release_radio();
        if let Some(mut old) = self.starting.replace(LinkStarting { starter, client_id }) {
            old.starter.cancel();
        }
        self.game_menu = Some(GameMenu::Working {
            role: LinkRow::from_client_id(client_id),
            step: LinkStep::Radio,
            since,
        });
    }

    fn switch_hardware(&mut self) {
        let Some(stem) = self.seated().map(str::to_string) else {
            return;
        };
        if !self.link_switchable(&stem) {
            return self.refuse();
        }
        let other = self.link_hardware.other();
        self.link_hardware = other;
        self.link_choices.insert(stem, other);
    }

    fn link_switchable(&self, stem: &str) -> bool {
        (self.core == Core::Gpsp || self.seated_family().is_some())
            && self
                .auto_link(stem)
                .is_some_and(|(cart, _)| link_dual(&cart.code, &cart.title))
    }

    fn pick_link(&mut self, role: LinkRow) {
        self.pick_link_for(role, None);
    }

    fn pick_link_for(&mut self, role: LinkRow, join: Option<HostAp>) {
        let Some(stem) = self.seated().map(str::to_string) else {
            return;
        };
        if role == LinkRow::Host {
            eprintln!(
                "slot: invite: host pressed at {:.0} ms",
                crate::boot_time::ms()
            );
        }
        let since = self.working_role(role.client_id()).1;
        // slotPlus 3.3: a Pokémon game links on armGBA, whatever core it plays on.
        if self.seated_family().is_some() && self.link_core.is_none() && self.core != Core::Armgba {
            self.link_core = Some(Core::Armgba);
        }
        let loaded = self.link_loaded.unwrap_or("auto");
        let switching = self.link_core.is_some_and(|c| c != self.core);
        if self.link_core.unwrap_or(self.core) == Core::Mgba {
            let player = role.client_id() as u8;
            if self.link_player == Some(player) && !switching {
                return self.begin_role(role, join, since);
            }
            if self.snapshot.as_ref().is_some_and(|s| !s.resume_trusted()) {
                return self.refuse_join(join);
            }
            self.link_player = Some(player);
            self.link_reload = Some((stem.clone(), loaded));
            self.reload = Some(Reload {
                stem,
                role,
                cancelled: false,
                from: self.link_hardware,
                from_serial: loaded,
                fallback: false,
                join,
            });
            self.game_menu = Some(GameMenu::Working {
                role,
                step: LinkStep::Radio,
                since,
            });
            return;
        }
        let (kind, serial) = self.link_mode(&stem);
        // slotPlus 3.3: armGBA loads with its Separate link on, on the cable or the air.
        let serial = match self.link_core.unwrap_or(self.core) {
            Core::Armgba => armgba_link_serial(kind),
            _ => serial,
        };
        if serial == loaded && !switching {
            return self.begin_role(role, join, since);
        }
        if self.snapshot.as_ref().is_some_and(|s| !s.resume_trusted()) {
            return self.refuse_join(join);
        }
        if switching {
            self.link_player = None;
        }
        self.link_reload = Some((stem.clone(), serial));
        self.reload = Some(Reload {
            stem,
            role,
            cancelled: false,
            from: self.link_hardware.other(),
            from_serial: loaded,
            fallback: false,
            join,
        });
        self.game_menu = Some(GameMenu::Working {
            role,
            step: LinkStep::Radio,
            since,
        });
    }

    fn begin_role(&mut self, role: LinkRow, join: Option<HostAp>, since: Millis) {
        match join {
            Some(ap) => self.start_join(ap, since),
            None => self.start_role(role, since),
        }
    }

    fn refuse_join(&mut self, join: Option<HostAp>) {
        if join.is_some() {
            self.close_game_menu();
        }
        self.refuse();
    }

    fn refuse_seated(&mut self) {
        self.close_game_menu();
        self.pending = None;
        let caught = self.seat();
        let cart = match &mut self.phase {
            Phase::Playing { cart } => Some(std::mem::take(cart)),
            Phase::Doze { cart } => {
                *cart = None;
                None
            }
            _ => None,
        };
        if let Some(cart) = cart {
            self.refuse_out(cart, caught);
        }
    }

    fn close_game_menu(&mut self) {
        self.game_menu = None;
        self.ble_off();
        if self.prejoin.as_ref().is_some_and(|p| p.go_since.is_some()) {
            self.drop_prejoin();
        }
        if let Some(mut starting) = self.starting.take() {
            starting.starter.cancel();
        }
        if !self.link_active() {
            self.radio.ask(RadioJob::Cool);
        }
        let uncollected =
            self.link_reload.is_some() && self.reload.as_ref().is_some_and(|r| !r.fallback);
        if uncollected {
            self.link_reload = None;
            self.reload = None;
        } else if let Some(reload) = &mut self.reload {
            reload.cancelled = true;
        }
    }

    fn working_role(&self, client_id: u16) -> (LinkRow, Millis) {
        match self.game_menu {
            Some(GameMenu::Working { role, since, .. }) => (role, since),
            _ => (LinkRow::from_client_id(client_id), self.now()),
        }
    }

    fn poll_link(&mut self) {
        let Some(mut starting) = self.starting.take() else {
            return;
        };
        match starting.starter.poll() {
            None => self.starting = Some(starting),
            Some(LinkProgress::At(step)) => {
                if let Some(GameMenu::Working { role, since, .. }) = self.game_menu {
                    self.game_menu = Some(GameMenu::Working { role, step, since });
                }
                self.starting = Some(starting);
            }
            Some(LinkProgress::Hosting(ap)) => {
                eprintln!(
                    "slot: invite: host hotspot up at {:.0} ms",
                    crate::boot_time::ms()
                );
                self.learn_game();
                self.session = Some(crate::invite::new_session());
                self.hosted = Some(ap);
                self.advertise();
                if self.hosted.is_some() {
                    eprintln!(
                        "slot: invite: host advert waits for the ROM CRC at {:.0} ms",
                        crate::boot_time::ms()
                    );
                }
                self.starting = Some(starting);
            }
            Some(LinkProgress::Ready(link)) => {
                self.ble_off();
                let (role, worked) = self.working_role(starting.client_id);
                self.game_menu = Some(GameMenu::Linked {
                    role,
                    worked,
                    since: self.now(),
                    opened: false,
                });
                self.begin_link(starting.client_id);
                self.link_transport = Some((starting.client_id, Box::new(link)));
            }
            Some(LinkProgress::Failed(LinkFail::Cancelled)) => {
                self.ble_off();
                self.game_menu = None;
            }
            Some(LinkProgress::Failed(fail)) => {
                self.ble_off();
                let (role, worked) = self.working_role(starting.client_id);
                self.game_menu = Some(GameMenu::Failed {
                    role,
                    fail,
                    worked,
                    since: self.now(),
                });
            }
        }
    }

    /// slotPlus 3.3: the cores a system's carts can play on, in its board's order.
    fn system_core_choices(&self, system: Platform) -> Vec<Core> {
        let mut board = Core::board(system);
        board.dedup();
        let native = self
            .root
            .as_deref()
            .is_some_and(|root| slot_store::pico8::native(root).is_some());
        board.retain(|c| *c != Core::Pico8 || native);
        board
    }

    /// slotPlus 3.3: the core a system's carts play on unless one has its own: its default
    /// from Default Cores, else slotPlus's.
    fn system_core(&self, system: Platform) -> Core {
        let set = self
            .root
            .as_deref()
            .and_then(|root| slot_store::default_core(root, system));
        set.unwrap_or_else(|| match system {
            Platform::Gb | Platform::Gbc if self.state.gb_core.runs(system) => self.state.gb_core,
            other => Core::default_for(other),
        })
    }

    /// slotPlus 3.3: what Default Cores asks: the system and the core, while the prompt is up.
    pub fn default_core_lines(&self) -> Option<[String; 3]> {
        // slotPlus (GKD): the missing-firmware prompt is drawn with the same three lines.
        if let Some(missing) = &self.firmware_prompt {
            return Some([
                format!("This game requires chip BIOS {}", missing.file),
                "in the /BIOS folder, and it is missing.".into(),
                "Switch to Snes9x core?".into(),
            ]);
        }
        let (system, core) = self.default_core_prompt?;
        let name = match system {
            Platform::Gba => "GBA",
            Platform::Gbav => "GBA Video",
            other => other.name(),
        };
        Some([
            tf("Play {name} on {core}?", &[("name", name), ("core", core.text())]),
            t("This changes every cart on that shelf").into(),
            t("and every cart added to it later.").into(),
        ])
    }

    pub fn set_default_core_text(&mut self, lines: [(TexId, u32, u32); 3]) {
        self.default_core_text = Some(lines);
    }

    pub fn set_default_core_legends(&mut self, legends: Vec<(TexId, u32, u32)>) {
        self.default_core_legends = legends;
    }

    /// slotPlus (GKD): the missing-firmware prompt's legends, Cancel and Switch.
    pub fn set_firmware_legends(&mut self, legends: Vec<(TexId, u32, u32)>) {
        self.firmware_legends = legends;
    }

    /// slotPlus (GKD): the game arqSNES refused and the file it wanted, while the prompt is up.
    pub fn firmware_prompt(&self) -> Option<&MissingFirmware> {
        self.firmware_prompt.as_ref()
    }

    /// The player's yes: the cart is set to Snes9x and goes in again, at once if it is
    /// already back on the shelf, else when it lands there.
    fn switch_for_firmware(&mut self) {
        let Some(missing) = self.firmware_prompt.take() else {
            return;
        };
        let Some(root) = self.root.clone() else {
            return;
        };
        match slot_store::write_selected_core(&root, missing.platform, &missing.stem, Core::Snes9x)
        {
            Ok(()) => eprintln!(
                "slot: core: {} plays on snes9x now, for want of {}",
                missing.stem, missing.file
            ),
            Err(e) => {
                eprintln!("slot: core: could not write selected_core.txt: {e}");
                return;
            }
        }
        // Only if the cart it was about is still the one picked.
        let picked = self
            .selected_cart()
            .is_some_and(|c| c.stem == missing.stem && c.platform == missing.platform);
        if !picked {
            return;
        }
        match self.phase {
            Phase::Shelf => self.insert(false),
            _ => self.firmware_relaunch = true,
        }
    }

    /// slotPlus 3.3: one core for a whole system, its carts' own choices given up for it.
    fn set_default_core(&mut self, system: Platform, core: Core) {
        self.default_core_prompt = None;
        let Some(root) = self.root.clone() else {
            return;
        };
        let stems: Vec<String> = self
            .carts()
            .filter(|c| c.platform == system)
            .map(|c| c.stem.clone())
            .collect();
        let stems: Vec<&str> = stems.iter().map(String::as_str).collect();
        match slot_store::write_default_core(&root, system, core, &stems) {
            Ok(()) => eprintln!(
                "slot: core: every {} cart plays on {} now",
                system.dir_name(),
                core.as_str()
            ),
            Err(e) => eprintln!("slot: core: could not write the default core: {e}"),
        }
    }

    fn write_core(&self, core: Core) {
        let (Some(root), Some(cart)) = (
            self.root.clone(),
            self.shelf().carts.get(self.shelf().index),
        ) else {
            return;
        };
        if let Err(e) = slot_store::write_selected_core(&root, cart.platform, &cart.stem, core) {
            eprintln!("slot: core: could not write selected_core.txt: {e}");
        }
    }

    fn begin_power_off(&mut self) {
        self.abandon_server();
        self.close_studio();
        self.release_radio();
        if self.powering_off {
            return;
        }
        if self.link_active() {
            self.end_link();
        }
        self.radio_down();
        self.close_game_menu();
        self.save_guide_spot();
        self.remember_shelf();
        self.powering_off = true;
        self.act_at = self.now() + SHUTDOWN_SHOW_MS;
        self.set_led(LedState::Off);
    }

    pub fn on_battery(&mut self, b: Battery) {
        if b.percent > BATTERY_CRITICAL || self.powering_off {
            return;
        }
        if matches!(b.charge, Charge::Charging | Charge::Full) {
            return;
        }
        self.flush_resume();
        self.begin_power_off();
    }

    fn doze_expired(&self) -> bool {
        if self.link_active() {
            return false;
        }
        let (Phase::Doze { .. }, Some(power)) = (&self.phase, &self.power) else {
            return false;
        };
        let timeout = match self.state.lid_off_min {
            Some(min) => min as Millis * 60_000,
            None => power.timeout().as_millis() as Millis,
        };
        self.now().saturating_sub(self.dozed_at) >= timeout
    }

    pub fn settle_saves(&mut self) {
        self.take_eject_write(true);
        self.state_writer.flush();
        self.shot_writer.flush();
        if let Some(h) = self.pending_save.take() {
            let _ = h.join();
        }
    }

    fn autosave(&mut self) {
        self.autosave_at = self.now() + AUTOSAVE_MS;
        self.state_writer.flush();
        if let Some(h) = self.pending_save.take() {
            let _ = h.join();
        }
        let resume = self.now() >= self.resume_at;
        if resume {
            self.resume_at = self.now() + RESUME_MS;
        }
        let (Some(root), Some(snapshot), Some(cart)) = (&self.root, &self.snapshot, self.seated())
        else {
            return;
        };
        let (state, sav, what) = if resume {
            let Some(state) = snapshot.state() else {
                eprintln!("slot: autosave: the core gave up no state");
                return;
            };
            let (state, sav) = trusted_write(snapshot.as_ref(), state, "autosave");
            (state, sav, "autosave")
        } else {
            match trusted_sav(snapshot.as_ref(), "autosave") {
                Some(sav) => (None, Some(sav), "in-game save"),
                None => return,
            }
        };
        let (root, platform, core, cart) =
            (root.clone(), self.platform, self.core, cart.to_owned());
        let failing = self.card_writes.clone();
        let write = move || {
            let written = persist::flush(
                &root,
                platform,
                core,
                &cart,
                state.as_deref(),
                sav.as_deref(),
            );
            if let Err(e) = &written {
                eprintln!("slot: {what}: {e}");
            }
            failing.wrote(what, &written);
        };
        match std::thread::Builder::new()
            .name("slot-autosave".into())
            .spawn(write)
        {
            Ok(h) => self.pending_save = Some(h),
            Err(e) => eprintln!("slot: autosave: no writer thread: {e}"),
        }
    }

    pub fn flush_resume(&mut self) {
        self.settle_saves();
        self.autosave_at = self.now() + AUTOSAVE_MS;
        self.resume_at = self.now() + RESUME_MS;
        let (Some(root), Some(snapshot), Some(cart)) = (&self.root, &self.snapshot, self.seated())
        else {
            return;
        };
        let Some(state) = snapshot.state() else {
            eprintln!("slot: flush: the core gave up no state");
            return;
        };
        let (state, sav) = trusted_write(snapshot.as_ref(), state, "flush");
        let written = persist::flush(
            root,
            self.platform,
            self.core,
            cart,
            state.as_deref(),
            sav.as_deref(),
        );
        if let Err(e) = &written {
            eprintln!("slot: flush: {e}");
        }
        self.card_writes.wrote("flush", &written);
    }

    fn ring(&self) -> Option<StateRing> {
        let (Some(root), Some(cart)) = (&self.root, self.seated()) else {
            return None;
        };
        Some(StateRing::new(root, self.platform, self.core, cart))
    }

    fn seated(&self) -> Option<&str> {
        match &self.phase {
            Phase::Playing { cart } | Phase::Polaroids { cart } => Some(cart),
            _ => None,
        }
    }

    fn entries(&self) -> Vec<StateEntry> {
        self.ring().and_then(|r| r.list().ok()).unwrap_or_default()
    }

    fn open_polaroids(&mut self) {
        if self.link_active() {
            return self.refuse();
        }
        let entries = self.entries();
        if entries.is_empty() {
            return self.refuse();
        }
        let Phase::Playing { cart } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        let mut p = Polaroids::new(entries);
        p.set_undo(self.undo_label());
        self.polaroids = Some(p);
        self.phase = Phase::Polaroids { cart };
        self.push_hint_faces();
    }

    fn close_polaroids(&mut self) {
        let Phase::Polaroids { cart } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        let row = self.album_row();
        self.shut_guide();
        self.polaroids = None;
        self.shot_viewer = None;
        self.delete_prompt = false;
        self.phase = Phase::Playing { cart };
        if std::mem::take(&mut self.states_from_menu) {
            let hidden = self.in_game_hidden();
            self.in_game_menu = Some(match hidden.contains(&row) {
                true => row.shown(&hidden)[0],
                false => row,
            });
        }
    }

    fn shot_input(&mut self, action: Action) {
        let canvas = self.canvas();
        let Some(mode) = self.shot_viewer.as_ref().map(ShotViewer::mode) else {
            return;
        };
        let pressed = match action {
            Action::Polaroids => return self.close_polaroids(),
            Action::ShelfLeft if mode != ShotMode::Zoomed => Btn::Left,
            Action::ShelfRight if mode != ShotMode::Zoomed => Btn::Right,
            Action::GbaDown(b) => b,
            Action::GbaUp(b) => {
                if let (Some((dx, dy)), Some(v)) = (pan_step(b), &mut self.shot_viewer) {
                    v.pan_hold(dx, dy, false);
                }
                return;
            }
            _ => return,
        };
        if (mode, pressed) == (ShotMode::Full, Btn::X) {
            return self.print_shot();
        }
        let Some(v) = &mut self.shot_viewer else {
            return;
        };
        if mode == ShotMode::Grid && v.selecting() {
            match (pressed, pan_step(pressed)) {
                (_, Some((dx, dy))) => v.grid_move(dx, dy, canvas),
                (Btn::A, _) => v.tick_selected(),
                (Btn::B | Btn::Select, _) => v.toggle_selecting(),
                (Btn::Y, _) if v.ticked_count() > 0 => self.delete_prompt = true,
                (Btn::Y, _) => self.refuse(),
                _ => {}
            }
            return;
        }
        match (mode, pressed, pan_step(pressed)) {
            (ShotMode::Grid, Btn::Select, _) => v.toggle_selecting(),
            (ShotMode::Grid, _, Some((dx, dy))) => v.grid_move(dx, dy, canvas),
            (ShotMode::Grid, Btn::A, _) => v.open(),
            (ShotMode::Grid, Btn::B, _) => self.close_polaroids(),
            (ShotMode::Grid | ShotMode::Full, Btn::Y, _) => {
                self.delete_prompt = v.selected().is_some()
            }
            (ShotMode::Full, Btn::Left, _) => v.step(-1),
            (ShotMode::Full, Btn::Right, _) => v.step(1),
            (ShotMode::Full | ShotMode::Zoomed, Btn::A, _) => v.zoom_in(canvas),
            (ShotMode::Full, Btn::B, _) => v.to_grid(canvas),
            (ShotMode::Zoomed, Btn::B, _) => v.zoom_out(canvas),
            (ShotMode::Zoomed, _, Some((dx, dy))) => {
                v.pan_tap(dx, dy, canvas);
                v.pan_hold(dx, dy, true);
            }
            _ => {}
        }
        if self.shot_viewer.as_ref().map(ShotViewer::mode) != Some(mode) {
            self.held_dir = None;
        }
    }

    fn guide_file(&self) -> Option<PathBuf> {
        let (Some(root), Some(cart)) = (&self.root, self.seated_cart()) else {
            return None;
        };
        slot_store::find_guide(root, cart.platform, &cart.stem)
    }

    fn open_guide(&mut self) {
        if self.link_active() {
            return self.refuse();
        }
        let (Some(root), Some(path)) = (self.root.clone(), self.guide_file()) else {
            self.has_guide = false;
            return self.refuse();
        };
        let lines = match slot_store::read_guide(&path) {
            Ok(lines) => lines,
            Err(e) => {
                eprintln!("slot: guide: {}: {e}", path.display());
                return self.refuse();
            }
        };
        let Phase::Playing { cart } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        self.states_from_menu = self.in_game_menu.take().is_some();
        let spot = slot_store::read_guide_spot(&root, &path);
        let mut guide = Guide::new(lines, spot, self.canvas());
        guide.set_hint_faces(self.guide_hint_faces.clone());
        if let Some((face, title)) = self.guide_help_face {
            guide.set_help_face(face, title);
        }
        self.guide = Some((guide, path));
        self.phase = Phase::Polaroids { cart };
    }

    fn shut_guide(&mut self) {
        self.save_guide_spot();
        self.guide = None;
    }

    fn save_guide_spot(&self) {
        let (Some((guide, path)), Some(root)) = (&self.guide, &self.root) else {
            return;
        };
        if let Err(e) = slot_store::write_guide_spot(root, path, guide.spot()) {
            eprintln!("slot: guide: {}: {e}", path.display());
        }
    }

    fn guide_input(&mut self, action: Action) {
        let canvas = self.canvas();
        if action == Action::Guide {
            return self.close_polaroids();
        }
        let Some((g, _)) = &mut self.guide else {
            return;
        };
        let pressed = match action {
            Action::QuickMenu => return g.toggle_help(),
            Action::GbaDown(b) => b,
            _ => return,
        };
        if g.help() {
            if pressed == Btn::B {
                g.toggle_help();
            }
            return;
        }
        match pressed {
            Btn::Up => g.scroll(-1, canvas),
            Btn::Down => g.scroll(1, canvas),
            Btn::Left => g.pan(-1, canvas),
            Btn::Right => g.pan(1, canvas),
            Btn::L1 => g.page(-1, canvas),
            Btn::R1 => g.page(1, canvas),
            Btn::A => {
                g.zoom_by(1, canvas);
            }
            Btn::B => {
                g.zoom_by(-1, canvas);
            }
            Btn::X => g.toggle_wrap(canvas),
            Btn::Y => self.close_polaroids(),
            _ => {}
        }
    }

    pub fn guide(&self) -> Option<&Guide> {
        self.guide.as_ref().map(|(g, _)| g)
    }

    pub fn set_guide_page_face(&mut self, tex: TexId, view: slot_ui::GuideView) {
        if let Some((g, _)) = &mut self.guide {
            g.set_page_face(tex, view);
        }
    }

    pub fn set_guide_hint_faces(&mut self, faces: Vec<TexId>) {
        self.guide_hint_faces = faces;
    }

    pub fn set_guide_help_face(&mut self, face: (TexId, u32, u32), title: TexId) {
        self.guide_help_face = Some((face, title));
    }

    fn album_row(&self) -> QuickRow {
        if self.guide.is_some() {
            return QuickRow::Guide;
        }
        match self.shot_viewer {
            Some(_) => QuickRow::Screenshots,
            None => QuickRow::States,
        }
    }

    fn open_shots(&mut self) {
        if self.link_active() {
            return self.refuse();
        }
        let removing = self.shot_writer.removing();
        if !self.shot_dir().is_some_and(|s| s.any(&removing)) {
            self.has_shots = false;
            let hidden = self.in_game_hidden();
            if let Some(row) = self.in_game_menu.filter(|r| hidden.contains(r)) {
                self.in_game_menu = Some(row.shown(&hidden)[0]);
            }
            return self.refuse();
        }
        self.shot_opens += 1;
        let Phase::Playing { cart } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        self.in_game_menu = None;
        self.shot_viewer = Some(ShotViewer::new(Vec::new()));
        self.states_from_menu = true;
        self.phase = Phase::Polaroids { cart };
        self.list_shots_later();
        self.push_hint_faces();
    }

    fn delete_shot(&mut self) {
        let canvas = self.canvas();
        let Some(v) = &mut self.shot_viewer else {
            return;
        };
        let gone = match v.selecting() {
            true => v.remove_ticked(canvas),
            false => {
                let one = v.selected().cloned();
                v.remove_selected(canvas);
                one.into_iter().collect()
            }
        };
        let empty = v.is_empty();
        for e in gone {
            self.shot_writer.remove(e.path);
        }
        self.has_shots = !empty;
        if empty {
            self.close_polaroids();
        }
    }

    pub fn shots_to_delete(&self) -> usize {
        match &self.shot_viewer {
            Some(v) if v.selecting() => v.ticked_count(),
            Some(_) => 1,
            None => 0,
        }
    }

    pub fn shot_opens(&self) -> u64 {
        self.shot_opens
    }

    fn load_selected(&mut self) {
        let state = self
            .polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.state.clone());
        let refused = state.map(|state| self.load_file(&state)) == Some(false);
        if !refused {
            self.states_from_menu = false;
            self.close_polaroids();
        }
    }

    fn delete_selected(&mut self) {
        let stamp = self
            .polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.stamp.clone());
        let (Some(stamp), Some(ring)) = (stamp, self.ring()) else {
            return;
        };
        if let Err(e) = ring.remove(&stamp) {
            eprintln!("slot: delete: {e}");
            return;
        }
        if self.undo_targets(&stamp) {
            self.pending = None;
        }
        self.refresh_albums();
        let Some(p) = &mut self.polaroids else {
            return;
        };
        p.remove_selected();
        if p.is_empty() {
            self.close_polaroids();
        }
    }

    fn undo_targets(&self, stamp: &str) -> bool {
        match self.pending.as_ref() {
            Some((PendingUndo::Save { stamp: pending, .. }, _)) => pending == stamp,
            _ => false,
        }
    }

    fn load_newest(&mut self) {
        let Some(newest) = self.entries().first().map(|e| e.state.clone()) else {
            return self.refuse();
        };
        self.load_file(&newest);
    }

    fn reset_game(&mut self) {
        if !self.may_load_state() {
            return self.refuse();
        }
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        let prior = snapshot.state();
        snapshot.reset();
        self.hud.toast(Toast::GameReset, self.now());
        if let Some(prior) = prior {
            self.pending = Some((PendingUndo::Reset { prior }, self.now()));
        }
    }

    fn load_file(&mut self, state: &Path) -> bool {
        if !self.may_load_state() {
            self.refuse();
            return false;
        }
        let Some(snapshot) = &self.snapshot else {
            return false;
        };
        let bytes = match std::fs::read(state) {
            Ok(bytes) => bytes,
            Err(e) => {
                eprintln!("slot: load: {e}");
                return false;
            }
        };
        let prior = snapshot.state();
        snapshot.load(bytes);
        self.hud.toast(Toast::StateLoaded, self.now());
        if let Some(prior) = prior {
            self.pending = Some((PendingUndo::Load { prior }, self.now()));
        }
        true
    }

    pub fn shot_requested(&self) -> bool {
        self.shot_wanted
    }

    /// slotPlus: L3 (the stick pressed in, on a handheld that has one) takes a picture of the
    /// whole screen as drawn, menus and toasts included, into `Screenshots/Slot/`: a tool for
    /// development, wherever the player is.
    pub fn want_dev_shot(&mut self) {
        // The same picture as 3.4's MENU + R2, which took its place.
        self.whole_shot_wanted = true;
    }

    /// slotPlus 3.4: MENU + R2 takes a picture of the whole screen as drawn, menus and
    /// toasts included, into `Screenshots/Slot/`, wherever the player is: for the release
    /// pictures. Not one of a game's screenshots, so the in-game Screenshots row doesn't list it.
    pub fn want_whole_screen_shot(&mut self) {
        self.whole_shot_wanted = true;
    }

    pub fn shot_taken(&mut self, w: u32, h: u32, rgba: Vec<u8>) {
        if std::mem::take(&mut self.whole_shot_wanted) {
            let Some(root) = &self.root else {
                return;
            };
            let ms = self.wall_secs() * 1000 + i64::from(system_subsec_ms());
            let path = root
                .join("Screenshots")
                .join("Slot")
                .join(format!("{}.png", slot_store::shot_stamp(ms)));
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            self.shot_writer.write(crate::shot_writer::Shot { path, w, h, rgba });
            self.hud.toast(Toast::ShotCaptured, self.now());
            return;
        }
        self.shot_wanted = false;
        let Some(shots) = self.shot_dir() else {
            return;
        };
        let mut ms = self.wall_secs() * 1000 + i64::from(system_subsec_ms());
        if let Some(last) = self.last_shot.filter(|&last| ms <= last) {
            ms = last + 1;
        }
        self.shot_writer.write(crate::shot_writer::Shot {
            path: shots.path(&slot_store::shot_stamp(ms)),
            w,
            h,
            rgba,
        });
        self.last_shot = Some(ms);
        self.has_shots = true;
        self.hud.toast(Toast::ShotCaptured, self.now());
    }

    pub fn flush_shots(&self) {
        self.shot_writer.flush();
    }

    fn save_state(&mut self) {
        let (Some(ring), Some(snapshot)) = (self.ring(), &self.snapshot) else {
            return;
        };
        if !snapshot.resume_trusted() {
            eprintln!("slot: save: the core refused the resume it was given, not pushing a state");
            return self.refuse();
        }
        let Some(state) = snapshot.state() else {
            eprintln!("slot: save: the core gave up no state");
            return;
        };
        let thumb = snapshot.thumb().unwrap_or_default();
        let stamp = free_stamp(&stamps_of(&ring), self.wall_secs());
        let evicted = doomed(&ring);
        let pushed = ring.push(&state, &thumb, &stamp);
        self.card_writes.wrote("save state", &pushed);
        if let Err(e) = pushed {
            eprintln!("slot: save: {e}");
            return;
        }
        self.has_states = true;
        self.hud.toast(Toast::StateSaved, self.now());
        self.pending = Some((PendingUndo::Save { stamp, evicted }, self.now()));
    }

    pub fn undo_available(&self, now: Millis) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|(_, at)| now.saturating_sub(*at) <= UNDO_GRACE_MS)
    }

    pub fn undo_label(&self) -> Option<&'static str> {
        if !self.undo_available(self.now()) {
            return None;
        }
        match self.pending.as_ref()?.0 {
            PendingUndo::Save { .. } => Some(t("undo save")),
            PendingUndo::Load { .. } => Some(t("undo load")),
            PendingUndo::Reset { .. } => Some(t("undo reset")),
        }
    }

    pub fn set_legend_faces(&mut self, faces: Vec<TexId>) {
        self.legend_faces = faces;
        self.push_hint_faces();
    }

    pub fn set_undo_face(&mut self, face: Option<TexId>) {
        self.undo_face = face;
        self.push_hint_faces();
    }

    fn push_hint_faces(&mut self) {
        let mut faces = self.legend_faces.clone();
        faces.extend(self.undo_face);
        if let Some(v) = &mut self.shot_viewer {
            v.set_hint_faces(self.shot_hint_faces.clone());
            v.set_tick_face(self.shot_tick_face);
        }
        if let Some(p) = &mut self.polaroids {
            p.set_hint_faces(faces);
        }
    }

    pub fn shot_viewer(&self) -> Option<&ShotViewer> {
        self.shot_viewer.as_ref()
    }

    pub fn set_shot_face(&mut self, face: Option<(TexId, u32, u32)>) {
        if let Some(v) = &mut self.shot_viewer {
            v.set_face(face);
        }
    }

    pub fn set_shot_thumb(&mut self, path: &std::path::Path, face: Option<(TexId, u32, u32)>) {
        if let Some(v) = &mut self.shot_viewer {
            v.set_thumb(path, face);
        }
    }

    pub fn set_shot_count_face(&mut self, face: Option<(TexId, u32)>) {
        if let Some(v) = &mut self.shot_viewer {
            v.set_count_face(face);
        }
    }

    pub fn set_shot_tick_face(&mut self, face: (TexId, u32, u32)) {
        self.shot_tick_face = Some(face);
        self.push_hint_faces();
    }

    pub fn set_delete_shot_text(&mut self, title: (TexId, u32, u32), detail: (TexId, u32, u32)) {
        self.delete_shot_text = Some([title, detail]);
    }

    pub fn delete_shot_lines(&self) -> Option<(String, &'static str)> {
        if !self.delete_prompt || self.shot_viewer.is_none() {
            return None;
        }
        Some(match self.shots_to_delete() {
            1 => (
                t("Delete this screenshot?").to_string(),
                t("It cannot be brought back."),
            ),
            n => (
                tf("Delete {n} screenshots?", &[("n", &n.to_string())]),
                t("They cannot be brought back."),
            ),
        })
    }

    pub fn set_shot_hint_faces(&mut self, faces: Vec<TexId>) {
        self.shot_hint_faces = faces;
        self.push_hint_faces();
    }

    pub fn shot_wants_full(&self) -> Option<&std::path::Path> {
        self.shot_viewer
            .as_ref()
            .filter(|v| v.mode() != ShotMode::Grid)
            .and_then(|v| v.selected())
            .map(|e| e.path.as_path())
    }

    pub fn set_delete_shot_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.delete_shot_faces = faces;
    }

    pub fn set_icon_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_icons(faces);
    }

    pub fn set_toast_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_toasts(faces);
    }

    /// slotPlus 3.4: whether this row wears the blue dot for something waiting.
    pub fn row_alerted(&self, row: QuickRow) -> bool {
        row.alerted(&self.hidden_rows(), self.alert_rows())
    }

    pub fn toast(&self) -> Option<Toast> {
        self.hud.said(self.now())
    }

    pub fn card_alarm(&self) -> bool {
        self.hud.alarmed()
    }

    pub fn alarm_toast(&self) -> Option<Toast> {
        self.hud.alarm_toast()
    }

    pub fn undo(&mut self, now: Millis) {
        if !self.undo_available(now) {
            self.pending = None;
            return;
        }
        if matches!(
            &self.pending,
            Some((PendingUndo::Load { .. } | PendingUndo::Reset { .. }, _))
        ) && !self.may_load_state()
        {
            return self.refuse();
        }
        let Some((what, _)) = self.pending.take() else {
            return;
        };
        match what {
            PendingUndo::Save { stamp, evicted } => self.undo_save(&stamp, evicted),
            PendingUndo::Load { prior } | PendingUndo::Reset { prior } => {
                if let Some(snapshot) = &self.snapshot {
                    snapshot.load(prior);
                }
                self.states_from_menu = false;
            }
        }
        self.refresh_albums();
        self.close_polaroids();
    }

    fn undo_save(&self, stamp: &str, evicted: Option<(String, Vec<u8>, Vec<u8>)>) {
        let Some(ring) = self.ring() else {
            return;
        };
        if let Err(e) = ring.remove(stamp) {
            eprintln!("slot: undo: {e}");
            return;
        }
        let Some((stamp, state, thumb)) = evicted else {
            return;
        };
        if let Err(e) = ring.push(&state, &thumb, &stamp) {
            eprintln!("slot: undo: {e}");
        }
    }

    pub fn polaroid_entries(&self) -> &[StateEntry] {
        match &self.polaroids {
            Some(p) => &p.entries,
            None => &[],
        }
    }

    pub fn set_polaroid_faces(&mut self, faces: Vec<TexId>) {
        if let Some(p) = &mut self.polaroids {
            p.set_faces(faces);
        }
    }

    pub fn polaroid_stamp(&self) -> Option<&str> {
        if let Some(v) = &self.shot_viewer {
            return v.selected().map(|e| e.stamp.as_str());
        }
        self.polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.stamp.as_str())
    }

    pub fn polaroid_title(&self, now: &str) -> String {
        if let Some(v) = &self.shot_viewer {
            return v.title(now, self.state.clock_24h);
        }
        self.polaroids
            .as_ref()
            .map_or_else(String::new, |p| p.title(now, self.state.clock_24h))
    }

    pub fn set_polaroid_title_face(&mut self, face: TexId) {
        if let Some(v) = &mut self.shot_viewer {
            v.set_title_face(Some(face));
        }
        if let Some(p) = &mut self.polaroids {
            p.set_title_face(Some(face));
        }
    }
}

fn system_subsec_ms() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_millis())
}

fn pan_step(b: Btn) -> Option<(i32, i32)> {
    match b {
        Btn::Left => Some((-1, 0)),
        Btn::Right => Some((1, 0)),
        Btn::Up => Some((0, -1)),
        Btn::Down => Some((0, 1)),
        _ => None,
    }
}

fn trusted_write(
    snapshot: &dyn Snapshot,
    state: Vec<u8>,
    verb: &str,
) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    let state = if snapshot.resume_trusted() {
        Some(state)
    } else {
        eprintln!(
            "slot: {verb}: the core refused the resume it was given, not overwriting the saved one"
        );
        None
    };
    (state, trusted_sav(snapshot, verb))
}

fn trusted_sav(snapshot: &dyn Snapshot, verb: &str) -> Option<Vec<u8>> {
    let sav = snapshot.save_ram();
    if snapshot.save_ram_trusted() {
        return sav;
    }
    if sav.is_some() {
        eprintln!(
            "slot: {verb}: the core refused the save ram it was given, not overwriting the saved one"
        );
    }
    None
}

fn up(level: u8, step: u8, max: u8) -> u8 {
    level.saturating_add(step).min(max)
}

/// slotPlus 3.4: the next of a row's values, or the one before, going round; a value not
/// among them starts from the first.
fn step_among<T: Copy + PartialEq>(all: &[T], now: T, right: bool) -> T {
    let at = all.iter().position(|v| *v == now).unwrap_or(0);
    let to = match right {
        true => (at + 1) % all.len(),
        false => (at + all.len() - 1) % all.len(),
    };
    all[to]
}

/// slotPlus 3.4: whether a minute of the day (0 to 1439) falls between bedtime and wake-up,
/// the night running past midnight when bedtime comes later in the day than wake-up.
pub fn in_bedtime(minute: u16, bedtime: u16, wake: u16) -> bool {
    match bedtime.cmp(&wake) {
        std::cmp::Ordering::Greater => minute >= bedtime || minute < wake,
        std::cmp::Ordering::Less => minute >= bedtime && minute < wake,
        std::cmp::Ordering::Equal => false,
    }
}

fn blending_value(blending: Blending) -> QuickValue {
    match blending {
        Blending::Off => QuickValue::Off,
        Blending::Mix => QuickValue::Mix,
        Blending::Ghosting => QuickValue::Ghosting,
    }
}

fn scale_value(scale: Scale) -> QuickValue {
    match scale {
        Scale::SpFrame => QuickValue::SpFrame,
        Scale::Integer => QuickValue::Integer,
        Scale::Fit => QuickValue::Fit,
        Scale::FullScreen => QuickValue::FullScreen,
        Scale::IntegerPlus => QuickValue::IntegerPlus,
    }
}

fn stretch_value(stretch: Stretch) -> QuickValue {
    match stretch {
        Stretch::Classic => QuickValue::Classic,
        Stretch::FullScreen => QuickValue::FullScreen,
    }
}

fn shader_value(shader: Shader) -> QuickValue {
    match shader {
        Shader::Off => QuickValue::Off,
        Shader::Lcd3x => QuickValue::Lcd3x,
        Shader::Grid => QuickValue::Grid,
        Shader::Dot => QuickValue::Dot,
        Shader::Simpletex => QuickValue::Simpletex,
        Shader::Shimmerless => QuickValue::Shimmerless,
        Shader::Transparent => QuickValue::Transparent,
        Shader::Scanlines => QuickValue::Scanlines,
        Shader::Crt => QuickValue::Crt,
        Shader::CurvedCrt => QuickValue::CurvedCrt,
    }
}

fn tint_alpha(tint: WallpaperTint) -> f32 {
    match tint {
        WallpaperTint::Off => 0.0,
        WallpaperTint::Low => 0.25,
        WallpaperTint::Medium => 0.45,
        WallpaperTint::High => 0.65,
    }
}

/// slotPlus 3.1: Fast Forward's one row steps through each speed, then the same with sound:
/// Off, 1.5×, 1.5× Sound, 2×, 2× Sound… Off has no sound.
fn ff_next_with(speed: u8, sound: bool, right: bool) -> (u8, bool) {
    let steps: Vec<(u8, bool)> = FF_SPEEDS
        .iter()
        .flat_map(|&s| match s {
            0 => vec![(0, false)],
            s => vec![(s, false), (s, true)],
        })
        .collect();
    let n = steps.len();
    let at = steps
        .iter()
        .position(|&v| v == (speed, sound && speed > 0))
        .unwrap_or(0);
    steps[if right {
        (at + 1) % n
    } else {
        (at + n - 1) % n
    }]
}

/// slotPlus 3.4.2: the keys that work over every prompt, keyboard and page.
fn is_level_key(action: Action) -> bool {
    matches!(
        action,
        Action::VolumeUp
            | Action::VolumeDown
            | Action::MuteToggle
            | Action::BrightnessUp
            | Action::BrightnessDown
            | Action::BlueLightUp
            | Action::BlueLightDown
    )
}

/// slotPlus 3.4.1: 2026-01-01. A clock behind this can't check RetroShelf's certificate,
/// which is newer: it was reset (a flat battery) or set to the wrong year.
const CERT_CLOCK_FLOOR: i64 = 1_767_225_600;

/// slotPlus 3.4.1: whether the clock can be used to check a server's certificate.
pub(crate) fn clock_trusted(set: bool, utc: i64) -> bool {
    set && utc >= CERT_CLOCK_FLOOR
}

fn clock_screen(utc: i64, state: &SlotState, networked: bool, from_menu: bool) -> Phase {
    Phase::SetClock {
        picker: ClockPicker::new(utc, state.zone, state.clock_24h)
            .with_network_time(networked.then_some(state.network_time)),
        seed: utc - utc.rem_euclid(60),
        from_menu,
    }
}

extern "C" {
    fn tzset();
}

fn tell_libc_the_zone(zone: slot_store::Zone) {
    std::env::set_var("TZ", zone.posix());
    unsafe { tzset() };
}

fn system_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn doomed(ring: &StateRing) -> Option<(String, Vec<u8>, Vec<u8>)> {
    let entries = ring.list().ok()?;
    let oldest = entries.get(RING_MAX - 1)?;
    let (state, thumb) = ring.read(&oldest.stamp).ok()?;
    Some((oldest.stamp.clone(), state, thumb))
}

fn stamps_of(ring: &StateRing) -> Vec<String> {
    ring.list()
        .map(|l| l.into_iter().map(|e| e.stamp).collect())
        .unwrap_or_default()
}

fn free_stamp(taken: &[String], now: i64) -> String {
    let newest = taken.iter().filter_map(|s| parse_stamp(s)).max();
    let mut secs = newest.map_or(now, |n| now.max(n + 1));
    let mut stamp = format_stamp(secs);
    while taken.contains(&stamp) {
        secs += 1;
        stamp = format_stamp(secs);
    }
    stamp
}

const OVERLAY_RESCAN: std::time::Duration = std::time::Duration::from_secs(1);

struct OverlayScan {
    platform: Platform,
    frame: (u32, u32),
    at: std::time::Instant,
    entries: Vec<slot_store::OverlayEntry>,
}

pub fn overlay_slot(platform: Platform) -> usize {
    match platform {
        Platform::Gba | Platform::Gbav => 0,
        Platform::Gb => 1,
        Platform::Gbc => 2,
        Platform::Ws
        | Platform::Lynx
        | Platform::Gg
        | Platform::Ngp
        | Platform::Tg16
        | Platform::Nds
        | Platform::Pm
        | Platform::Nes
        | Platform::Snes
        | Platform::N64
        | Platform::Sms
        | Platform::Md
        | Platform::Sega32x
        | Platform::Pico8 => 3,
        Platform::PdGba | Platform::PdGb | Platform::PdGbc | Platform::PdNds => 3,
    }
}

fn bezel_slot(platform: Platform) -> usize {
    match platform {
        Platform::Gba | Platform::Gbav => 0,
        #[cfg(feature = "nds")]
        Platform::Nds => 0,
        Platform::Gb => 1,
        Platform::Gbc => 2,
        Platform::Ws => 3,
        Platform::Lynx => 4,
        Platform::Gg => 5,
        Platform::Ngp => 6,
        Platform::Tg16 => 7,
        Platform::Nds => 8,
        Platform::Pm => 5,
        // No PICO-8 or NES bezels yet; never asked for.
        Platform::Pico8 | Platform::Nes | Platform::Snes | Platform::N64 | Platform::Sms | Platform::Md | Platform::Sega32x => 5,
        Platform::PdGba => 0,
        Platform::PdGb => 1,
        Platform::PdGbc => 2,
        Platform::PdNds => 8,
    }
}

fn keyed(u: f32, keys: &[(f32, [f32; 3])]) -> [f32; 3] {
    if u <= keys[0].0 {
        return keys[0].1;
    }
    for pair in keys.windows(2) {
        let ((a, va), (b, vb)) = (pair[0], pair[1]);
        if u <= b {
            let k = slot_ui::ease(((u - a) / (b - a)).clamp(0.0, 1.0));
            return [0, 1, 2].map(|i| va[i] + (vb[i] - va[i]) * k);
        }
    }
    keys[keys.len() - 1].1
}

const DS_RISE_END: f32 = 0.26;
const DS_GLIDE_FROM: f32 = 0.33;
const DS_GLIDE_END: f32 = 0.52;
const DS_PUSH_FROM: f32 = 0.60;
const DS_PUSH_END: f32 = 1.0 - DS_CLICK_GAP_S / DS_INSERT_FLY_S;
const DS_RELEASE_FROM: f32 = 0.95;
const DS_LINE_UP: f32 = -180.0;
const DS_OFF_TOP: f32 = -720.0;
const DS_PRESS: f32 = 10.0;
const DS_PRESS_END: f32 = 0.25 / DS_EJECT_FLY_S;
const DS_LATCH_END: f32 = DS_PRESS_END + DS_CLICK_GAP_S / DS_EJECT_FLY_S;
const DS_SPRUNG: f32 = DS_LATCH_END + 0.3 / DS_EJECT_FLY_S;

fn ds_insert_bottom(seat: f32) -> Option<[f32; 3]> {
    (seat < DS_RISE_END).then(|| [(seat / DS_RISE_END).powf(2.2), 1.0, 1.0])
}

fn ds_insert_top(seat: f32) -> Option<[f32; 3]> {
    let span = |a: f32, b: f32| ((seat - a) / (b - a)).clamp(0.0, 1.0);
    if seat < DS_GLIDE_FROM {
        return None;
    }
    if seat < DS_GLIDE_END {
        let k = 1.0 - (1.0 - span(DS_GLIDE_FROM, DS_GLIDE_END)).powi(3);
        let s = 1.1 - 0.05 * k;
        return Some([DS_OFF_TOP + (DS_LINE_UP - DS_OFF_TOP) * k, s, s]);
    }
    if seat < DS_PUSH_FROM {
        return Some([DS_LINE_UP, 1.05, 1.05]);
    }
    if seat < DS_PUSH_END {
        let k = span(DS_PUSH_FROM, DS_PUSH_END).powi(2);
        let s = 1.05 - 0.05 * k;
        return Some([DS_LINE_UP + (DS_PRESS - DS_LINE_UP) * k, s, s]);
    }
    if seat < DS_RELEASE_FROM {
        return Some([DS_PRESS, 1.0, 1.0]);
    }
    let k = 1.0 - (1.0 - span(DS_RELEASE_FROM, 1.0)).powi(2);
    Some([DS_PRESS * (1.0 - k), 1.0, 1.0])
}

fn ds_eject_top(u: f32) -> Option<[f32; 3]> {
    if u >= DS_SPRUNG {
        return None;
    }
    if u < DS_PRESS_END {
        return Some([DS_PRESS * slot_ui::ease(u / DS_PRESS_END), 1.0, 1.0]);
    }
    if u < DS_LATCH_END {
        return Some([DS_PRESS, 1.0, 1.0]);
    }
    let k = (u - DS_LATCH_END) / (DS_SPRUNG - DS_LATCH_END);
    let e = 1.0 - (1.0 - k).powi(3);
    Some([DS_PRESS + (DS_OFF_TOP - DS_PRESS) * e, 1.0, 1.0])
}

fn ds_eject_bottom(u: f32) -> Option<[f32; 3]> {
    (u >= 0.68).then(|| {
        if u < 0.88 {
            let k = 1.0 - (1.0 - (u - 0.68) / 0.2).powi(3);
            return [1.0 - k, 1.0, 1.0];
        }
        keyed(
            u,
            &[
                (0.88, [0.0, 1.0, 1.0]),
                (0.92, [0.0, 1.02, 0.97]),
                (0.96, [0.016, 1.0, 1.0]),
                (1.0, [0.0, 1.0, 1.0]),
            ],
        )
    })
}

/// slotPlus 3.3: what armGBA loads with for a link: its Separate link, on the cable or the
/// Wireless Adapter (`core::apply_core_options`).
fn armgba_link_serial(kind: LinkKind) -> &'static str {
    match kind {
        LinkKind::Cable => "armgba_cable",
        LinkKind::Wireless => "armgba_wireless",
    }
}

fn bios_of(bios: &[(Core, u32)], core: Core) -> u32 {
    bios.iter()
        .find(|(c, _)| *c == core)
        .map_or(0, |(_, crc)| *crc)
}

/// slotPlus 3.3: the gap between the Delete hint and the clock, or the slot's mouth.
const DELETE_GAP: f32 = 12.0;

/// slotPlus 3.3: a cart X is held on to delete shakes, a little at first and harder and
/// faster as the three seconds run out: its sideways and up-down shift in pixels, and its
/// turn in degrees, `t` from 0 to 1 through the hold.
fn delete_shake(t: f32, now: Millis) -> (f32, f32, f32) {
    let t = t.clamp(0.0, 1.0);
    let s = now as f32 / 1000.0;
    let amp = 0.6 + 4.4 * t * t;
    let rate = 18.0 + 30.0 * t;
    let dx = amp * (s * rate).sin();
    let dy = 0.4 * amp * (s * rate * 1.37 + 1.1).sin();
    let turn = 1.6 * t * t * (s * rate * 0.83 + 0.4).sin();
    (dx, dy, turn)
}

/// slotPlus 3.3: a cart falling apart into pixels, `t` from 0 to 1: its picture cut into
/// small squares that come loose from the top down, each drifting off sideways, falling,
/// shrinking and fading.
fn crumble(layers: &[Draw], rect: [f32; 4], t: f32) -> Vec<Draw> {
    let [rx, ry, rw, rh] = rect;
    let cols = (rw / CRUMBLE_CELL).ceil().max(1.0) as usize;
    let rows = (rh / CRUMBLE_CELL).ceil().max(1.0) as usize;
    let mut out = Vec::new();
    for row in 0..rows {
        for col in 0..cols {
            let h = |k: u32| {
                let n = (col as u32).wrapping_mul(73_856_093)
                    ^ (row as u32).wrapping_mul(19_349_663)
                    ^ k.wrapping_mul(83_492_791);
                (n.wrapping_mul(2_654_435_761) >> 8) as f32 / (1u32 << 24) as f32
            };
            let delay = 0.45 * row as f32 / rows as f32 + 0.2 * h(1);
            let go = ((t - delay) / 0.35).clamp(0.0, 1.0);
            if go >= 1.0 {
                continue;
            }
            let cell = [
                rx + col as f32 * CRUMBLE_CELL,
                ry + row as f32 * CRUMBLE_CELL,
                CRUMBLE_CELL.min(rx + rw - (rx + col as f32 * CRUMBLE_CELL)),
                CRUMBLE_CELL.min(ry + rh - (ry + row as f32 * CRUMBLE_CELL)),
            ];
            let dx = (h(2) - 0.5) * 70.0 * go;
            let dy = (-12.0 * h(3) + 90.0 * go) * go;
            let shrink = 1.0 - 0.6 * go;
            let fade = 1.0 - go;
            for layer in layers {
                let (lx, ly, lw, lh, tex, alpha, uv) = match *layer {
                    Draw::Tex {
                        x,
                        y,
                        w,
                        h,
                        tex,
                        alpha,
                    } => (x, y, w, h, tex, alpha, [0.0, 0.0, 1.0, 1.0]),
                    Draw::Part {
                        x,
                        y,
                        w,
                        h,
                        tex,
                        alpha,
                        uv,
                    } => (x, y, w, h, tex, alpha, uv),
                    _ => continue,
                };
                let x0 = cell[0].max(lx);
                let y0 = cell[1].max(ly);
                let x1 = (cell[0] + cell[2]).min(lx + lw);
                let y1 = (cell[1] + cell[3]).min(ly + lh);
                if x1 <= x0 || y1 <= y0 || lw <= 0.0 || lh <= 0.0 {
                    continue;
                }
                let (w, h) = (x1 - x0, y1 - y0);
                let sub = [
                    uv[0] + uv[2] * (x0 - lx) / lw,
                    uv[1] + uv[3] * (y0 - ly) / lh,
                    uv[2] * w / lw,
                    uv[3] * h / lh,
                ];
                out.push(Draw::Part {
                    x: x0 + dx + w * (1.0 - shrink) / 2.0,
                    y: y0 + dy + h * (1.0 - shrink) / 2.0,
                    w: w * shrink,
                    h: h * shrink,
                    tex,
                    alpha: alpha * fade,
                    uv: sub,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod clock_tests {
    use super::clock_trusted;

    #[test]
    fn a_clock_reset_to_1970_is_not_trusted_even_once_set() {
        assert!(clock_trusted(true, 1_794_798_000));
        assert!(!clock_trusted(false, 1_794_798_000));
        assert!(!clock_trusted(true, 86_400));
    }
}
