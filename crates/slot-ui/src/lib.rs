mod art;
pub use art::{cover, cover_bytes, decode_png_bytes};
mod bitmaps;
mod help;
pub use bitmaps::{bsx_adapter_scaled, face_scale, set_face_scale, x32_adapter_scaled};
pub use bitmaps::{
    bsx_adapter, x32_adapter, BSX_H, BSX_W, X32A_HEAD_FOOT, X32A_H, X32A_W,
    bespoke_slot, disk_drive_slot, bespoke_slot_light, link_port, link_port_light, slot_back, slot_back_light,
    slot_front, slot_front_light, slot_plugged, slot_plugged_light, Mould, SLOT_H, SLOT_W,
};
mod backdrop;
mod barcode;
mod battery;
mod board;
#[cfg(feature = "nds")]
mod box_screen;
mod cart;
mod checkbox;
mod clock;
mod draw;
mod edit_text;
mod footer;
mod guide;
pub mod house_label;
mod hud;
pub mod hue;
pub mod lang;
mod icon;
mod keyboard;
pub mod liner;
mod link_art;
pub mod loading_box;
mod network_menu;
pub mod palette;
pub mod pico8;
mod plate;
mod polaroids;
mod power_menu;
mod quick_menu;
mod rebuild;
mod receipt;
pub mod printout;
pub mod readable;
mod refusal;
mod shelf;
pub mod shapes;
mod shell;
mod shot_viewer;
mod silhouette;
mod slot_chrome;
mod solder;
pub use solder::solder_sparks;
pub mod shelf_picker;
#[cfg(feature = "nds")]
pub use box_screen::BoxScreen;
pub mod hand;
mod sticker;
pub mod shelf_life;
pub mod sticker_curl;
pub mod text;
mod toast;

