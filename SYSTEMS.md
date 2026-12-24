# slotPlus systems guide

Everything slotPlus adds on top of Slot's Game Boy Advance, Game Boy and Game Boy Color, one system at a time: where the games go, how big label art should be, what the Screen menu offers, how saves work, and the controls.

From 3.1, both editions, **slotPlus Core** and **slotPlus Ultra**, play every system here. Where they differ, mostly in the Screen menu and RetroAchievements, this guide says so. Where everything is in Settings, and how the editions compare, is in the [settings guide](SETTINGS.md).

For the Game Boy systems, and everything else Slot does, see the [Slot user guide](https://slot-cfw.fyi). For playing on a TV over HDMI, see [Playing on a TV](README.md#playing-on-a-tv) in the README.

- [Game Boy Advance, Game Boy and Game Boy Color: a third core, armGBA](#game-boy-advance-game-boy-and-game-boy-color-a-third-core-armgba)
- [Nintendo DS](#nintendo-ds)
- [TurboGrafx-16 / TurboExpress](#turbografx-16--turboexpress)
- [NeoGeo Pocket / NeoGeo Pocket Color](#neogeo-pocket--neogeo-pocket-color)
- [Sega Game Gear](#sega-game-gear)
- [Atari Lynx](#atari-lynx)
- [WonderSwan / WonderSwan Color](#wonderswan--wonderswan-color)
- [Pokémon mini](#pokémon-mini)
- [PokeDaisy](#pokedaisy)
- [PICO-8](#pico-8)
- [Play-On, the music cart](#play-on-the-music-cart)
- [Book-On, the audiobook cart](#book-on-the-audiobook-cart)
- [A wired controller](#a-wired-controller)

## Things every added system shares

- **Shelf:** each system gets its own shelf. Its folders under `Games`, `Labels`, `Saves`, `States` and `Bezels` are created for you on first boot.
- **Shelf picker** (Ultra): with many shelves, hold SELECT and press L1 or R1 on the shelf. Every shelf with games is listed, with how many games it holds; Up and Down choose, A goes straight there, B closes the list.
- **Cores:** where a system has more than one core, START opens a cart to its board and the chip moves between the sockets; A solders it in (a quick burst of sparks and a sizzle), B or START puts the board back unchanged. To move a whole system at once, MENU on its shelf, then Play, has Default Core for a system with a choice of cores: a change there asks first, then plays every cart on that shelf, and every cart added later, on the core picked. A cart can still be changed on its own afterwards.
- **Label art:** optional PNGs go in `Labels/<folder>/<game name>.png`, named after the game's file without its extension. Each system's cart has its own label size, given below. Art of a different size is scaled to cover the label and cropped, except on HuCards, where it keeps its own shape (see the TurboGrafx-16).
- **Wallpapers:** with Wallpaper set to Shelf, a wallpaper named after a shelf (`ws.png`, `lynx.png`, `pokemini.png`, `pokedaisy.png`, `gg.png`, `ngp.png`, `tg16.png`, `nds.png`, `pico8.png`) shows on that shelf.
- **RetroAchievements** (slotPlus Ultra): Game Boy, Game Boy Color, Game Boy Advance, WonderSwan, WonderSwan Color and Atari Lynx games, the PokeDaisy shelf's games, Game Gear, NeoGeo Pocket, NeoGeo Pocket Color and TurboGrafx-16 games, not yet DS (softcore, never over a link cable). Set up in Settings → Online → RetroAchievements (or `Config/retroachievements.toml`), then use Download Achievement Sets there to fetch the sets for the games on the card; a gold trophy on the shelf marks a game that has one. Achievements earned in a game are kept on the card and sent the next time Wi-Fi is up on the shelf. See [the RetroAchievements notes](crates/slot-achievements/README.md).
- **Wi-Fi and updates:** Settings → Online → Check for Updates offers slotPlus's own releases, the right one for your edition, and switches between Core and Ultra. Gamebit (Ultra), Slot's page for managing the card from a browser, lists every system here.
- **Game guides** (Ultra): Slot's guides work on every system. Put a `.txt` named after the game in `Guides/<folder>/`, and Guide shows up in the in-game menu.
- **Controls:** MENU on a system's shelf, then Controls, lists that system's own buttons, and any of them can be moved, or set to two buttons held together. The tables below show where each one starts.
- **Screen menu:** each system has its own page under Screen, with its own Shader and Bezel, beside General for Brightness and Blue Light, and a page shows only when the card has games for its system. SELECT + B / A in a game steps through that system's shaders. In slotPlus Core each page is a single Shader row, Clean or Retro (Color Correction and Palette stay where a system has them), so the Shaders and Bezel rows below are Ultra's.
- **Bezels:** your own PNGs go in `Bezels/<folder>/`, the size of the screen with the screen area transparent: 720x480, or 640x480 on a 4:3 handheld such as the RG 35XXSP, where it shows pixel for pixel and the SP frame is offered too. A bezel shows at actual size, not when the picture is stretched.
- **Stretch:** on the TurboGrafx-16, Game Gear and NeoGeo Pocket, L1 stretches the picture to fill the screen and R1 gives back actual size. On the Lynx and WonderSwan, L1 and R1 are the game's own buttons, so a game is set to stretch with a line in `Config/video_mode.txt` (`Game Name (USA) = stretch`). Each game remembers its choice. On a 4:3 handheld the stretched picture fills the whole panel. The Nintendo DS has screen layouts instead (see below).
- **Cart shells:** each system's carts have a default shell colour. Set `Config/cart_shell.txt` to give a single game a different one.
- **Two-tone carts:** the Japanese Famicom Mini carts (Super Mario Bros., Dr. Mario, Balloon Fight and the rest of the series) are red in front and muted white behind, as they came; the white back shows when the cart opens to pick a core. To give any game a two-tone shell, add the back colour as a fourth word in `Config/cart_shell.txt`, for example `auto 8e1b2b solid e2dbc8`, or pick Famicom Mini red and white in Cart Studio+.
- **Save states and resume** work as they do for every other system.

---

## Game Boy Advance, Game Boy and Game Boy Color: a third core, armGBA

From 3.3, a Game Boy Advance cart's board holds three cores, in a triangle: mGBA at the bottom left, armGBA at the top and gpSP at the bottom right. START on a cart opens it to its board as before; Left and Right walk the chip along the triangle, Up takes it to armGBA at the top and Down back to the socket it came from, and A keeps it.

A Game Boy or Game Boy Color cart's board holds three too, side by side along its foot: mGBA, armGBA and Gambatte. Left and Right move the chip one socket at a time, and A keeps it.

| | |
|---|---|
| **Core** | [armGBA](https://github.com/MagnominusGit/armGBA) by MagnominusGit: a recompiler for the GBA's CPU with mGBA's picture, sound and save chips, made for small handhelds, and a Game Boy core of its own. About one and a half times as fast as mGBA on the RG SP's kind of CPU. |
| **Saves** | The same `.sav` file as the other cores', so a game moves between them and keeps its progress. A Game Boy game's clock (Pokémon Gold, Silver and Crystal, for example) moves with it too. Save states are per core, as always. |
| **BIOS** | With Nintendo's `gba_bios.bin` in `BIOS/`, games start through its intro, as on gpSP; without it, armGBA's own BIOS starts them straight in. Game Boy games start through Nintendo's boot ROM when `gb_bios.bin` or `gbc_bios.bin` is in `BIOS/`, and armGBA's own otherwise. |
| **Screen** | Color Correction, Frame Blending and the shaders and bezels, as on the other cores. The solar sensor (Boktai) follows the time of day. An original Game Boy game has five looks on armGBA, through the Palette row: Auto plays it on a Game Boy Color, which colours it, and Grayscale, DMG Green, GB Pocket and GB Light play it on an original Game Boy or Pocket with that screen's shades. The other palettes (Game Boy Color and Super Game Boy) are mGBA's and Gambatte's; on armGBA they show as Auto. Changing between Auto and one of the four shows the next time the game starts; changing among the four shows at once. |
| **RetroAchievements** (Ultra) | As on mGBA: armGBA describes the game's memory the same way. |
| **Super Game Boy** | From 3.3, the Palette row (in a game, or MENU on the Game Boy shelf → Screen) has **Super Game Boy** right after Auto. A Game Boy game made for the Super Game Boy (Pokémon Red and Blue, Donkey Kong '94, Kirby's Dream Land 2 and others) then plays on mGBA's Super Game Boy, in the colours the game itself picks for each screen and each part of it. On the handheld the picture stays the Game Boy's size, without the Super Game Boy's border. From 3.4, with the picture on a TV over HDMI, the game wears its own border, as it did on a Super Game Boy plugged into a TV: the whole 256x224 picture at a whole scale, without an LCD shader (Shimmerless stays). A game resumed from a state made without the Super Game Boy shows a black border until it next starts from its title screen. It takes effect when the game next starts, and a resumed game picks up its colours at its next new screen. A game not made for it, a Game Boy Color game, or a game on Gambatte or armGBA (neither has a Super Game Boy) shows Auto, and in such a game the row steps past it. With `sgb_bios.bin` in `BIOS/`, mGBA starts through it. |
| **Link play** | Pokémon links run on armGBA, whatever core the game plays on: Host or Join reloads the game on armGBA for the link and moves it back after. Each handheld plays its own game and save, so any two games of a generation can trade and battle: Ruby, Sapphire, FireRed, LeafGreen and Emerald with each other, and Red, Blue, Green, Yellow, Gold, Silver and Crystal with each other (Gold, Silver and Crystal reach Red, Blue and Yellow through their Time Capsule). FireRed, LeafGreen and Emerald link by the Wireless Adapter or by cable, picked with SELECT; Ruby and Sapphire by cable. In Kid Mode, a Pokémon invite reaches the kid's handheld with any game of that generation, in play or on the shelf. A link from a handheld on slotPlus 3.2 or older still runs on gpSP or mGBA, and needs the same game on both. Other games link as before: a Game Boy Advance game on gpSP, and a Game Boy game on mGBA. Step by step: the [link play guide](LINKING.md). |

---

## Nintendo DS

| | |
|---|---|
| **Games** | `.nds` in `Games/NDS/`. |
| **BIOS** | Not needed: DSperate boots games straight in with its own built-in BIOS. If you have your own dumps, `bios7.bin`, `bios9.bin` and `firmware.bin` in `BIOS/` are used instead. |
| **Core** | DSperate, with its recompiler on. |
| **Label art** | `Labels/NDS/`, about 230x250 px (0.92:1), the upright shape of a DS card's label. Without art, the card shows the game's name. |
| **Picture** | The two 256x192 screens, in the layout you pick (see below). |
| **Shaders** | Off, LCD3x, Grid, Dot, Shimmerless. A shader shows where the main screen is drawn at 2x or more. Both Screens, at 1.25x, and the small second screen are drawn plain. |
| **Bezel** | DS Lite, bundled and the default: a bezel for each layout, by nelynes. Or your own in `Bezels/NDS/`: a single 720x480 PNG drawn over every layout, or a bezel set, a folder with one PNG for each layout (`both-screens.png`, `one-screen.png`, `full-screen.png`, `side-by-side.png`, `picture-in-picture.png`) that follows the layout as you change it. A layout with no PNG in the set draws no bezel. |
| **Cart** | The DS game card: a small dark card with one bottom corner cut off, the label in a shallow recess and an arrow at the foot. It goes into the slot narrower than the other carts. With Cart Slot set to Bespoke, the slot is the back of a silver DS Lite. START opens it to its board, drawn after the real ones: the big flat chip with the game's name on it, a small eight-leg chip beside it, the capacitors along the top, and seventeen contacts on a bare strip at the foot. The play-time and gold achievements stickers sit side by side below the big chip. A clear shell shows the same board through it. |
| **Saves** | `Saves/NDS/<game name>.sav`. Save states and the resume state work as usual. There is no rewind for DS games, since their states are about 6 MB each. |
| **Speed** | Full speed on the RG SP. In the heaviest 3D scenes, such as Mario Kart DS's races, it skips drawing the odd frame so the game itself keeps full speed, and the CPU is held at full clock while a DS game plays. Each of DSperate's threads gets a core of its own, as in DSperate's own frontend: the emulation on one, the 2D and 3D drawing on two more, and the rest of slotPlus on the fourth. |
| **Tuning** | For trying other settings without a new build: `Config/ds_tune.txt`, read as each DS game starts, one `key = value` a line. DS games play on DSperate 4.4.2; `version = 4.6` plays them on DSperate 4.6.0 (from 3.4, in place of 3.4.1), kept beside it to try: plorpOS measured it faster on the same chip. `timing` picks 4.4.2's CPU timing: `classic` (its default: 3.x's CPU costs), `fast`, `exact` or `turbo`. `pin = off` lets the threads move freely; `realtime = off` runs them as ordinary tasks (they run round-robin, priority 5, by default; `rt_priority` changes it). A line starting `DS_` is handed to DSperate as it is: `DS_GPU3D=1` draws the 3D on the GPU, `DS_IDLE_SKIP=all` skips the time games spend waiting, `DS_PIN=...` lays the threads out another way. The log (`Logs/`) shows what was used and the game's speed every 5 seconds. |
| **Console name** | Settings → System → Nickname, its first 10 characters. Games that greet you by your DS's name use it from the next game you start. With no Nickname set, the console is called DSperate, and a `firmware.bin` of your own in `BIOS/` keeps the name it already holds. |
| **Clock** | The DS clock follows slotPlus's date, time and time zone (Settings → System), from the moment a game starts and again after loading a save state. Games that care about the day and time, such as Animal Crossing: Wild World and Pokémon HeartGold, SoulSilver, Diamond, Pearl and Platinum, see the real time. |

### Screen layouts

**L2** swaps which screen is the main one. **SELECT + L2** steps through the layouts, and a message names each one:

| Layout | Shows |
|---|---|
| Both Screens | Both, the main one on top, at 1.25x to fill the height. Where each game starts. |
| One Screen | The main screen alone at 2x. |
| Full Screen | The main screen alone at 2.5x, as big as it goes at 4:3 without stretching. |
| Side by Side | The main screen at 2x, with the other one small beside it. |
| Picture in Picture | The main screen at full size, with the other one at 1x in its bottom right corner. |

Each game remembers its main screen and layout, in `Config/nds_view.txt`.

### The stylus

The RG SP has no touch screen, so the DS's stylus is drawn as a cursor. **Hold R2** and the D-pad moves it over the bottom screen, slowly at first and faster as you hold; **A** touches. Let go of R2 and the D-pad and A are the game's again. While the stylus is out, the bottom screen is the main one in any layout but Both Screens, and the cursor stays where you left it for next time.

### Controls

| Press        | Does                                                |
|--------------|-----------------------------------------------------|
| D-pad        | D-pad                                               |
| A / B / X / Y | A / B / X / Y                                      |
| L1 / R1      | L / R                                               |
| Start / Select | Start / Select                                    |
| L2           | Swap the main screen                                |
| SELECT + L2  | Next layout                                         |
| Hold R2      | The stylus: the D-pad moves it, A touches           |

In DS games, L2 and R2 are taken by the layouts and the stylus, so for fast forward, bind the Fast Forward Toggle shortcut (one press on, the next off) or move Fast Forward to another button on the Shortcuts page. X and Y are the DS's own buttons, not turbo.

---

## TurboGrafx-16 / TurboExpress

The TurboExpress was NEC's handheld TurboGrafx-16: it played the same HuCards as the console.

| | |
|---|---|
| **Games** | HuCard games as `.pce` in `Games/TG16/`. CD games and SuperGrafx games are not supported. |
| **BIOS** | Not needed. HuCards boot straight in. |
| **Core** | Beetle PCE Fast, with the two-button pad. |
| **Label art** | `Labels/TG16/`, 191 px wide and up to 163 px tall. As on real HuCards, labels come in different heights: the art is scaled to the full width at its own shape and sits at the bottom of the card, with plain card above a shorter label. Art taller than the space is shrunk to fit whole. |
| **Picture** | Most games draw 256x240, shown at 2x. Games that switch to a wider mode follow it: up to 352 wide stays at 2x, and the 512-wide mode, whose pixels are half as wide, is drawn 1x across and 2x down, centred. Stretched, the picture fills the screen whatever its width. |
| **Shaders** | Off, LCD3x, Grid, Dot, Shimmerless. |
| **Bezel** | Four bundled: TG16, a dark face with the TurboGrafx-16 logo down the left side, and PCE, the PC Engine's white case either side of the screen, each with a Wide version for games that draw 320 wide. Or your own in `Bezels/TG16/`, 720x480 with the 512x480 window from x 104 clear (640x480 from x 40 for a wide one). |
| **Cart** | The HuCard: a thin white card with gold contacts along the top over a dark textured panel, the label printed square at the bottom of the space below the panel, and a ridged grip tab at the foot. It turns end over end before it goes into the slot, contacts first, and turns back when it comes out. |
| **Back** | START on the shelf turns the card over to its back, printed like a real HuCard's: GAME CARD across the top, the care notes in Japanese and English, and slotPlus at the foot. Your Nickname (Settings → System) is written on its NAME line, and the play-time sticker, with the gold achievements sticker under it, sits beside the Notes. A or B turns it back. |
| **Saves** | Games that save to the console's backup memory keep it in `Saves/TG16/`. |

### Controls

The buttons follow the TurboExpress's layout: II on the left, I on the right.

| Press      | Does                                              |
|------------|---------------------------------------------------|
| D-pad      | D-pad                                             |
| B / A      | II / I                                            |
| Start      | Run                                               |
| Select     | Select (Select + Run resets the game, as on the real console) |
| L1 / R1    | Stretch the picture to fill the screen / actual size |
| Hold Y / X | Turbo II / turbo I                                |

---

## NeoGeo Pocket / NeoGeo Pocket Color

| | |
|---|---|
| **Games** | `.ngp`, `.ngc` and `.ngpc` in `Games/NGP/`. Black-and-white and colour games share one shelf. |
| **BIOS** | Not needed. The core stands in for it. |
| **Core** | Beetle NeoPop, set to English for games that have both languages. |
| **Label art** | `Labels/NGP/`, about 246x133 px (1.85:1). |
| **Picture** | The 160x152 screen at 3x, or stretched to fill the screen. |
| **Shaders** | Off, LCD3x, Grid, Simpletex, Shimmerless. |
| **Bezel** | A bundled Default with the NeoGeo Pocket name and logo down the left side, or your own in `Bezels/NGP/`. |
| **Cart** | The NeoGeo Pocket pak: a ridged cap, the label in a recessed frame, and a lower band with SNK and NGP plaques and a down arrow. Dark grey by default. START opens it to its board, drawn after the real ones: one tall chip with the game's name on it, lettering in bare copper, and fine traces fanning down to two banks of contacts. As on the real pak, the foot with its plaques stays on, so only the tips of the contacts show. The play-time and gold achievements stickers sit on the left of the board. A clear shell shows the same board through it. |
| **Saves** | `Saves/NGP/<game name>.flash`. |

The core writes its `.flash` save itself when the game stops. Eject the cart, power off or restart from the menu as usual, and slotPlus stops the core first so the save is written. Switching off with the power switch mid-game can lose it.

### Controls

The buttons follow the NeoGeo Pocket's own layout, so its A is the left button and its B the right one.

| Press      | Does                                              |
|------------|---------------------------------------------------|
| D-pad      | Joystick                                          |
| B / A      | A / B                                             |
| Start      | Option                                            |
| L1 / R1    | Stretch the picture to fill the screen / actual size |
| Hold Y / X | Turbo A / turbo B                                 |
| Select     | Nothing                                           |

---

## Sega Game Gear

| | |
|---|---|
| **Games** | `.gg` in `Games/GG/`. |
| **BIOS** | Not needed. Games boot straight in. |
| **Core** | Gearsystem. |
| **Label art** | `Labels/GG/`, about 290x200 px (1.45:1). |
| **Picture** | The 160x144 screen at 3x, or stretched to fill the screen. |
| **Shaders** | Off, LCD3x, Grid, Simpletex, Shimmerless. |
| **Bezel** | A bundled Default, a black face with the Game Gear's green power light glowing above the screen, or your own in `Bezels/GG/`. |
| **Cart** | The Game Gear pak: a raised hood with grip ridges arching over the label, and the SEGA plaque at the foot. Black by default. START opens it to its board, drawn after the real ones: one tall chip with the game's name on it, a capacitor each side, a big hole below the chip, bundles of traces down to two rows of gold contacts, and the play-time and gold achievements stickers low on either side. A clear shell shows the same board through it. |
| **Saves** | Games with battery saves keep them in `Saves/GG/`. |

### Controls

| Press      | Does                                              |
|------------|---------------------------------------------------|
| D-pad      | D-pad                                             |
| B / A      | Button 1 / Button 2                               |
| Start      | Start                                             |
| L1 / R1    | Stretch the picture to fill the screen / actual size |
| Hold Y / X | Turbo button 1 / turbo button 2                   |
| Select     | Nothing (the Game Gear has no Select)             |

---

## Atari Lynx

> [!IMPORTANT]
> Lynx games need `lynxboot.img`, the Lynx boot ROM. It is **not included**. Put your own copy in `BIOS/`.

| | |
|---|---|
| **Games** | `.lnx` and `.lyx` in `Games/Lynx/`. |
| **BIOS** | `lynxboot.img` in `BIOS/` (not included). |
| **Core** | Beetle Lynx. |
| **Label art** | `Labels/Lynx/`, about 284x190 px (1.5:1). |
| **Picture** | Shown at 4x, or stretched to fill the screen through `Config/video_mode.txt`. Games made to be held on their side are drawn turned (see below). |
| **Shaders** | Off, LCD3x, Grid, Dot, Shimmerless. |
| **Bezel** | Your own in `Bezels/Lynx/`. |
| **Cart** | The curved-lip card, with its gold contacts behind a clear strip at the foot. |
| **Saves** | The core has no battery saves. Use save states and the resume state. |

### Controls

| Press      | Does                                         |
|------------|----------------------------------------------|
| D-pad      | D-pad                                        |
| A / B      | A / B                                        |
| L1 / R1    | Option 1 / Option 2                          |
| Start      | Pause (the Lynx's Option button)             |
| Select     | Picture upright / the way the game is made   |
| Hold X / Y | Turbo A / turbo B                            |

### Games that turn

Some Lynx games were made to be held on their side, some turned a quarter anticlockwise and some a quarter clockwise. Each starts with its picture drawn the way the game is made, at full size: turn the handheld the way the game was meant to be held and it is upright, with the D-pad following it, so press toward the top of the picture for up. A, B, Option 1, Option 2 and Start are unchanged.

Beetle Lynx knows many of these games, and slotPlus also recognises Klax, Gauntlet III, Lexis and NFL Football by name, whichever dump you have. Every other game is drawn as normal.

### Choosing a rotation

On the shelf, press START on a Lynx cart to turn it over. Its back has a socket for each way the handheld can be held: Upright (north), 90CCW (west), 90CW (east) and 180 (south). Each D-pad direction moves the chip to that socket. Press A to keep it or B to leave the game as it was. The choice is saved in `Config/lynx_hold.txt`.

The game then starts upright for the way you chose, with the D-pad turned to match, whichever way the game is made to be held: Upright on a sideways game draws it standing up with bars at the sides, and 180 plays any game with the handheld upside down.

In a game, SELECT switches between the way you are holding it and the picture upright, or, held upright, the way the game is made to be held. Press it again to go back.

### Games slotPlus doesn't recognise

For a game that is made to be held sideways and is not recognised, add a line to `Config/lynx_rotation.txt`, using the game's file name without the extension, so slotPlus knows which way it is made:

```
Game Name (USA) = 90
```

The values are `auto` (let the core decide), `0` (not turned), `90` (made to be held a quarter anticlockwise), `270` (a quarter clockwise), `180`, and `manual`. If a game comes up upside down, swap 90 for 270. With `manual`, SELECT goes to the core instead and each press turns the picture another quarter, so you can find the right setting and then write it into the file. An entry in the file wins over everything else.

> [!NOTE]
> The turned layout and its D-pad feel are new. If something feels wrong, please open an issue.

---

## WonderSwan / WonderSwan Color

| | |
|---|---|
| **Games** | `.ws` and `.wsc` in `Games/WS/`. Both share one shelf. |
| **BIOS** | Not needed. |
| **Core** | Beetle WonderSwan (Cygne). |
| **Label art** | `Labels/WS/`, about 324x132 px (2.45:1). |
| **Picture** | Horizontal games at 3x, or stretched to fill the screen through `Config/video_mode.txt`. Vertical games are turned (see below). |
| **Shaders** | Off, LCD3x, Grid, Simpletex, Shimmerless. |
| **Bezel** | Your own in `Bezels/WS/`. |
| **Cart** | The wide WonderSwan cart, with the oval nameplate on top and the bare board below the shoulder. Black for a WonderSwan game (`.ws`), frosted smoke-clear with the board showing through for a WonderSwan Color game (`.wsc`). |
| **Saves** | Games with battery saves keep them in `Saves/WS/`. |

### Controls (horizontal games)

The WonderSwan has two sets of four direction buttons: the X pad (left side) and the Y pad (right side).

| Press                       | Does                                            |
|-----------------------------|-------------------------------------------------|
| D-pad                       | X pad                                           |
| A / B                       | A / B                                           |
| Start                       | Start                                           |
| Hold **L1** + D-pad         | Y pad (up / right / down / left)                |
| Hold **R1** + X / A / B / Y | Y pad (X = up, A = right, B = down, Y = left)   |
| Select                      | Turns the picture upright (see below)           |

The stretch shortcuts are off for WonderSwan games, so L1 and R1 can act as the Y-pad modifiers.

### Vertical games

Games made for vertical play are recognised from the ROM. A horizontal game that turns some of its stages on their side, such as Klonoa, is recognised when it lights the WonderSwan's vertical icon, and the buttons turn with the stage. Play them one of two ways:

- **Handheld upright:** press SELECT and the picture turns upright, at 2x with black bars at the sides.
- **Handheld turned 90 degrees counter-clockwise:** leave the picture sideways at full size.

In a horizontal game, press SELECT again when the game goes back to horizontal.

Either way the D-pad is the Y pad, the four face buttons are the X pad, L1 is A and R1 is B. Upright, D-pad up is up in the game; turned, the buttons keep the WonderSwan's own directions. The L1 / R1 Y-pad modifiers above are for horizontal games only.

> [!NOTE]
> Vertical controls are new but have been tested with several games. If something feels wrong, please open an issue.

## Pokémon mini

| | |
|---|---|
| **Games** | `.min` in `Games/PokeMini/`. |
| **BIOS** | Not needed: PokeMini has its own. |
| **Core** | PokeMini. |
| **Label art** | `Labels/PokeMini/`, about 248x136 px (1.8:1). |
| **Picture** | Shown at 6x, or at 7.5x to fill the screen with MENU on the Pokémon mini shelf → Screen → Full Screen. The screen's grey shades come from its LCD's ghosting, so they're kept. |
| **Shaders** | Off, LCD3x, Grid (the default), Dot, Shimmerless, Transparent. |
| **Bezel** | Your own in `Bezels/PokeMini/`. |
| **Cart** | The small Pokémon mini cart. With Cart Slot set to Bespoke, the slot is the back of a blue Pokémon mini. START opens it to its board, drawn after the real one: one wide chip with the game's name on it, the small parts round it, and two rows of gold contacts. The play-time sticker and the gold achievements sticker go low on the board, either side of its mark. A clear shell shows the same board through it. |
| **Saves** | Kept with the game's other saves in `Saves/PokeMini/`, plus save states and the resume state. |

### Controls

| Press      | Does                                         |
|------------|----------------------------------------------|
| D-pad      | D-pad                                        |
| A / B      | A / B                                        |
| R1         | C button                                     |
| L1         | Shake (the handheld rumbles)                 |
| Select     | Power                                        |
| Hold X / Y | Turbo A / turbo B                            |

The Pokémon mini has no Start button. Because L1 and R1 are the game's own buttons, its picture size is the one Full Screen setting rather than each game's.

## PokeDaisy

A shelf for Pokémon games played on [PokeDaisy](https://gitlab.com/pokedaisy/pokedaisy), which runs them with a companion: your party, bag, Pokédex, map and a guide, read live from the game, plus a quick menu of shortcuts (PC, Fly, Repel and more). Based on PokeDaisy by Lidor Itzhari - https://gitlab.com/pokedaisy/pokedaisy

| | |
|---|---|
| **Games** | `.gba`, `.gb` and `.gbc`, and from 3.4 `.nds`, together in `Games/PokeDaisy/`. Putting a game there is how you choose PokeDaisy for it; the same game can stay on its own shelf too. From 3.4 (Ultra), while other shelves hold games PokeDaisy supports, the shelf ends with the dashed outline of a cart, **Add Game to PokeDaisy**: A on it shows those games, each with its size and shelf; A on one asks **Move** (A: it leaves its own shelf, and stays in Recents, Favorites and its collections) or **Copy** (X: it stays on both), and B goes back. A game counts as supported by PokeDaisy's own rules and list (taken from its source): Ruby, Sapphire and LeafGreen by their header, FireRed, Emerald, the ROM hacks PokeDaisy knows and Game Boy and Game Boy Color games by their file's SHA-1 (worked out once, kept in `Cache/pokedaisy_sha1.txt`), and DS games by their header (PokeDaisy's DS ROM hacks aren't offered). The outline shows only once the shelf has a game, and goes when there's nothing left to add. |
| **Core** | PokeDaisy: over armGBA for Game Boy Advance games, over mGBA for Game Boy and Game Boy Color games, and from 3.4 over DSperate for DS games (Platinum, HeartGold and SoulSilver, Black and White, Black 2 and White 2 have the companion; other DS games play without it). A DS game gets the DS shelf's thread layout and runs a frame ahead, as on the DS shelf. |
| **Label art** | `Labels/PokeDaisy/`, or the game's own system's (`Labels/GBA/` and so on) when that folder has none. |
| **Picture** | PokeDaisy draws its own screen round the game, and it always fills the screen. No bezel or overlay. A Game Boy Advance game follows the GBA's Shader and Colour Correction (in game, or MENU on the GBA shelf → Screen; changing them here changes them there): the shader lies over the game itself, never over the companion or the quick menu, and the colour correction leaves PokeDaisy's own colours alone. A Game Boy or Game Boy Color game follows its own system's the same way, from the LCD shaders only (Off, LCD3x, Grid, Shimmerless; a screen texture set for the Game Boy shows as Off here). A DS game shows PokeDaisy's own layout of the two screens, with no shader. |
| **Cart** | Each game's own system's cart, side by side on one shelf. START opens it to its board, with the play-time sticker. On Recents, Favorites, collections and All Games it wears PokeDaisy's icon as a sticker in the top left of its label, so it can be told from the same game on its own shelf. With Cart Slot set to Bespoke, the slot is slotPlus's own: a meadow-green shell with small daisies, for all three systems' carts. |
| **Saves** | The game's save is its system's (`Saves/GBA/` for a Game Boy Advance game), so a game moved between its shelf and this one keeps its save. Save states and the resume state are PokeDaisy's own, in `States/PokeDaisy/`. |
| **RetroAchievements** | In slotPlus Ultra, softcore, as on the game's own shelf (not yet for DS games here): the same file earns from the same set. Paused while PokeDaisy's Flight Area is set to Anywhere, as PokeDaisy's own apps pause them, since flying ahead could reach a set's places early. A pill in the corner says ACHIEVEMENTS PAUSED when that starts (or when a game starts paused) and ACHIEVEMENTS ON when it ends. |

### Controls

| Press | Does |
|-------|------|
| X | PokeDaisy's companion |
| Y | PokeDaisy's quick menu |
| The rest | As on the game's own shelf |

X and Y aren't turbo buttons on this shelf: they open PokeDaisy's companion and quick menu.

In Gamebit, the PokeDaisy folder is one system with all three systems' games in it. A game there that's also on its own system's shelf shares its save with it: deleting it with its files keeps that save, and renaming it copies the save so both keep playing from it. A label it borrows from its system's folder shows, but Gamebit never changes or deletes it; uploading a label gives the game its own, in `Labels/PokeDaisy/`.

## PICO-8

[PICO-8](https://www.lexaloffle.com/pico-8.php) is Lexaloffle's fantasy console: tiny games on a 128x128 screen in 16 colours. Its games are played on [fake-08](https://github.com/jtothebell/fake-08), an open PICO-8 player, so the shelf needs nothing else. If you own PICO-8, you can add Splore, its own browser of the games people share on its forum, and play any cart on PICO-8 itself (see below).

| | |
|---|---|
| **Games** | `.p8` and `.p8.png` carts in `Games/PICO8/`. A game made of many carts can keep them in a folder of its own, such as `Games/PICO8/aw/`: the shelf shows the cart named after the folder (`aw.p8` or `aw.p8.png`), and the game reads its other carts from beside it. Other folders are skipped. |
| **BIOS** | Not needed. For Splore and for playing carts on PICO-8 itself, `pico8_64` and `pico8.dat` from PICO-8's Raspberry Pi download, in `Bios/`. |
| **Core** | fake-08, or PICO-8 itself, picked per game on the cart's board when it's in `Bios/`. |
| **Label art** | None needed: each cart carries its own label picture, and its code names the game and its author. Both are read from the cart. |
| **Picture** | Sharp and square: at 3x, or filling the screen's height (L1 and R1, below), kept per game. No overlay or bezel. |
| **Shaders** | Off, LCD3x (from 3.4) or Shimmerless (MENU on the PICO-8 shelf → Screen, or Shader in game), Shimmerless to start with. At 3x Off and Shimmerless look the same; filling the screen's height (3.75x), Shimmerless keeps every pixel the same size so the picture doesn't shimmer as it scrolls. Core keeps it on Shimmerless. Shaders are fake-08's only: PICO-8 itself draws its own screen. |
| **Cart** | A fantasy cartridge (PICO-8 has no real one): light grey, a ribbed grip along the top, the cart's own label picture in a dark window, and its name and author on a paper strip below. START opens it to a board with the game's name on the big chip and the play-time sticker; with PICO-8 in `Bios/`, the board has two sockets, fake-08 and PICO-8, to move its chip between. With Cart Slot set to Bespoke, the slot is slotPlus's own, as PICO-8 has no handheld: the back of a made-up console drawn as pixel art in PICO-8's own colours: a dark blue shell, the slot's edge stepped in big pixels, a ribbed grip like the carts' along the top and a row of coloured squares either side. To delete a cart, hold X on it on the PICO-8 shelf for three seconds (X Delete shows by the clock): it shakes harder as you hold, then falls apart into pixels and is gone from the card with its save states. Let go before then and nothing happens. Its saved data stays, and Splore can't be deleted. The Splore cart stands out in clear blue; Cart Studio can give it another shell, as any cart. |
| **Saves** | A game's own saved data (PICO-8's cart data) is kept in `Saves/PICO8/cdata/`, plus save states and the resume state. There is no rewind for PICO-8 games: fake-08 saves a game's whole program state, and taking one as often as rewind does slowed bigger games down. |

### Controls

| Press | Does |
|-------|------|
| D-pad | D-pad |
| B | O |
| A | X |
| Start | PICO-8's pause menu |
| Hold X / Y | Turbo A / turbo B |
| L1 | Fill the screen's height, still square |
| R1 | Back to 3x |

PICO-8 has no L or R, so L1 and R1 size the picture, as on the Game Boy: L1 fills the screen's height (480 pixels square), R1 goes back to 3x (384 square). Each game remembers its choice. From 3.4 the same is on the Screen page: in a game, its Stretch row is Fill for that game; under MENU on the PICO-8 shelf → Screen, **Fill** is how a game you haven't sized yet starts.

### Splore

With `pico8_64` and `pico8.dat` from your copy of PICO-8 (its Raspberry Pi download) in `Bios/`, a Splore cart leads the PICO-8 shelf. Put it in and slot saves everything and steps aside for PICO-8 itself (a "Loading Splore..." box shows for the few seconds PICO-8 takes to start), in Splore: browse, favourite and play the games on PICO-8's forum. Press Menu to leave PICO-8, and slot starts again on the shelf, where every game you played in Splore is now a cart of its own, played on fake-08 with resume and states like any other. A cart you delete from the shelf stays deleted unless you play it in Splore again later.

Press START on the Splore cart to open it and pick how PICO-8 fills the screen: move the chip to **Integer** (3x, 384 pixels square, sharp, with a border all round) or **Fill** (the screen's full height, 480 pixels square, slightly soft), then press A to keep it. Splore starts that way from then on. Fill has PICO-8 draw its pixels at 4x and smooth that down to the screen's height, which keeps them even in the same way as Shimmerless.

Splore needs Wi-Fi: with a network saved and Wi-Fi on, slot connects as Splore goes in, waiting up to 10 seconds. PICO-8 keeps its settings, its favourites and what it downloads in `Saves/PICO8/`, with fake-08's cart data, so a game keeps its saved data whichever one plays it. Its log is `Logs/pico8.log`.

### Playing a cart on PICO-8 itself

With PICO-8 in `Bios/`, any cart on the shelf can play on PICO-8 itself rather than fake-08: press START on it, move the chip to **PICO-8** and press A. From then on, putting that cart in steps aside for PICO-8, as Splore does, and plays it there, with the screen as picked on the Splore cart (Integer or Fill). It's for the newest games fake-08 can't run yet. PICO-8 itself has no save states, resume or rewind, but a game's own saved data is shared with fake-08, and the time played counts on the cart's sticker. Take PICO-8 out of `Bios/` and the cart goes back to fake-08.

### While PICO-8 runs

Slot isn't running while PICO-8 does, but it keeps watch over the buttons PICO-8 leaves alone. Menu takes you back to the shelf. The volume keys turn PICO-8's sound up and down, in the same steps as slot (both together mutes), and the level is kept as slot's own; there's no volume bar, as PICO-8 has the screen. Tap the power button or shut the lid and PICO-8 pauses and the handheld sleeps, as it does in a game; tap it again or open the lid to carry on. Hold the power button to turn the handheld off, which it also does after sleeping as long as Lid Off allows. The in-game menu and slot's own shortcuts aren't there until you're back.

## Play-On, the music cart

Not a system, but it lives on a shelf like one: a white Play-On cart on the Game Boy Advance shelf that plays your songs.

| | |
|---|---|
| **Songs** | MP3, OGG, FLAC, WAV and M4A in `Music/`, in folders as deep as you like, and `.m3u` / `.m3u8` playlists. The cart shows on the shelf once `Music/` has a song in it. |
| **Playlists** | Made on the handheld with X → Add to Playlist, kept in `Music/Playlists/` as `.m3u` files that plorpOS's Muse and other players read too. |
| **Covers** | The picture the songs carry, or a `cover` or `folder` picture in the album's folder, shown top right while a song plays. A cover the songs carry is kept as `Music/<artist>/.media/<album>.jpg`, the way Muse keeps them, and one you put there yourself is used first. |
| **Label art** | Its own label ships with slotPlus. `Labels/GBA/slotPlus Music.png` replaces it. |
| **Saves** | Taken out, it remembers the song, where you were in it, the play order and the look. |

### Controls

Inside, every file is a step on a staircase: folders are doors, songs are notes and playlists are two notes, and a little cart climbs it. He's Yan-chan. While a song plays he dances on its step: swaying, stepping side to side, hopping and cheering. Every half a minute to two minutes of music he does something more: spins round, leaps with a flip, or puts on a pair of shades and strikes a few poses.

| Press | Does |
|-------|------|
| Left / Right | Hop down and up the stairs (faster the longer you hold) |
| Up / Down | A few steps at once, and the pointer in the More box |
| A | Play the song and the rest of its folder or playlist, or go through a door |
| B | Pause, then stop; with nothing playing, back out of the EXIT door |
| START | Play and pause |
| L1 / R1 | Previous and next song; hold to wind ten seconds at a time |
| Y (or SELECT) | Play order: in order, repeat all, repeat one, shuffle |
| Hold SELECT | Switch between the classic look and Monochrome-ish |
| X | More: Add to Playlist, Delete Playlist, Sleep Timer (10 to 90 minutes), Sort By (name, newest added, year, artist or album), Jump To (a letter) and Lid Buttons |

The volume is the handheld's own volume buttons. Shut the lid while a song plays and only the screen goes off: the music plays on, the volume buttons still work, and the handheld sleeps once the music stops. With the lid shut the shoulder buttons work too, a moment after it shuts: out of the box L1 goes back a song, R1 on a song, L2 plays and pauses and R2 changes the play order. Choose what each does (or nothing) in More → Lid Buttons: Play / Pause, Previous or Next Song, back or on 10 seconds, the volume, or the play order. For a pocket or a bag, turn on Hit Prevention at the bottom of the same page: with the lid shut, a shoulder button then works only once it has been held for half a second, so a knock does nothing. A song paused from the lid keeps the handheld awake for ten minutes, so the next press plays it again, and while the lid is shut a song that won't play is skipped over rather than stopping the music.

## Book-On, the audiobook cart

An amber Book-On cart joins Play-On on the Game Boy Advance shelf once there's a book in `Audiobooks/`. It keeps each book's place.

| | |
|---|---|
| **Books** | In `Audiobooks/`, MP3, M4B, M4A, OGG, FLAC or WAV. A folder of files is one book, its files in name order (`Disc 1`, `Disc 2` folders inside it too); a file on its own is one book. Put books in a folder named for their author and the name shows under each title; several `.m4b` files side by side in a folder are a book each. |
| **Chapters** | An `.m4b`'s own chapters; for a book of several files, each file is a chapter. |
| **Covers** | A `cover` or `folder` picture in the book's folder, or the picture its file carries. |
| **The shelf** | Books you're reading come first, the last one read at the top, then new ones, then finished ones, each with how far through it is. |
| **Label art** | Its own label ships with slotPlus. `Labels/GBA/slotPlus Books.png` replaces it. |
| **Saves** | Each book's place, speed and whether it's finished, and which book was playing. |

### Controls

| Press | On the shelf | Reading |
|-------|--------------|---------|
| A | Listen: the book from its place | Play and pause |
| START | Play and pause | Play and pause |
| Up / Down | Move (hold to scroll) | Speed: 0.8x to 2x, the voice's pitch kept |
| Left / Right | A page at a time | Back 15 seconds, on 30 (hold to go again) |
| L1 / R1 | | The chapter before (or the start of this one) and the next |
| Y | | Back to 1x |
| B | Back to the book playing | The shelf; the book plays on |
| X | More: Sleep Timer, Mark as Finished, Start Over | More, for the book playing |
| SELECT | Amber or Monochrome-ish | Amber or Monochrome-ish |

Played again after a pause of five seconds or more, a book first goes back five seconds; opened from the shelf, or after the cart has been out, ten. The Sleep Timer runs 5 to 90 minutes, or until the end of the chapter. The book's speed is kept with it. A book read to its end is marked finished and goes to the end of the shelf; opened again, it starts from the beginning.

Yan-chan, the little cart from Play-On's stairs, keeps you company. On the shelf he peeks in from the right edge while you move through the list. Open a book and he hops in, a comfy armchair slides in after him, a lamp comes up beside it, and he settles down with a book of his own: reading while yours plays, kicking his feet and turning a page now and then, and lowering it to look up when you pause. Every so often while you listen (never more than once in three minutes) he sips his tea, nods off and starts awake, or waves the lamp back on when it goes out.

As with Play-On, shut the lid while a book plays and only the screen goes off. With the lid shut, L1 and R1 go to the chapter before and the next, L2 plays and pauses, and R2 goes back 15 seconds.

## USB-C headphones

USB-C headphones or a USB DAC, in the USB-C port (through an OTG adapter if they need one), take the sound within a second of going in, and it goes back to the speaker or the headphone jack when they come out. On the RG SP this works on any BaseOS; BaseOS 1.6 brings it to every Anbernic H700 handheld. The handheld doesn't charge while they're in.

## A wired controller

A USB controller, in the USB-C port through an OTG adapter, plays alongside the built-in buttons, on the handheld or on a TV over HDMI. Plug it in or out at any time; a banner says when one is connected or unplugged. The handheld doesn't charge while it's in.

- **Buttons go by position,** as on a Game Boy Advance: the right face button is A, the bottom one B, the top one X and the left one Y, whatever they're labelled. The d-pad, the left stick and analogue triggers (as L2 and R2) all work.
- **A at the bottom?** Settings → Controls → Swap A/B and X/Y turns the controller's face buttons round. The row shows only while a controller is plugged in, and it never changes the built-in buttons.
- **No home button?** Hold SELECT + START together for the menu.
- **Controls** in Settings move the game's buttons for the controller and the built-in buttons alike.
- **Rumble** stays on the handheld, even with a rumble controller plugged in when it starts (from 3.4).
- Most controllers that work on a computer without a driver work here: Xbox-style, PlayStation, Switch-style and USB SNES-style pads among them. `Logs/slot.log` names each one it finds and the buttons it reports.
