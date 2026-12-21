<div align="center">

<img src=".github/resources/banner.png" width="100%" alt="slot.+ Ultra: everything Slot does for the Game Boy family, and nine more shelves, each with its own cart. Beside Slot's Game Boy Advance, Game Boy Color and Game Boy carts, a shelf of carts for the WonderSwan, Atari Lynx, Pokémon mini, Game Gear, NeoGeo Pocket, TurboGrafx-16, Nintendo DS, PokeDaisy and PICO-8. Below, the major extras: optional Shelf Life (shrink wrap, dust and wear), every cart opens to its board with your play time on a sticker, RetroAchievements with progress on the cart and the set on the Game Boy Printer (DS achievements are in development), play on your TV over HDMI, see-through Game Boy pixels, and a bespoke slot for each shelf. Also save backups, romhack patches, Kid Mode with play time, DS screen layouts and stylus, RomM and Gamebit, and armGBA for the Game Boy family. Rather just play? slotPlus Core has the same shelves, set up for you.">

</div>

---

# New in 3.4: The Pickle

Swap games without the shelf, a cart for audiobooks, and DS games on PokeDaisy. Full notes are in the [3.4 release](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.4).

- **The cart switcher.** Double-tap MENU in a game, or pick Swap Cart in the in-game menu, to jump to another recent game without going back to the shelf.
- **Book-On, for audiobooks.** Put books in `Audiobooks/` and an amber cart joins Play-On, with chapters, speed and skip, and it remembers your place. Yan-chan reads along.
- **DS games on PokeDaisy.** DS Pokémon games join the PokeDaisy shelf on PokeDaisy's own DS core, with its enhanced single-screen play. On that shelf, Add Game to PokeDaisy moves or copies a supported game over from your other shelves.
- **DS achievements and RetroShelf.** DS games earn RetroAchievements (Ultra), with Easy Read for the list (Y). Online → [RetroShelf](https://www.retroshelf.org) sends what you play, and for how long, to your RetroShelf account.
- **Rename & Delete and a game's own screen** (Ultra). Tap X on a cart to rename it, hold X to delete it. Hold SELECT on the in-game Screen page to give one game its own settings.
- **Kid Mode bedtime.** A volume limit, and a bedtime and wake-up: at bedtime the game saves and ejects.
- **With BaseOS 1.6:** Match Refresh Rate runs the screen at each game's own speed, and rumble comes in Low, Medium and High.
- **And more:** Español (System → Language), Mono Sound, Super Game Boy borders on a TV, LCD3x and Fill for PICO-8, smoother DS sound, and safer updates with a notice when one is out.

<img width="1600" height="900" alt="slotplus-3 4-release" src="https://github.com/user-attachments/assets/ccf5436c-af63-4b72-83c5-58d932b14799" />
  
# Last time, 3.3: More to Play

New shelves, a new core, new ways to play. Full notes are in the [3.3 release](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.3).

- **A PICO-8 shelf.** Put `.p8` and `.p8.png` carts in `Games/PICO8/` and they play on fake-08, each a fantasy cartridge with its own label, name and author.
- **Own PICO-8?** Put your retail version files (`pico8_64` and `pico8.dat` from PICO-8's Raspberry Pi download) in `Bios/` and Splore leads the shelf to find new carts, and any cart can play on PICO-8 itself. [More on PICO-8](SYSTEMS.md#pico-8)
- **armGBA, a third core** for the Game Boy Advance, Game Boy and Game Boy Color: about one and a half times as fast as mGBA, with the same saves (not states). START on a cart opens its board, and A solders the chip in, with sparks and a sizzle.
- **Trade between versions** (experimental). Any two Pokémon games of a generation link over Wi-Fi: Red with Blue, Gold with Crystal, Ruby with Sapphire, FireRed with Emerald. Each handheld plays its own game and save. [How to link](LINKING.md)
- **Default Cores and the shelf picker** (Ultra). Settings → Play → Default Cores sets the core for a whole system. SELECT + L1 or R1 lists every shelf with games, and A goes straight there.
- **Pick for Me:** can't decide? SELECT + Y spins the shelf like a slot machine's reel and lands on a game picked at random, one you've never played first.
- **Super Game Boy colours.** Pick Super Game Boy in the Game Boy's Palette row, and games made for it play in the colours they chose, screen by screen. (Only available on mgba core)
- **The DS at full speed.** DSperate 4.4.2, tuned for the RG SP: Mario Kart DS and Pokémon Black 2 run at full speed, and games start in about a second.
- **And more:** your achievements from inside a game and sets fetched for games that arrive (Ultra), colour correction and shaders on the PokeDaisy shelf, Play-On's shoulder buttons with the lid shut and songs listed by title, and pages that scroll.

# Coming Soon

<img src=".github/resources/roadmap.jpg" width="100%" alt="The slotPlus 3 roadmap. Out now: 3.0, The Cart Remembers; 3.1, Play or Tinker; 3.2, Shelf Life, Part Two; 3.3, More to Play. Up next, 3.4: an upgraded shelf picker, swapping carts from a game, delete and rename, a game's own screen settings, Kid Mode limits, DS GBA slot and achievements, DS on the PokeDaisy shelf, audiobooks, Super Game Boy borders on a TV, mono sound and safer updates. Further out, 3.5 and beyond, fades off the edge">

# What is slotPlus?

A modified Slot. Alongside Slot's Game Boy Advance, Game Boy and Game Boy Color, it plays more handhelds, each on its own shelf with its own cart, and it can play on a TV over HDMI.

**See it in action, and find installing steps and what each system adds, at [nelynes.github.io/slotPlus](https://nelynes.github.io/slotPlus/).**

## Which edition?

Both editions play every system, and a system only gets a shelf when it has games on the card. Pick by how much you want to set up, from the [releases page](https://github.com/nelynes/slotPlus/releases):

- **`slot-core.zip`, slotPlus Core:** for putting games on the card and playing. A gift, a child's handheld, or anyone who'd rather not open a menu. Each system comes set up, most options are a plain On or Off, and there are no accounts to sign in to. No RetroAchievements, RomM, Gamebit, in-game save-state menu or screenshots menu.
- **`slot-plusultra.zip`, slotPlus Ultra:** for tinkerers. Every option: RetroAchievements, RomM and Gamebit, save states with undo, screenshots, guides, and shaders, overlays and bezels for every system.

Switch between them any time from Settings → Online → Check for Updates, or by swapping the `System` folder. Your games and saves stay. The [settings guide](SETTINGS.md#which-edition-is-for-you) compares them in full.

| System | Put games in | Files | Core | BIOS |
|---|---|---|---|---|
| WonderSwan / Color | `Games/WS/` | `.ws` `.wsc` | Beetle WonderSwan (Cygne) | Not needed |
| Atari Lynx | `Games/Lynx/` | `.lnx` `.lyx` | Beetle Lynx | `lynxboot.img` in `BIOS/` |
| Pokémon mini | `Games/PokeMini/` | `.min` | PokeMini | Not needed |
| Sega Game Gear | `Games/GG/` | `.gg` | Gearsystem | Not needed |
| NeoGeo Pocket / Color | `Games/NGP/` | `.ngp` `.ngc` `.ngpc` | Beetle NeoPop | Not needed |
| TurboGrafx-16 / TurboExpress | `Games/TG16/` | `.pce` (HuCards) | Beetle PCE Fast | Not needed |
| Nintendo DS | `Games/NDS/` | `.nds` | DSperate | Not needed |
| PokeDaisy (Pokémon games for GBA, GB, GBC) | `Games/PokeDaisy/` | `.gba` `.gb` `.gbc` | PokeDaisy | Not needed |
| PICO-8 | `Games/PICO8/` | `.p8` `.p8.png` | fake-08, or PICO-8 itself | Not needed; your own PICO-8 in `Bios/` for Splore |

> [!IMPORTANT]
> Atari Lynx games need `lynxboot.img`, the Lynx boot ROM. It is **not included**. Put your own copy in `BIOS/`.

**Installing:** for a fresh install, unzip and copy everything onto the Slot card. To upgrade, unzip and replace the `System` folder on your card with the new one, or use Settings → Online → Check for Updates. Your games, saves and settings stay put.

- **Folders:** each system's folders under `Games`, `Labels`, `Saves`, `States` and `Bezels` are created for you on first boot.
- **Carts:** each system has its own cart, drawn in Slot's look. WonderSwan games get a black cart, WonderSwan Color games a frosted clear one, and a HuCard turns over to go into the slot contacts first.
- **RetroAchievements** (Ultra): Game Boy, Game Boy Color, Game Boy Advance, WonderSwan, Atari Lynx, Game Gear, NeoGeo Pocket, TurboGrafx-16 and DS games, the PokeDaisy shelf's too, earn softcore achievements, with a banner in Slot's style. Enter your account in Settings → Online → RetroAchievements and download the sets for your games from there. Achievements earned with Wi-Fi off are sent from the shelf. [More](crates/slot-achievements/README.md).
- **RetroShelf** (Ultra): link your [RetroShelf](https://www.retroshelf.org) account in Settings → Online → RetroShelf, and the games you play, and for how long, are sent to it from the shelf.
- **Cart Slot:** set Settings → Look → Cart Slot to Bespoke (Core starts there) and the slot on each shelf becomes the back of that system's handheld: a pearl WonderSwan, a Lynx II, a blue Pokémon mini, a Game Gear, a carbon NeoGeo Pocket Color, a TurboExpress, a silver DS Lite, a meadow of daisies on the PokeDaisy shelf, and a made-up console in pixel art for PICO-8. The Game Boy shelves keep Slot's own.

**Where everything is in Settings is in the [settings guide](SETTINGS.md). Controls, label art sizes, bezels, saves, the DS's screen layouts and stylus, and how Lynx and WonderSwan games that turn sideways work are all in the [systems guide](SYSTEMS.md).**

**Linking two handhelds, to trade Pokémon between versions or race in Mario Kart, is in the [link play guide](LINKING.md).**

## Label Art

- **Label art:** optional PNGs go in `Labels/<folder>/<game name>.png`.
- My copy of Cart studio is updated to support the new systems, go to: [Cart Studio+](https://nelynes.github.io/slotPlus-studio/)

## Playing on a TV

Both versions can show the picture on a TV over HDMI, on handhelds with a mini-HDMI port such as the RG SP.

- Plug the TV in before or after switching on. The shelf and games show on the TV at 1080p, with the sound there too, and the handheld's screen goes dark. The handheld is the controller, or plug a USB controller into its USB-C port with an OTG adapter (see [A wired controller](SYSTEMS.md#a-wired-controller)).
- Plug in or pull the cable at any time, even mid-game. Slot saves the game, starts again on the other screen within a few seconds and picks up where you were.
- Closing the lid doesn't sleep the handheld while it's on the TV.

> [!NOTE]
> HDMI has been tested on the RG SP. The other supported handhelds with a mini-HDMI port should work the same way. If yours doesn't, please open an issue.

---

# What is slot?

A bespoke, Game Boy-centric frontend for the Anbernic RG SP.

Has support for GBA, GBC, and GB titles only.

> [!IMPORTANT]
> ROMs must be unzipped. slot does not read `.zip` or `.7z` files.

A full user guide can be found at [slot-cfw.fyi](https://slot-cfw.fyi).

---

# What does it look like?

<p align="center">
<img src=".github/resources/screenshots/carousel.gif" width="48%" alt="Scrolling the cart carousel across the Game Boy Advance, Game Boy and Game Boy Color shelves">
<img src=".github/resources/screenshots/core-picker.gif" width="48%" alt="Flipping a cart to its circuit board to choose mGBA or gpSP">
</p>

<p align="center">
<img src=".github/resources/screenshots/plus-shelves.gif" width="48%" alt="slotPlus: scrolling the Game Boy Color, Game Boy Advance, Atari Lynx and WonderSwan shelves, then putting Mr. Driller in the slot and resuming at its title screen">
<img src=".github/resources/screenshots/ultra-shelves.gif" width="48%" alt="slotPlus Ultra: scrolling the Game Gear and NeoGeo Pocket shelves, then the TurboGrafx-16 shelf, where a HuCard turns over, goes in the slot and Devil's Crush starts">
</p>

<p align="center">
<img src=".github/resources/screenshots/ds-layouts.gif" width="48%" alt="slotPlus Ultra on the RG SP: scrolling the Nintendo DS shelf, putting Mario Kart DS in and resuming mid-race, swapping the screens with L2, then stepping through Full Screen, Side by Side, Picture in Picture, Both Screens and One Screen with SELECT and L2">
<img src=".github/resources/screenshots/cart-slot.gif" width="48%" alt="slotPlus Ultra: setting Cart Slot to Bespoke in Settings, then scrolling every shelf: the Game Boy shelves keep Slot's slot, and the WonderSwan, Lynx, Game Gear, NeoGeo Pocket and TurboGrafx-16 shelves each show the back of their own handheld">
</p>

---

# Supported Devices

| Device             | Supported                                    | Since Version |
|--------------------|----------------------------------------------|---------------|
| Anbernic RG SP     | Yes                                          | Always        |
| Anbernic RG34XX    | Yes                                          | 1.4.0         |
| Anbernic RG34XXSP  | Yes                                          | 1.4.0         |
| Anbernic RG35XXSP  | Yes                                          | 1.5.0         |
| Anbernic 35XX Plus | Yes                                          | 1.5.0         |
| Anbernic RG28XX    | Yes                                          | 1.6.0         |
| Anbernic RG35XX-H  | Yes                                          | 1.7.0         |

If you have one of the untested devices, or have tried slot on a device not listed,
please [open an issue on GitHub](https://github.com/BrandonKowalski/slot/issues) and let me know how it went.

---

# Discord Community

slot has a [Discord server](https://discord.gg/NYRWsSuPUu) for questions, sharing setups, and talking about the project.

It is open to everyone in the slot universe. That includes folks running or building forks of slot.

There is no reason for this community to be fragmented so long as we are having fun!

---

# AI Disclosure

The Rust frontend, and the SVGs on [slot-cfw.fyi](https://slot-cfw.fyi), were put together by Claude.
I reviewed everything that was produced. All documentation is 100% free-range, meatbag prose.

My goal with this project was to recreate the feeling of playing my GBA SP in the back seat as a kid,
but with a few modern creature comforts.

Nothing about this project is exciting or groundbreaking from a technological perspective, and as a
result, I delegated the glue code. mGBA and gpSP have been around forever and are the true stars of
this show. The incredible skeuomorphic art is the work of [Markus](https://github.com/MarkusMaribu), an
artist who saw the bare-bones version and offered to dress it up.

I understand if my use of AI is a dealbreaker for you. Just know it's the least interesting part of
what's here.

Figured I should share the end result of all the wasted water. ✌🏻

---

# Spread Joy!

I've spent a lot of time building slot.

If you enjoy using it and feel inclined to pay it forward, go do something nice for someone! ❤️
