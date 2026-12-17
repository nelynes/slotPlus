# slotPlus settings guide

Where everything is in Settings from slotPlus 3.1, what moved from 3.0, and how the two editions, **slotPlus Core** and **slotPlus Ultra**, differ.

MENU opens Settings on the shelf, and the in-game menu in a game, as in Slot. A line just above the slot says what the chosen row does.

- [Which edition is for you?](#which-edition-is-for-you)
- [Where things moved in 3.1](#where-things-moved-in-31)
- [Every page in Ultra](#every-page-in-ultra)
- [What Core keeps, simplifies and leaves out](#what-core-keeps-simplifies-and-leaves-out)

---

## Which edition is for you?

Both editions play every system slotPlus has: Game Boy Advance, Game Boy and Game Boy Color, WonderSwan and WonderSwan Color, Atari Lynx, Pokémon mini, Game Gear, NeoGeo Pocket and Pocket Color, TurboGrafx-16 and the Nintendo DS, plus the PokeDaisy shelf. A system only gets a shelf when it has games on the card. Both have the carts, Shelf Life, play time, HDMI, the cart slots and everything else you see on the shelf. They differ in how much there is to set up.

| | **slotPlus Core** | **slotPlus Ultra** |
|---|---|---|
| **For** | Putting games on the card and playing. A gift, a child's handheld, or anyone who'd rather not open a menu. | Tinkerers: everyone who wants every option. |
| **Setup** | Each system comes set up for you. Most rows are a plain On or Off. | Every option, set the way Slot sets it. |
| **RetroAchievements** | No | Yes |
| **RomM and Gamebit** | No | Yes |
| **RetroShelf** | No | Yes |
| **Save states, screenshots, guides in a game** | The save, load and screenshot shortcuts only | The full in-game menu, with undo |
| **Picture** | One Shader row per system: Clean or Retro | Shaders, overlays, frame blending, bezels, scale, stretch, blue light, saturation and contrast |
| **Download** | `slot-core.zip` | `slot-plusultra.zip` |

**Not sure?** Ultra is what slotPlus has always been, and what you get if you're updating from 3.0. Core is for handing someone a handheld that just plays.

**Switching** works over Wi-Fi: in Settings → Online → Check for Updates, when you're up to date, X offers the other edition and A installs it in place. Or replace the `System` folder on your card with the one from the other zip. Your games, saves, save states, labels and wallpapers stay either way. Going to Core starts you on Core's own settings, since most of Ultra's choices have no row there.

---

## Where things moved in 3.1

3.1 groups Settings by what you're doing rather than by which part of slotPlus owns a setting. The top level used to be Shelf, Gameplay, Controls, Screen, Tools, RetroAchievements and System. It's now:

**Look · Library · Play · Screen · Controls · Online · System**

Nothing is stored differently, so every choice you made on 3.0 carries over.

| You're looking for | On 3.0 it was in | On 3.1 it's in |
|---|---|---|
| Theme, Wallpaper, Wallpaper Tint | Shelf | **Look** |
| Cart Slot, Game Titles | Shelf | **Look** |
| Shelf Life (shrink wrap, dust, wear) | Shelf | **Look → Shelf Life** |
| Shelf Mode, Recents | Shelf | **Library** |
| Gamebit, RomM, Fetch Missing Art, Fetch Box Art | Tools | **Library** |
| Kid Mode, Kid Shelf, Kid Play Time | Shelf | **System → Kid Mode**, as Mode, Kid Shelf and Play Time |
| Fast Forward, Rewind, Rumble, Left Stick as D-Pad | Gameplay | **Play** |
| Fast Forward Sound | Gameplay, its own row | **Play → Fast Forward**: the sound is part of the speed (Off, 1.5×, 1.5× Sound, 2×, 2× Sound, up to 6× Sound) |
| Resume on Insert, Resume on Power On | Gameplay, two rows | **Play → Resume**, one row: Off, Insert, Power On or Both |
| Wi-Fi | System | **Online** |
| RetroAchievements | Its own top-level page | **Online → RetroAchievements** |
| Check for Updates | System | **Online** |
| Date & Time, Nickname, Lid Power Off, Battery Display, About | System | **System** |
| Shaders, bezels and the rest of the picture | Screen | **Screen**, which now only shows a page for systems with games on the card |
| Palette, sunlight and colour-correction shortcuts | Controls → Shortcuts | **Controls → Shortcuts**, shown only when the card has games they act on |
| Button mapping and shortcuts | Controls | **Controls**, unchanged |

The in-game menu (MENU in a game) hasn't changed, except that it has the same line of help.

---

## Every page in Ultra

### Look

How the shelf looks.

- **Theme**
- **Wallpaper**, and **Wallpaper Tint** once a picture is the wallpaper. With Wallpaper set to Shelf, a picture named after a shelf (`ws.png`, `lynx.png`, `pokemini.png`, `pokedaisy.png`, `gg.png`, `ngp.png`, `tg16.png`, `nds.png`, `pico8.png`) shows on that shelf.
- **Cart Slot:** Slot's own, or Bespoke, where each shelf's slot is the back of that system's handheld.
- **Game Titles**
- **Shelf Life:** Shrink Wrap, Dust, Wear, Beaten Stamps and Monthly Summary (each On or Off; the stamps mark games you've beaten or mastered in RetroAchievements, and the summary prints last month's play at the start of each month), Print Last Month, Clean Button Resets (what holding B on a cart takes off: Wear, Dust, Both or Disabled), and Clean All Carts.

### Library

How games are arranged on the shelf, and how they and their art reach the card.

- **Shelf Mode** and **Recents**
- **Rename & Delete** (off until you turn it on): on a system's own shelf, tap X to rename the cart in front, or hold X for three seconds to delete it (a reminder fades in at the top right when you rest on a cart). A new name changes only what the cart is called on the shelf and where it sorts; the game's file and its save keep their names. Clear the name to give the cart its own back. Deleting asks first (A to delete, B to keep), then takes the game and its save states off the card; its save stays. Not in Kid Mode, or on Recents, Favorites or a collection.
- **Fetch Missing Art** (labels), and **Fetch Box Art** for the DS
- **Gamebit:** manage the card from a browser
- **RomM:** pair with a RomM server

Gamebit, RomM and the fetch rows need Wi-Fi, so a handheld without it doesn't show them.

### Play

How games play.

- **Fast Forward:** Off, 1.5×, 2×, 3×, 4× or 6×, each with or without sound
- **Rewind**
- **Rumble:** On or Off; from 3.4, on BaseOS 1.6 or later, Off, Low, Medium or High, as strong as the game asks within that
- **Left Stick as D-Pad**
- **Resume:** when a game picks up where you left it: Off, when a cart goes in (Insert), when the handheld starts (Power On), or Both; holding A on a cart for half a second starts it from the beginning anyway (its in-game save is kept), except in a locked Kid Mode
- **Default Cores** (Ultra, on the shelf): one row for each system with games and more than one core, to play every cart of that system on one core, those on the card and those added later. It asks before it changes them; a single cart can still be changed on its own board

### Screen

- **General:** Brightness, Blue Light, Saturation and Contrast; from 3.4, on BaseOS 1.6 or later, **Match Refresh Rate** (Ultra, off to start with, experimental): while a game plays, the screen runs at that game's own refresh rate (59.73 Hz for the Game Boy family, for example) rather than its usual one, so every frame is shown once and the game runs at its true speed. The Lynx, WonderSwan and Pokémon mini are faster than the screen can safely go and keep its usual rate, as does a TV over HDMI
- A page for each system with games on the card:
  - **Game Boy Advance:** Shader, Overlay, Color Correction, Frame Blending, Bezel, Scale
  - **Game Boy Color:** the same, plus Stretch
  - **Game Boy:** the same as Game Boy Color, plus Palette (Auto, Super Game Boy for games made for it, then the palettes)
  - **WonderSwan, Atari Lynx, Game Gear, NeoGeo Pocket, TurboGrafx-16, Nintendo DS:** Shader and Bezel
  - **Pokémon mini:** Shader, Bezel and Full Screen
  - **PICO-8:** Shader (Off, LCD or Shimmerless) and Fill (from 3.4: a game not yet sized with L1 or R1 starts filling the screen's height, still square; in a game, the Stretch row is Fill for that game, the same as L1 and R1)

In a game, SELECT + B / A steps through that system's shaders. The [systems guide](SYSTEMS.md) has what each system's page offers.

### Controls

- **Shelf** and **Collections:** the buttons on the shelf
- **Shortcuts:** Double-Tap MENU (Cart Switcher or States; new in 3.4, Ultra), and the in-game shortcuts (save and load a state, reset, rewind, fast forward, screenshot, guide, brightness, blue light, colour correction, palette, shader and the sunlight sensor). The palette shortcuts show only with Game Boy games on the card, sunlight only with Game Boy Advance games, and colour correction only with games from the Game Boy family
- **In-Game:** where each of the game's buttons sits, for every system, including Turbo A and Turbo B
- **Swap A/B and X/Y:** shown only while a wired controller is plugged in. Turns the controller's face buttons round, for one with A at the bottom; the built-in buttons are never swapped. See [A wired controller](SYSTEMS.md#a-wired-controller)

### Online

Everything that needs the network.

- **Wi-Fi:** on or off, and the network to join
- **RetroAchievements:** Username, Password, Cheevo Mode, Encore, and Download Achievement Sets (X there refreshes them all). See [the RetroAchievements notes](crates/slot-achievements/README.md).
- **RetroShelf:** Link Account shows a code and a QR code; approve it on [RetroShelf](https://www.retroshelf.org) from your phone or computer. Once linked, each game you play (from going in to coming out, counting only the time it's running, a minute or more) is kept on the card and sent from the shelf whenever Wi-Fi is on. Send Play turns sending off and on, Status shows what's waiting, and Unlink signs the handheld out.
- **Check for Updates:** updates to the newest slotPlus, and offers the other edition. The version it replaces stays on the card in `System.previous`; if the new one doesn't get as far as the shelf in three starts, slotPlus puts the previous version back and says so. From 3.4 the shelf also looks for a newer version by itself, once a day, when Wi-Fi is already on: if one is out, Online and Check for Updates get a blue dot until you open Check for Updates, and a toast says "Update available" (once a day at most, three times for each version). It never turns Wi-Fi on or downloads anything by itself.

### System

The handheld itself.

- **Kid Mode:** Mode, Kid Shelf (which shelf Kid Mode shows), Play Time (a daily limit, from 15 minutes to 2 hours), Volume Limit (the loudest the volume goes: 80, 70, 60 or 50%), Bedtime (no play from 6:00 pm to 11:00 pm, in 15-minute steps) and Wake-Up (when play can start again, 5:00 to 10:00 am). At bedtime a game saves and its cart comes out, with a warning five minutes before, as when Play Time runs out. Bedtime needs the clock set. New in 3.4
- **Date & Time**
- **Nickname:** your name for link play, the back of a HuCard and the DS
- **Language** (3.4): the language of slotPlus's menus, once the card has one besides English (Spanish comes with slotPlus). Left/Right picks one and A confirms it; slotPlus then starts again in it. To translate slotPlus yourself, see `Languages/README.txt` on the card
- **Lid Power Off**
- **Mono Sound:** both ears hear the same sound, for one earbud or one good ear. New in 3.4
- **Battery Display**
- **About**

### In a game (MENU)

Resume, Undo Save, Undo Load, Undo Reset, States, Swap Cart (3.4, Ultra), Screenshots, Guide, Achievements (Ultra, for a game with a set: the set's printout), Settings (Screen, Gameplay and Controls for the game you're playing) and Exit Game.

On the in-game Screen page (Ultra), hold SELECT for three seconds to change this game's screen alone: its shader, scale, aspect, bezel, overlay, frame blending, palette and colour correction. A note along the top says whether changes reach the whole shelf or only this game. Hold SELECT again to put the game back on its shelf's settings. Brightness, blue light, saturation and contrast stay the handheld's.

**Swap Cart** (3.4, Ultra), or a double tap of MENU, opens the cart switcher over the paused game: the Recents shelf (even when Recents isn't shown on the shelf), starting on the far left with your most recent other game, as far as the sixth. Left and right choose and B goes back. Rest on a cart for a moment and a picture of where it would pick up fades in behind the shelf: the game as you left it when its cart last came out (shown only when a cart going in resumes, and only for a cart ejected on 3.4 or later). A swaps: the game you're playing saves and its cart ejects, the shelf slides along to the one you chose, and it goes in. With Bespoke cart slots, the old system's slot slides down out of sight as the new one's slides up. Afterwards the game sits on its own system's shelf, as if you'd put it in from there. It isn't offered during a link, or in a locked Kid Mode, where MENU takes the cart out. A double tap inside the in-game menu, or with no other game to swap to, still opens States, and Controls → Shortcuts → **Double-Tap MENU** gives the double tap back to States everywhere.

### The blue dots

A small blue dot marks every row that's new in this version, and every row on the way to one. A dot goes for good once you press its row, or rest the pointer on it for five seconds. In 3.4 they mark Kid Mode's Volume Limit, Bedtime and Wake-Up, Mono Sound (System), Swap Cart in the in-game menu, and Double-Tap MENU (Controls → Shortcuts).

---

## What Core keeps, simplifies and leaves out

Core is Ultra with the setting-up done for you. Its menus follow the same Look, Library, Play, Screen, Controls, Online and System layout, with fewer rows.

**Set for you.** These have no row in Core, and are set the way most players end up with them:

- Dark theme, game titles shown, and the Bespoke cart slot on every shelf, with Core's own wallpaper on each shelf
- Fast forward at 4×, without sound
- Resume on both a cart going in and the handheld starting up. To start a game from the beginning instead (its in-game save is kept), hold A on its cart for half a second.
- Game Boy and Game Boy Color filling the screen; Pokémon mini at Full Screen
- Bezels off
- Battery shown as an icon, and the handheld switching off a minute after the lid is shut
- The monthly summary printed at the start of each month
- Rumble on, and the left stick working as the D-pad
- The solar sensor (Boktai) at full sun

**Made simpler:**

- **Shelf Life** is one switch for shrink wrap, dust and wear, starting On. Holding B on a cart still cleans it.
- **Kid Mode** is Off or One Shelf.
- **Screen** has one Shader row for each system with games on the card: **Clean** (sharp pixels) or **Retro** (the look of the handheld's own screen, with Game Boy and Game Boy Color pixels you can see through), starting on Retro. Color Correction stays an On/Off row for the Game Boy Advance and Game Boy Color, and Palette stays on the Game Boy page.

**Kept as in Ultra:** Rewind, Brightness, Kid Shelf, Play Time, Volume Limit and Bedtime, Mono Sound, Fetch Missing Art, the In-Game button mapping, the shortcuts to save and load a state, rewind, fast forward, take a screenshot, change the brightness and change a Game Boy's palette, Wi-Fi, Check for Updates, Date & Time, Nickname, Language and About.

**Moving to Core** starts every row Core shows where Core starts it. The clock, Wi-Fi, brightness, volume, Nickname, favorites and the game in the slot carry over, and your games, saves, save states and labels are never touched. Moving back to Ultra keeps the settings you had in Core.

**Left out:** RetroAchievements (and with it the Beaten and Mastered stamps), RomM, Gamebit, Recents and Collections, the in-game States, Screenshots, Guide and Undo rows, a game's own screen settings, Wallpaper Tint, Clean All Carts, Blue Light, Saturation, Contrast, Overlays, Frame Blending, Bezels, the GBA's Scale, and the shortcuts for reset, fast-forward toggle, guide, blue light, colour correction, shader and sunlight.