pub use art::decode as decode_png;
pub use backdrop::{
    bezel_face, blur_background, blur_background_at, bundled_game_bezel_face,
    bundled_game_bezel_face_in, bundled_game_bezels, default_background, default_background_at,
    default_game_bezel_face, draw_backdrop, draw_ground, game_bezel_face, has_default_game_bezel,
    reference_ground_covers, wallpaper_face, BezelArt, DS_LITE_BEZEL,
    SLOT_BLUR_WALLPAPER_PNG, SLOT_WALLPAPER_PNG,
};
pub use barcode::{code39, CODE39_NARROW, CODE39_WIDE};
pub use battery::{draw_gauge, Gauge, BOLT_PX, GAUGE_H, GAUGE_W, WALL};
#[cfg(feature = "nds")]
pub use bitmaps::{
    ds_slot_back, ds_slot_back_light, ds_slot_front, ds_slot_front_light, DS_CART_H, DS_CART_W,
    DS_MOUTH_W,
};
pub use board::{lid_lifted, opens_in_place, 
    bare_board_face, basedos_cart_face, baseos_cart_face, board_at, board_face, board_from, board_from_shaped,
    board_in, board_x, board_zoom, chip_face, chip_face_text, chip_shadow_face, gb_chip_face,
    gb_socket_face, grown, hold_chip_at, hold_socket_at, lid_at,
    lid_from, lid_from_shaped, lift_of, lynx_back_face, hucard_back_face, disk_back_face, shows_board_alone, named_socket_face, on_board, padded, rom_marking, rom_marking_face, seats,
    named_chip_face, seats_for, seats_for_cart, PACK_SEATS, PICO8_SEATS,
    shelf_cart, shelf_cart_at, shelf_cart_shaped, slide_of, socket_face, socket_face_text,
    update_cart_face, Placed, Seats, BOARD_H, BOARD_W, BOARD_Y, CHIP_H, CHIP_TIP, CHIP_U, CHIP_V,
    CHIP_W, FINGERS, FINGER_H, FINGER_Y, GBA_SEATS, HOLD_NAMES, HOP_LIFT, LID_TURN, ROM_H, ROM_W, ROM_X, ROM_Y,
    WS_ROM_H, WS_ROM_W, WS_ROM_X, WS_ROM_Y, PM_ROM_H, PM_ROM_W, PM_ROM_X, PM_ROM_Y, GG_ROM_H, GG_ROM_W, GG_ROM_X, GG_ROM_Y, NGP_ROM_H, NGP_ROM_W, NGP_ROM_X, NGP_ROM_Y, NDS_ROM_H, NDS_ROM_W, NDS_ROM_X, NDS_ROM_Y,
    SHADOW_H, SHADOW_W, SLIDE_SHARE, SLIDE_UP, SOCKET_H, SOCKET_U, SOCKET_V, SOCKET_W, TURN_PAD,
};
pub use cart::{
    bare_face, cart_back_shell, cart_backing, cart_box, cart_face, cart_face_with, cart_interior, cart_shadow, clean_label,
    folder_gb_shell, gb_cart_shadow, gb_shell_of, is_clear, label_colour, label_panel, label_size,
    label_tags, label_text, neutral_shell, seated_box, shelf_shape, shows_interior, text_label, CartFace, CART_H, CART_W,
    GBC_LABEL_H, GBC_LABEL_W, GBC_LABEL_X, GBC_LABEL_Y, GB_CART_H, GB_CART_W, GB_LABEL_H,
    GB_LABEL_W, GB_LABEL_X, GB_LABEL_Y, LABEL_H, LABEL_W, LABEL_WELL, LABEL_X, LABEL_Y,
    hand_reveal, writes_by_hand, HandReveal,
};
// slotPlus 3.3.
pub use cart::{pico8_label, PICO8_LABEL_H, PICO8_LABEL_W, PICO8_LABEL_X, PICO8_LABEL_Y};
pub use board::{FC_ROM_H, FC_ROM_W, FC_ROM_X, FC_ROM_Y, NES_ROM_H, NES_ROM_W, NES_ROM_X, NES_ROM_Y};
pub use art::png_size;
pub use cart::{label_fits, shape_choices};
pub use cart::{is_cassette, mould_filled, mould_top, seated_lift, DISK_CARD_H, FC_CASSETTE_H, DISK_LABEL_H, DISK_LABEL_W, DISK_LABEL_X, DISK_LABEL_Y};
pub use cart::{FC_LABEL_H, FC_LABEL_W, FC_LABEL_X, FC_LABEL_Y};
pub use board::{TENGEN_ROM_X, TENGEN_ROM_Y};
pub use art::near_shape;
pub use cart::{is_bandai, is_bandai_tall, is_camerica, is_tengen};
pub use shapes::{ribs_in_scan, squeezed_scan};
pub use cart::{CAMERICA_LABEL_H, CAMERICA_LABEL_W, CAMERICA_LABEL_X, CAMERICA_LABEL_Y};
pub use cart::{FC_TALL_LABEL_H, FC_TALL_LABEL_W, FC_TALL_LABEL_X, FC_TALL_LABEL_Y};
pub use cart::{TENGEN_LABEL_H, TENGEN_LABEL_W, TENGEN_LABEL_X, TENGEN_LABEL_Y};
pub use cart::{NES_LABEL_H, NES_LABEL_W, NES_LABEL_X, NES_LABEL_Y};
pub use cart::{SNES_LABEL_H, SNES_LABEL_W, SNES_LABEL_X, SNES_LABEL_Y};
pub use cart::{SFC_LABEL_H, SFC_LABEL_W, SFC_LABEL_X, SFC_LABEL_Y};
pub use cart::{N64_LABEL_H, N64_LABEL_W, N64_LABEL_X, N64_LABEL_Y};
pub use cart::{SMSCARD_LABEL_H, SMSCARD_LABEL_W, SMSCARD_LABEL_X, SMSCARD_LABEL_Y};
pub use cart::{SMS_LABEL_H, SMS_LABEL_W, SMS_LABEL_X, SMS_LABEL_Y};
pub use cart::{MD_LABEL_H, MD_LABEL_W, MD_LABEL_X, MD_LABEL_Y};
pub use cart::{MDJ_LABEL_H, MDJ_LABEL_W, MDJ_LABEL_X, MDJ_LABEL_Y};
pub use cart::{X32_LABEL_H, X32_LABEL_W, X32_LABEL_X, X32_LABEL_Y};
pub use cart::{PACK_H, PACK_LABEL_H, PACK_LABEL_W, PACK_LABEL_X, PACK_LABEL_Y};
pub use board::{SNES_ROM_H, SNES_ROM_W, SNES_ROM_X, SNES_ROM_Y, SNES_SEATS};
pub use board::{N64_ROM_H, N64_ROM_W, N64_ROM_X, N64_ROM_Y};
pub use board::{SMSCARD_SEATS, SMS_ROM_H, SMS_ROM_W, SMS_ROM_X, SMS_ROM_Y, SMS_SEATS};
pub use board::{MD_ROM_H, MD_ROM_W, MD_ROM_X, MD_ROM_Y};
pub use board::{X32_ROM_H, X32_ROM_W, X32_ROM_X, X32_ROM_Y};
pub use cart::{
    gg_label_panel, inserts_turned, label_art, label_on_card, GG_CART_H, GG_CART_W, GG_LABEL_H, GG_LABEL_W, GG_LABEL_X, GG_LABEL_Y,
};
pub use cart::{
    cart_art_size, label_well, lynx_label_panel, mould_backing, mould_for, mould_label_rect,
    mould_of, mould_shadow, platform_art_size, platform_label_well, ws_label_panel, LYNX_CART_H,
    LYNX_CART_W, LYNX_LABEL_H, LYNX_LABEL_W, LYNX_LABEL_X, LYNX_LABEL_Y, PM_CART_H, PM_CART_W, PM_LABEL_H, PM_LABEL_W, PM_LABEL_X,
    PM_LABEL_Y, WS_CART_H, WS_CART_W,
    WS_LABEL_H, WS_LABEL_W, WS_LABEL_X, WS_LABEL_Y,
};
pub use cart::{
    nds_label_panel, NDS_CART_H, NDS_CART_W, NDS_LABEL_H, NDS_LABEL_W, NDS_LABEL_X, NDS_LABEL_Y,
    NDS_SEATED_W,
};
pub use cart::{
    ngp_label_panel, NGP_CART_H, NGP_CART_W, NGP_LABEL_H, NGP_LABEL_W, NGP_LABEL_X, NGP_LABEL_Y,
};
pub use cart::{
    tg16_label_panel, TG16_CART_H, TG16_CART_W, TG16_LABEL_H, TG16_LABEL_W, TG16_LABEL_X,
    TG16_LABEL_Y,
};
#[cfg(feature = "nds")]
pub use cart::{DS_LABEL_H, DS_LABEL_W, DS_LABEL_X, DS_LABEL_Y};
pub use checkbox::count_badge_face;
pub use clock::{
    clock_label, date_time_text, hhmm, time_text, ClockFaceSet, ClockFaces, ClockPicker, ClockRow,
    ClockScreen, Part,
};
pub use draw::{Canvas, Draw, TexId, OUT_H, OUT_W};
pub use edit_text::{heading_text_face, stack_name_face};
pub use footer::{
    draw_corners, draw_footer, draw_footer_sync, draw_kid_icon, draw_wifi_icon, footer_y,
    sync_icon_face, trophy_spot, Printed, SyncIndicator, FOOTER_MARGIN, FOOTER_Y, KID_ICON_PX,
    SYNC_PX, TROPHY_PX,
    kid_icon_by_clock,
};
pub use guide::{
    cell, fitting_zoom, guide_help_face, mono_font, page_box, Guide, GuideGlyphs, GuideView,
    GUIDE_COLUMNS, GUIDE_HELP_HINT, GUIDE_HELP_TITLE, GUIDE_HINTS, GUIDE_ZOOMS, PAN_COLS,
};
pub use hud::{
    badge_at, ff_badge, footer_ink, FfState, Hud, HudKind, LinkBadge, Millis, ALARM_BAND_H,
    HUD_ICON_PX, HUD_INK, HUD_MS, LINK_HOST_INK, LINK_JOIN_INK, PLATE_H,
};
pub use icon::{
    achievement_icon_face, badge_face, heart_face, pokedaisy_sticker_face, icon_box, icon_face, ra_trophy_face, warm_fonts,
    Badge, Icon,
};
pub use keyboard::{
    draw_keyboard, draw_keyboard_legends, key_rect, keyboard_cap_faces, keyboard_faces, keyboard_faces_on,
    keyboard_help_columns, keyboard_help_face, keyboard_text_face, Cap, KeyTex, Keyboard,
    KeyboardFaces, KeyboardTex, Layout, Shortcut, Special, Typed, KEYBOARD_HELP_TITLE,
};
pub use link_art::{
    link_art, LinkArt, ADAPTER_BASE_X, ADAPTER_BASE_Y, ADAPTER_H, ADAPTER_W, ARCS, ARROW_H,
    ARROW_LEFT_X, ARROW_RIGHT_X, ARROW_W, ARROW_Y, CLICKS_H, CLICKS_W, CLICKS_X, CLICKS_Y, PLUG_H,
    PLUG_TIP_X, PLUG_W, PORT_H, PORT_W, PORT_Y,
};
pub use network_menu::{
    bars_rect, lock_rect, net_bars_face, net_lock_face, net_row_top, net_window, pair_face,
    pair_text_width, wifi_face, NetFace, NetIcons, NetLine, NetworkList, PairScreen, PairSlot,
    PAIR_QR,
};
pub use plate::{
    arrows_hint_coloured, arrows_hint_face, arrows_hint_width, cap_width, hint_coloured, hint_face,
    hint_quad, hint_row, hint_width, pad_hint_face, pad_hint_width, tick_cap_face, title_face,
    title_line_face, title_line_keeping_end, word_face, word_ink, word_width, Hint, UndoFace,
    ARROW_GAP, CAP, CAP_GAP, HINT_EDGE, HINT_GAP, HINT_H, TITLE_H, TITLE_LINE_H, TITLE_W,
};
pub use polaroids::{
    draw_album_chrome, photo_face, AlbumChrome, PhotoFace, Polaroids, DOT, LEGEND, PHOTO_H, PHOTO_W,
};
pub use power_menu::{heading_face, menu_detail_face, menu_face, PowerChoice, MENU_PAD};
pub use quick_menu::{
    add_legend, clock_legend_faces, core_button_legends, delete_legends, draw_menu_ground, MenuGround,
    fetch_choice_legends, fetch_legends, fetch_skip_legend, link_button_legends, picking_legend_faces,
    pick_legend_faces, swap_legend_faces, daisy_legend_faces,
    pm_button_label_faces, print_stop_legend, ra_refresh_legend,
    prompt_legends, quick_description_face, quick_label_face, quick_legend_faces,
    quick_new_dot_face, quick_pointer_face, quick_row_top, quick_row_top_at, quick_scroll, quick_value_face, quick_value_face_of, PLUS_INK,
    quick_warning_value_face, quick_window, repair_legends, studio_legend, update_legends,
    visible_rows, ws_turbo_label_faces, QuickMenu, QuickMenuFaces, QuickRow, QuickScroll, QuickValue,
    StudioGlyph, QUICK_EDGE, QUICK_LABEL_X, QUICK_PITCH, QUICK_VISIBLE, WS_TURBO_LABELS,
    quick_placeholder_face, small_prompt_legends,
};
pub use rebuild::{headline_face, rebuild_count_face, rebuild_title_face, RebuildScreen};
pub use receipt::{receipt_blank, receipt_face, ReceiptText};
pub use refusal::Refusal;
pub use shelf::{
    box_size, foot_y, repeat_gap, rest_y, set_shelf_zoom, shelf_boost, shelf_zoom, zoom_of, turn_about, Shelf, HEART_INK,
    HEART_SCALE,
    REPEAT_DELAY_MS,
};
pub use shell::{
    gb_plastics, gb_table_shells, gba_plastics, gba_shell_for,
    default_shell, CAMERICA_GOLD_SHELL, CAMERICA_SILVER_SHELL, indexed_shell, lookup_order_is_exact_then_family_then_default, shell_for, shell_presets, table_keys, Finish,
    Shell, DEFAULT_SHELL, DMG_SHELL, DUAL_MODE_SHELL, FAMICOM_MINI_SHELL, GB_CLEAR_SHELL, GG_SHELL,
    LYNX_SHELL, NGP_SHELL, TG16_SHELL, WS_SHELL,
};
pub use shot_viewer::{
    grid_cell, grid_rows_shown, thumbnail, ShotMode, ShotViewer, GRID_COLS, GRID_GAP, MAX_ZOOM,
    PAN_KEY, PAN_TAP, SHOT_HINTS,
};
pub use silhouette::{gb_silhouette, silhouette, GbShell};
pub use slot_chrome::{
    band_y, draw_docked, draw_docked_front, draw_docked_in, Dock, DOCK_SEATED, draw_empty_slot, draw_plugged_slot, draw_power_light, draw_power_light_at, MD_LIGHT, draw_disk_drive, draw_drive_lamp, DRIVE_LAMP, NES_LIGHT, draw_slot_back, draw_slot_front, draw_slot_title,
    ease, edge, housing, opening, recess, seated_rect, slot_name_y, SlotChrome, ALERT_PX, LIP_H,
    MOUTH_H, MOUTH_W,
};
pub use sticker::{
    draw_sticker, draw_sticker_credits, ds_head_rows, ds_sticker_face, ds_sticker_lines, head_rows,
    sticker_face, sticker_lines, sticker_rect, sticker_rect_sized, StickerFields, COPYRIGHT,
    CREDITS, DC, DS_CREDITS, DS_STICKER_H, DS_STICKER_W, HOME, ORIGIN, SLOTPLUS_CREDITS, STICKER_H,
    STICKER_W,
};
pub use toast::{toast_box, toast_face, toast_face_text, toast_rect, Toast, DS_LAYOUTS};
