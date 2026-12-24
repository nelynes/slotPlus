# Changelog

## [3.4.3](https://github.com/nelynes/slotPlus/releases/tag/v3.4.3)

slotPlus 3.4.3: three small fixes.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **Shrink wrap:** a new cart's film tears off in full again before the cart goes in. The sound played, but only the last moments of the animation showed.
- **Atari Lynx:** L1 is Option 1 and R1 is Option 2, as the guide says. They were the wrong way round.
- **RetroAchievements** signs in again after you change your password on the website: enter the new one in Settings and it's used straight away. It stayed on "Trying Again Soon", and a mistyped password did the same instead of saying so.
- **Check for Updates** can now find releases at a second address, so updates keep coming if slotPlus's page moves.

## [3.4.2](https://github.com/nelynes/slotPlus/releases/tag/v3.4.2)

slotPlus 3.4.2: small fixes, and a version number of its own.

**slotPlus now goes its own way.** Slot is ending support for handhelds without a 3:2 screen, and slotPlus is keeping them. From here slotPlus no longer follows Slot's releases, so its version drops Slot's number: 3.4.2, not 1.16.0-plus3.4.2. Your handheld updates as before.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **Link play:** tapping POWER no longer ends the link.
- **Volume, brightness and blue light** now work on prompts, the keyboard and the clock, and blue light on the Gamebit screen.
- **MENU held down:** closing the lid, POWER and the volume buttons no longer do nothing.
- **Prompts:** longer questions are no longer set in smaller type than short ones.
- **Gamebit:** renaming a game keeps its page on that game.
- **Fetch Missing Art:** the old label peels from the right place on Game Boy Color games in a Game Boy shell.

## [1.16.0-plus3.4.1](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.4.1)

RetroShelf's Link Account works again on handhelds where it said "Can't reach the server" straight away.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **RetroShelf linking.** The handheld's Wi-Fi address, which names it to RetroShelf, was read only at start-up, often before Wi-Fi was ready. It's now read when you press Link Account.
- **Clearer messages.** A clock that isn't set asks for the date and time first. RetroShelf turning the link down, or being busy, now says so, rather than "Can't reach the server". Each failure is written to the log with its reason.

## [1.16.0-plus3.4](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.4)

slotPlus 3.4. Still built on Slot 1.16.0. New options in Settings wear a blue dot until you've looked at them.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

### Play

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.4/.github/resources/new-in-3.4/01-play.jpg" width="100%" alt="The cart switcher open over Pokémon Yellow, and Pick for Me landing on a cart">

- **Cart switcher:** double-tap MENU in a game, or Swap Cart in the in-game menu, to swap to a recent game without the shelf.
- **Pick for Me:** SELECT + Y on a shelf spins it and lands on a random cart, unplayed ones first.
- **Rename & Delete** (Ultra; Library → Rename & Delete): tap X on a cart to rename it, hold X to delete it.
- **A game's own screen settings** (Ultra): hold SELECT on the in-game Screen page to switch between the whole shelf and this game.

### Book-On

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.4/.github/resources/new-in-3.4/02-book-on.jpg" width="100%" alt="The Book-On cart beside Play-On, and an audiobook playing with Yan-chan in his armchair">

Audiobooks from `Audiobooks/`, with chapters, speed and skip, on an amber cart beside Play-On. Yan-chan reads along.

### PokeDaisy

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.4/.github/resources/new-in-3.4/03-pokedaisy.jpg" width="100%" alt="Pokémon Platinum on PokeDaisy, and the Add Game to PokeDaisy outline cart">

- **DS games on the PokeDaisy shelf**, on PokeDaisy's own DS core, with its enhanced single-screen play.
- **Add Game to PokeDaisy:** on the PokeDaisy shelf, an outline cart lists the games on your other shelves that PokeDaisy supports, to move or copy over.

### Achievements and RetroShelf

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.4/.github/resources/new-in-3.4/04-achievements.jpg" width="100%" alt="Tetris DS's achievements in Easy Read, and the RetroShelf page">

- **DS achievements.**
- **Badges download as you play** a game that's missing them.
- **Easy Read** for the achievement list: Y swaps the printout for large type.
- **[RetroShelf](https://www.retroshelf.org):** Online → RetroShelf sends what you play, and for how long, to your RetroShelf account.

### Kid Mode and sound

- **Volume Limit, Bedtime and Wake-Up** for Kid Mode.
- **Mono Sound** (System) for one earbud.

### With BaseOS 1.6

- **Match Refresh Rate** (Screen → General): the screen runs at the game's own speed. On to start with.
- **Rumble strengths:** Low, Medium and High.

### And more

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.4/.github/resources/new-in-3.4/05-and-more.jpg" width="100%" alt="The rest of 3.4 in short">

- **Español:** System → Language.
- **Super Game Boy borders** on a TV.
- **PICO-8:** LCD3x, and Fill on the Screen page.
- **Update notice:** a blue dot and a note when an update is out (checked once a day, only when Wi-Fi is already on).
- **Update safety net:** if a new version won't start three times, the last one comes back.
- **Smoother DS sound.**
- **MENU + R2** takes a picture of the whole screen, menus included, into `Screenshots/Slot/`.

## [1.16.0-plus3.3.4](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.3.4)

Smooth Super Game Boy games.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **Super Game Boy.** Games played with the Palette on Super Game Boy, such as Pokémon Red and Blue, no longer crackle or stutter.

## [1.16.0-plus3.3.3](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.3.3)

PICO-8 games made of many carts, and a new look for the update cart.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **PICO-8 games in their own folder.** A game made of many carts can keep them all in one folder in `Games/PICO8`, such as `Games/PICO8/aw/` for Another World. The shelf shows one cart for it, the one named after the folder (`aw.p8` or `aw.p8.png`), and the game finds its other carts beside it. Deleting the cart deletes the whole folder.
- **The update cart** in Check for Updates is now a clear cyan cart labelled slotPlus.

## [1.16.0-plus3.3.2](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.3.2)

PICO-8 games can be sent from RomM.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **PICO-8 from RomM.** RomM's PICO-8 games were turned away as a system slotPlus doesn't play. They now land on the PICO-8 shelf, `.p8` and `.p8.png` alike.
- **A `Games/PICO8` folder** is made on the card like every other shelf's, so a card with no PICO-8 carts yet can take them.

## [1.16.0-plus3.3.1](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.3.1)

Check for Updates works again. 3.3's download was too big for the updater on 3.2.2 and older, which stopped part way. slotPlus Core can update over Wi-Fi again too.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **Smaller downloads.** The source code of the cores now comes as its own file, `slot-sources.tar`, on the release page, so both zips are about a third of 3.3's size.
- **Room for bigger updates.** From 3.3.1 the updater takes larger downloads and gives slow Wi-Fi more time.

## [1.16.0-plus3.3](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.3)

slotPlus 3.3, "More to Play". Still built on Slot 1.16.0. New options in Settings wear a blue dot until you've looked at them.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip. On slotPlus 3.0, replace the `System` folder by hand.

### A PICO-8 shelf

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.3/.github/resources/new-in-3.3/01-pico8.jpg" width="100%" alt="The PICO-8 shelf with Splore in the middle, and a PICO-8 cart opened to its board with fake-08 and PICO-8 sockets">

- **PICO-8 carts** (`.p8`, `.p8.png` in `Games/PICO8/`) play on [fake-08](https://github.com/jtothebell/fake-08), with their own labels, saves, save states and resume.
- **Splore and PICO-8 itself**, with `pico8_64` and `pico8.dat` in `Bios/`. Games played in Splore join the shelf.
- **Delete a cart** by holding X on it.

### armGBA, a third core

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.3/.github/resources/new-in-3.3/02-armgba.jpg" width="100%" alt="A Game Boy Advance board with three sockets in a triangle and a Game Boy board with three side by side, the armGBA chip being soldered in on each">

- **[armGBA](https://github.com/MagnominusGit/armGBA)** for the Game Boy Advance, Game Boy and Game Boy Color: faster than mGBA, with the same saves (not states).
- **Original Game Boy screens on armGBA:** Grayscale, DMG Green, GB Pocket and GB Light.
- **Sparks** when a chip is soldered onto a board.

### Trade between versions (experimental)

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.3/.github/resources/new-in-3.3/03-pokemon-link.jpg" width="100%" alt="Pokémon Red linked to Pokémon Blue, and Pokémon Ruby linked to Pokémon Sapphire">

- **Any two Pokémon games of a generation link** over Wi-Fi: Red, Blue, Green, Yellow, Gold, Silver and Crystal; Ruby, Sapphire, FireRed, LeafGreen and Emerald. Experimental: so far it has been tried on just two handhelds, so tell us how it goes.

### Getting around (Ultra)

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.3/.github/resources/new-in-3.3/04-get-around.jpg" width="100%" alt="The Default Cores page and the shelf picker">

- **Default Cores** (Settings → Play) sets the core for a whole system.
- **The shelf picker:** hold SELECT and press L1 or R1 on the shelf.

### And more

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.3/.github/resources/new-in-3.3/05-and-more.jpg" width="100%" alt="The rest of 3.3 in short">

- **Super Game Boy colours** for games made for it.
- **Achievements in the in-game menu** (Ultra).
- **Achievement sets for new games** fetched automatically (Ultra).
- **The DS at full speed** on DSperate 4.4.2, and games start in about a second.
- **PokeDaisy** games take their system's Color Correction and shader.
- **Play-On:** lid buttons for music with the lid shut, and songs listed by title.
- **Long pages scroll.**

### Fixes

- Changing a game's core no longer brings back an older resume.
- The About page shows Slot's sticker again.
- The monthly summary prints every game's name.

## [1.16.0-plus3.2](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.2)

slotPlus 3.2, "Shelf Life, Part Two": more for your carts to show off. Play-On, a music cart for your songs; stamps on the games you've beaten and mastered; the Game Boy Printer printing your screenshots and a summary of each month; a wired controller for playing on a TV; and RomM in slotPlus Ultra. New options in Settings wear a blue dot until you've looked at them.

To upgrade, use Settings → Online → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **Play-On, a music cart.** Put songs in a `Music/` folder on the card (MP3, OGG, FLAC, WAV or M4A, in folders as deep as you like, and `.m3u` playlists) and a white Play-On cart, with a label of its own, joins your Game Boy Advance games. Inside, in the spirit of the music carts sold for the GBA, every file is a step on a staircase: folders are doors, songs are notes and playlists are two, and a little cart climbs it, picking the step he stands on. Left and Right hop him down and up (faster the longer you hold them), Up and Down a few steps at once, and A plays a song and the rest of its folder or playlist, or takes him through a door. The EXIT door flies along beside him on a propeller, and a warp pipe at the top of every folder's stairs takes him straight back to the top. While a song plays a big play sign shows, he dances on its step, the notes dance with him, a ripple runs through the song's step, and Up and Down are the volume. B pauses, B again stops, and with nothing playing B takes him out of the EXIT door. START plays and pauses, L and R skip (hold to wind ten seconds at a time), Y (or SELECT) switches between in order, repeat all, repeat one and shuffle, and holding SELECT switches between the classic look and Monochrome-ish, in greys with red. X opens More, as in plorpOS's Muse: on a song, Add to Playlist puts it in a new playlist or one you have, kept as `.m3u` files in `Music/Playlists/` that Muse and other players read too; on a playlist, Delete Playlist (asked first); a Sleep Timer, 10 to 90 minutes, that pauses the music when it runs out (START restarts it); Sort By, which puts the stairs in order by name, newest added first, by year (newest first), by artist or by album, from the songs' tags (an album's songs side by side in track order, albums A to Z, and songs without the tag last), folders still first and the choice kept; and Jump To, which picks a letter and takes him to the first step under it. The album's cover shows in the top right while a song plays: the picture the songs carry (MP3, FLAC, OGG and M4A tags), or a `cover` or `folder` picture in the album's folder. A cover the songs carry is kept beside the album the way plorpOS's Muse keeps them, `Music/<artist>/.media/<album>.jpg`, so the two share covers on one card, and a cover you put there yourself is used first. Take it out and it remembers the song, where you were and the look. Shut the lid while a song plays and only the screen goes off: the music plays on (the volume buttons still work), and the handheld sleeps once the music stops.
- **Print your screenshots.** Press X on a screenshot in the viewer and the Game Boy Printer prints it in its four greys, under the game's name and over when you took it. The print is kept beside the screenshot as its own picture, torn edges and all, and shows in the viewer right after it.
- **RomM in slotPlus Ultra.** Settings → Library → RomM pairs the handheld with your RomM server (5.4.0 or later), and games you send it from RomM arrive on the card, wrapped as a gift on their system's shelf. Every system slotPlus plays can be sent, not only Slot's Game Boy, Game Boy Color and Game Boy Advance. RomM was listed for Ultra in 3.1 but wasn't in the build yet. Core leaves it out.
- **Beaten and Mastered stamps.** A game you've beaten gets a blue BEATEN stamp on a little shop sticker on its cart, and one you've mastered a red MASTERED one, as RetroAchievements counts them: beaten is every progression achievement and a win condition, mastered is every achievement. Older sets that don't mark progression can be mastered but not beaten. Sets downloaded before 3.2 are fetched once more by Download Achievement Sets to learn which achievements count. Settings → Look → Shelf Life → Beaten Stamps turns them off. Ultra only, as it has RetroAchievements.
- **A monthly summary from the Game Boy Printer.** The first time the shelf comes up in a new month, the printer prints last month: how long you played, how many games (and how many were new), the five played most with their labels and a bar each, and the achievements earned. It's kept as a picture in `Screenshots/Monthly/`. Settings → Look → Shelf Life → Monthly Summary turns it off, and Print Last Month prints it again. Play is counted by month from 3.2 on, so the first summary is for the first full month played after updating, and it needs the clock set.
- **The blue dots go once you've looked.** A blue dot beside a new option, or a menu leading to one, now disappears for good the first time you press it or rest the pointer on it for five seconds, instead of staying until the next version. In 3.2 they mark Beaten Stamps, Monthly Summary, Print Last Month, RomM and Swap A/B and X/Y.
- **Play with a wired controller.** Plug a USB controller into the USB-C port with an OTG adapter, at any time, and it plays alongside the built-in buttons: handy on a TV. Its buttons go by position, as on a Game Boy Advance (the right face button is A, the bottom one B), and its d-pad, left stick and triggers all work. A controller without a home button opens the menu with SELECT + START held together. For a controller labelled the other way (A at the bottom), Settings → Controls → Swap A/B and X/Y turns its face buttons round; it shows while a controller is plugged in and never touches the built-in buttons. A banner says when one is connected or unplugged.
- **Newer cores.** Game Gear runs on Gearsystem 3.9.27 (from 3.9.25), which draws faster and checks a save state before loading it. PokeDaisy is 1.6.2.2 (from 1.6.1): its on-screen panel comes back properly after its menus, its menus speak French, German, Italian, Spanish and Portuguese, and Oops All Eevees keeps time. mGBA picks up its latest libretro build.

### Fixes

- **Fetch Missing Art now looks in slotPlus's own art set first.** It used to ask only Slot's art server, which has the Game Boy family, so WonderSwan, Lynx, Game Gear, NeoGeo Pocket, TurboGrafx-16 and DS games went unlabelled even where our set (the one Cart Studio+ uses) had their labels. Our set comes first, and Slot's fills anything it lacks, DS box art included.
- **Download Achievement Sets no longer stops part way.** One slow answer, a moment of Wi-Fi power saving or RetroAchievements asking it to slow down used to end the whole run as "Wi-Fi Lost", until you left the page and opened it again. It now waits and asks again, for about half a minute, before giving up; and if the connection really did go, it picks up by itself ("Trying Again Soon") ten seconds after Wi-Fi is back, keeping the counts it had.

## [1.16.0-plus3.1.1](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.1.1)

Small fixes to slotPlus 3.1, in both editions. Update from Settings → Online → Check for Updates, or replace the `System` folder on your card.

### Fixes

- **X and Y on the PokeDaisy shelf and the DS.** A card whose Turbo A and Turbo B were unbound in Settings → Controls → In-Game got nothing from X and Y in PokeDaisy (no companion, no quick menu) or in a DS game. There X and Y are the game's own buttons, so they now press them whatever the turbo rows say, unless they're bound to another of the game's buttons.
- **WonderSwan games that turn on their side partway through.** Klonoa turns some stages (from 1-3) on their side and lights the WonderSwan's vertical icon, but the buttons stayed horizontal. They now turn with the stage, as in a vertical game: the D-pad is the Y pad, the face buttons the X pad, L1 is A and R1 is B. SELECT also works in horizontal games now, turning the picture upright at 2x for anyone who'd rather not turn the handheld.

## [1.16.0-plus3.1](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.1)

slotPlus 3.1, "Play or Tinker": one slotPlus with every system, in two editions. **slotPlus Core** is set up for you and just plays. **slotPlus Ultra** has every option, and is what slotPlus and slotPlus Ultra 3.0 both become. Settings are regrouped by what you're doing, and Pokémon games get a shelf of their own. Still built on Slot 1.16.0.

To upgrade, use Settings → Online → Check for Updates (Settings → System → Check for Updates on 3.0), or replace the `System` folder on your card with the one from the zip.

### Two editions: Core and Ultra

Both editions play every system: Game Boy Advance, Game Boy and Game Boy Color, WonderSwan and WonderSwan Color, Atari Lynx, Pokémon mini, Game Gear, NeoGeo Pocket and Pocket Color, TurboGrafx-16 and the Nintendo DS. A system only gets a shelf when it has games on the card, so a card with only Game Boy games looks just as it did. What sets them apart is how much there is to set up.

- **slotPlus Ultra** (`slot-plusultra.zip`) is for tinkerers: every menu and every option, RetroAchievements, RomM and Gamebit, save states with undo, screenshots, guides, shaders, overlays and bezels for every system. Everyone on 3.0 updates into Ultra, with their games, saves and settings as they were:
  - **On slotPlus Ultra 3.0,** nothing changes but the menus.
  - **On slotPlus 3.0,** Check for Updates brings you Ultra (the release's `slot-plus.zip` is Ultra under its old name), so the Game Gear, NeoGeo Pocket, TurboGrafx-16 and DS shelves are yours now too: put games in `Games/GG/`, `Games/NGP/`, `Games/TG16/` and `Games/NDS/`.
- **slotPlus Core** (`slot-core.zip`) is for people who want to put games on the card and play, closer to a real handheld: a gift for someone who won't open a menu, a handheld for a child, or for anyone who'd rather not tinker. Each system comes set up the way most people end up setting it (the bespoke cart slot for every shelf, colour correction on, Game Boy games filling the screen, 4× fast forward, games picking up where you left them), and most choices are a plain On or Off:
  - **Shelf Life** is one switch for shrink wrap, dust and wear.
  - **Screen** is one Shader row for each system, Clean or Retro.
  - **Kid Mode** is Off or One Shelf.
  - **Left out:** RetroAchievements, RomM, Gamebit, Recents and Collections, in-game save states, screenshots, guides and undo, and the finer picture settings (blue light, saturation, contrast, overlays, frame blending and bezels). The shortcuts to save and load a state, and to take a screenshot, still work.
  - Fetch Missing Art stays, for labels.
- **Switching** is in Settings → Online → Check for Updates: when you're up to date, X offers the other edition, and A installs it in place. Your games and saves stay. Going to Core starts you on Core's own settings, since most of Ultra's choices have no row in Core.

### Settings, regrouped

The top level is now **Look, Library, Play, Screen, Controls, Online and System**, grouped by what you're doing rather than by which part of slotPlus owns a setting. Nothing is stored differently, so every choice carries over. Where things went:

| On 3.0 | On 3.1 |
|---|---|
| Shelf → Theme, Wallpaper, Wallpaper Tint, Cart Slot, Game Titles, Shelf Life | **Look** |
| Shelf → Shelf Mode, Recents | **Library** |
| Shelf → Kid Mode, Kid Shelf, Kid Play Time | **System → Kid Mode** (Mode, Kid Shelf, Play Time) |
| Gameplay | **Play** |
| Gameplay → Fast Forward and Fast Forward Sound | **Play → Fast Forward**, one row: Off, 1.5×, 1.5× Sound, 2×, 2× Sound… |
| Gameplay → Resume on Insert and Resume on Power On | **Play → Resume**, one row: Off, Insert, Power On or Both |
| Tools → Gamebit, RomM, Fetch Missing Art (and Fetch Box Art) | **Library** |
| RetroAchievements | **Online → RetroAchievements** |
| System → Wi-Fi, Check for Updates | **Online** |
| System → Date & Time, Nickname, Lid Power Off, Battery Display, About | **System**, unchanged |
| Screen, Controls | Unchanged, except that a system with no games on the card no longer shows anywhere: **Screen** has a page only for the systems with games, and **Controls → Shortcuts** offers the Game Boy's palettes, the GBA's sunlight and colour correction only when there are games they act on |

**Help in the menus.** A line just above the slot says, in a sentence, what the chosen row does, on every page of Settings and in the menu in a game.

The menu in a game is otherwise as it was. The [settings guide](SETTINGS.md) lists every page and row.

### A PokeDaisy shelf

- Put Pokémon games for Game Boy Advance, Game Boy and Game Boy Color in `Games/PokeDaisy/` and they play on [PokeDaisy](https://gitlab.com/pokedaisy/pokedaisy), with its companion (party, bag, Pokédex, map, guide) on X and its quick menu on Y.
- Each game keeps its own system's cart and its own save, so moving a game between shelves keeps its progress.
- Gamebit shows the folder with all its games, and with Cart Slot set to Bespoke the shelf has a slot of its own, a meadow with daisies.
- In Ultra, its games earn RetroAchievements (softcore) from the same sets as on their own shelves. They pause while PokeDaisy's Flight Area is Anywhere, as PokeDaisy's own apps do, with a pill in the corner saying so.
- On Recents, Favorites, collections and All Games, a game from the PokeDaisy shelf wears PokeDaisy's own icon as a sticker in the corner of its label, so it can be told from the same game from its own system's shelf.
- PokeDaisy is told when slotPlus fast forwards or rewinds, so its expanded view keeps up while fast forwarding and its shortcuts stand down while rewinding.
- Based on PokeDaisy by Lidor Itzhari, as the About page now says under its sticker.

### Fixes

- **Reset did nothing.** The Reset shortcut never reached the game on any system with RetroAchievements (Game Boy, Game Boy Color, Game Boy Advance, WonderSwan, Atari Lynx, Game Gear, NeoGeo Pocket and TurboGrafx-16), whether or not you'd signed in.
- **New options are marked again.** The blue dots in Settings now mark what's new in 3.1 (the Online and Kid Mode pages, and the new Fast Forward and Resume rows) instead of 3.0's additions.

## [1.16.0-plus3.0](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus3.0)

slotPlus 3.0, "The Cart Remembers": your carts now keep a record of how they've been played. Unplayed games come shrink-wrapped, carts left alone gather dust, favourites show their wear, and every cart opens to show its insides, with your play time on a sticker. Also new: Pokémon mini, romhack patches, Kid Play Time, save backups and a printout of your achievements. Still built on Slot 1.16.0.

To upgrade, use Settings → System → Check for Updates, or replace the `System` folder on your card with the one from the zip.

### Shelf Life

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.0/.github/resources/new-in-3.0/01-shelf-life.jpg" width="100%" alt="Shelf Life: a shrink-wrapped cart, three levels of dust and three of wear">

A new page at the foot of Settings → Shelf, with three switches, all on to start, and a choice of what the clean button takes off:

- **Shrink Wrap:** a game you've never played sits on the shelf in shrink wrap: clear film that hangs a little loose around the cart, wavy at the edges, cloudy and glossy, creased where it folds, with a crimped seal along the top. Each wrapped game carries a price sticker on the film: a marked-down yellow tag, a price-gun label, a scalloped label with a stock number or a shop label. Which one, its price and its corner come from the game, so a game always wears the same sticker. The price is in the money of where the game was sold: yen (¥4,800) on a Japan-only release, euros (29,99 €) on a release for Europe only, and dollars otherwise, including when a game was sold in more than one of them. The first time you put the cart in, the film rips down the middle with a crackle of cellophane and its two halves peel away, sticker and all, before the cart goes into the slot. A game with a save on the card, or on the Recents shelf, is never wrapped.
- **Dust:** a cart left alone gathers dust: a little after two weeks, more after six, thick after three months, when it lies grey along the top edges with darker grime among the specks and fluff. The clock starts the first time the card sees the game.
- **Wear:** a cart you play a lot shows it: rubbed corners and edges, scuffs and fine scratches after 3, 8 and 25 hours. By 8 hours the label's edges have frayed and the end that goes into the slot is rubbed pale; by 25 a label corner has peeled up and folded back, a strip has torn off one edge, and the insert end is scored with scratches.
- Hold B on a cart on the shelf to wipe it clean. Dust and wear both come off: the dust starts again from that moment, and the wear builds again with more play.
- **Clean Button Resets** says what holding B takes off: **Wear** only (the dust stays), **Dust** only (the wear stays), **Both** (as it starts), or **Disabled**, where holding B does nothing.
- **Clean All Carts** wipes every cart on the card at once, dust and wear both, and opens every one still in shrink wrap (without counting it as played). It asks first: hold B for five seconds while it counts down from 5, or tap B or press A to back out; let go during the count and it starts again.

### Every cart opens

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.0/.github/resources/new-in-3.0/03-every-cart-opens.jpg" width="100%" alt="Every cart opens: the boards inside each system's cart, with play-time and achievement stickers">

- **Play time.** slotPlus counts how long you play each game (paused menus, loading and sleep don't count) and keeps it in `Saves/play_log.txt`. Press START on any cart and its board carries a small handwritten sticker with the time, with a tiny stopwatch on it; a Lynx card shows it on its back.
- **A WonderSwan board.** START on a WonderSwan cart now opens it to show its board, drawn after Bandai's own: the coin cell in its clip, the ROM with the game's name on it, the mapper, the save RAM and the band of vias over the contacts. A or B closes it. The same board shows through clear WonderSwan shells. slotPlus's own boards (WonderSwan, Lynx) are marked "2026 SlotPlus+".
- **Inside the Pokémon mini cart.** START now opens a Pokémon mini cart to its board, as it opens a WonderSwan's, drawn after a real one: one wide chip with the game's name on it, the small parts round it, and two rows of gold contacts. Its play-time and achievements stickers go low on the board, so a Pokémon mini shows its play time at last. A clear shell shows the new board through it.
- **Inside the Game Gear pak** (slotPlusUltra). START opens a Game Gear pak to its board, drawn after the real ones: one tall chip with the game's name on it, a capacitor each side, a big hole below the chip, bundles of traces and two rows of gold contacts. Its stickers go low on either side, so Game Gear games show their play time. A clear shell shows the new board through it.
- **Inside the NeoGeo Pocket pak** (slotPlusUltra). START opens a NeoGeo Pocket pak to its board, drawn after the real ones: one tall chip with the game's name on it, lettering in bare copper, and fine traces fanning down to two banks of contacts. As on the real pak, the foot with its plaques stays on, hiding most of the contacts. Its stickers sit on the left of the board, so NeoGeo Pocket games show their play time. A clear shell shows the new board through it.
- **Inside the DS card** (slotPlusUltra). START opens a DS card to its board, drawn after the real ones: the big flat chip with the game's name on it, a small eight-leg chip beside it, the capacitors along the top, and seventeen contacts on a bare strip at the foot. Its stickers sit below the big chip, so DS games show their play time. A clear shell shows the new board through it, with its contacts at the foot where they belong.
- **The back of a HuCard** (slotPlusUltra). A TurboGrafx-16 card has nothing inside to open, so START now turns it over, as the Lynx card turns, to a back printed like a real HuCard's: GAME CARD across the top, the care notes in Japanese and English, and slotPlus at the foot. Your Nickname is written on its NAME line, and its play-time and achievements stickers sit beside the Notes, so a HuCard shows its play time at last. A or B turns it back.
- **Icons on the stickers.** The play-time sticker has a tiny stopwatch printed in its top right corner, and the gold achievements sticker a tiny trophy, on every cart that shows them.
- **Achievement progress on the cart.** Press START on a game with a downloaded RetroAchievements set and a gold sticker on its back shows how far it's got, "12 / 34", or "Mastered". It's worked out from what's already on the card, with no network: what your account had earned when the set was downloaded, and what you've earned here since. With the cart open, SELECT prints the whole set on the Game Boy Printer: every achievement with its badge, title, points and description, earned ones checked (with the date, when they were earned on this card) and the rest printed faint. Up and Down scroll a long list through the sheet, and B puts it away. Each printout is also kept as a picture beside the game's screenshots, `Screenshots/<system>/<game>/<date> Achievements.png`.

### More to play and more ways to play

<img src="https://raw.githubusercontent.com/nelynes/slotPlus/v1.16.0-plus3.0/.github/resources/new-in-3.0/05-pokemon-mini.jpg" width="100%" alt="Pokémon mini carts on their own shelf">

- **Pokémon mini**, in slotPlus and slotPlusUltra. Put `.min` games in `Games/PokeMini/`; they play on PokeMini, with no BIOS needed. The cart is the little Pokémon mini cart in its own shelf, and with Cart Slot set to Bespoke the slot is the back of a blue Pokémon mini. A and B are A and B, R1 is the C button, L1 is Shake (the handheld rumbles instead of the picture shaking) and SELECT is Power; there's no Start. Settings → Screen → Pokémon mini has its own Shader and Bezel, and Full Screen, which fills the screen at 7.5x instead of 6x. Cart Studio+ makes Pokémon mini carts too.
- **Romhacks and translations.** Put a patch beside a game with the same name (`Golden Sun.ips`, `.bps` or `.ups`) and it's applied as the game loads. The game on the card is never changed. A patch made for a different version of the ROM is refused and the game plays as it is. RetroAchievements sees the patched game, so a hack only finds a set made for that hack.
- **Kid Play Time.** Settings → Shelf → Kid Play Time, shown while Kid Mode is on: Off, 15, 30 or 45 minutes, or 1, 1½ or 2 hours a day. Five minutes before the end a banner says so; when time's up the game saves and the cart comes out, and carts stay out until the next day. The parent's unlock lifts it.
- **Save backups.** Each time a game's save is replaced, the old one is kept in `Saves/Backups/<system>/` as `<game>.<time>.sav`. The newest three are kept for each game, and no more than one an hour, so a long session doesn't push out the older ones.
- **Switch between slotPlus and slotPlusUltra** from Settings → System → Check for Updates: when you're up to date, X offers the other edition from the same release, and A installs it in place. Games, saves and settings stay.
- **What's new is marked.** In Settings, a small blue dot sits beside every option added in this version, and beside each menu that leads to one, so after updating you can find what's new at a glance. The dots only ever mark the newest version's additions.
- **Nintendo DS: your name and the real time** (slotPlusUltra). The DS takes its owner's name from Settings → System → Nickname (its first ten characters), so games that greet you by name use yours. The DS clock now follows slotPlus's date, time and time zone, and is set again after loading a save state, so games that follow the day and time (Animal Crossing, Pokémon's day and night) see the real one.

### Cores and fixes

- **Nintendo DS: DSperate v3.4.1** (slotPlusUltra, from v3.3.0). Among its fixes: the DS no longer keeps running its main processor while the system sleeps, video memory is remapped incrementally, and a BIOS or firmware dump of the wrong size is refused instead of loaded.
- **Game Gear: Gearsystem 3.9.25** (slotPlusUltra, from 3.9.22), with its latest fixes.
- **gpSP updated** to its 2026-09-19 version: games that run code from video memory, several hardware-register reads, and a ROM whose data merely looks like an EEPROM save no longer losing its real save. slotPlus now asks gpSP for 65536 Hz sound by name, since gpSP's new 32768 Hz default makes its Game Boy–style sound effects fade and slide at half speed.
- **No more green border on a TV.** Over HDMI, the space around the game was filled with Slot's bright green placeholder for screens it has no bezels for yet; it's black now. The Bezel row, which couldn't change anything there, isn't offered on a TV.
- **WonderSwan games run at full speed.** Since slotPlus 2.9 they ran slow and stuttering with crackling sound: at the WonderSwan's 75 frames a second the game made 40% more sound than the handheld could play, and waited on it every frame. The Lynx's few 75-frame games had the same fault.

## [1.16.0-plus2.9](https://github.com/nelynes/slotPlus/releases/tag/v1.16.0-plus2.9)

slotPlus brought up to Slot 1.16.0, and for slotPlusUltra, RetroAchievements on three more systems and a faster Nintendo DS core. See [Slot's 1.16.0 notes](https://github.com/slot-cfw/slot/releases/tag/v1.16.0).

To upgrade, use Settings → System → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **RetroAchievements in slotPlusUltra for the Game Gear, NeoGeo Pocket and Pocket Color, and TurboGrafx-16.** Download Achievement Sets checks `.gg`, `.ngp`, `.ngc`, `.ngpc` and `.pce` games too, a gold trophy marks the ones with a set, and they earn softcore achievements like the rest. A HuCard dump with a copier's header is matched without it, as RetroAchievements does. The DS isn't covered yet.
- Carts with no label art get their title handwritten on the plastic in marker. That includes the WonderSwan and Lynx carts, which keep their gold contacts, and in slotPlusUltra the Game Gear, NeoGeo Pocket, TurboGrafx-16 and DS ones.
- Frame Blending runs on the GPU, so Ghosting works on gpSP and Gambatte too. As before, it's for the Game Boy family only.
- Nickname, a new setting under System, is the name other players see when you host a link, and link play works with Kid Mode.
- Sound plays through a USB-C audio adapter when one is plugged in. With the picture on a TV and no adapter, sound still goes to the TV.
- The Turbo Buttons setting is gone: clear Turbo A and Turbo B in Settings → Controls to turn turbo off.
- **Nintendo DS, in slotPlusUltra:** DSperate moves to v3.3.0 with its latest libretro wrapper, and DS games now skip frames the way plorpOS does, one late frame at a time. Mario Kart DS holds 57 to 60 fps on the RG SP instead of sliding to about 35 after 20 seconds or so, and going back to the shelf from a DS game no longer freezes the handheld.

## [1.15.3-plus2.8](https://github.com/nelynes/slotPlus/releases/tag/v1.15.3-plus2.8)

slotPlus brought up to Slot 1.15.3. See [Slot's 1.15.3 notes](https://github.com/slot-cfw/slot/releases/tag/v1.15.3).

To upgrade, use Settings → System → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- Auto Load State is now two settings, Resume on Insert and Resume on Power On, and a game always saves when you eject it.
- Settings are regrouped: Shelf, Gameplay, Controls, Screen, Tools, RetroAchievements and System. Wi-Fi, Date & Time, Lid Power Off, Check for Updates and About now live under System; Cart Slot stays with the shelf settings.
- Battery Display, under System, shows the battery as an icon, a percentage or both. The settings menu on the shelf shows the battery and clock in its top corners.
- The Shelf wallpaper option is now Per Shelf. A shelf or collection without its own wallpaper shows `Default.png` from `Wallpapers/`, or black. The bundled wallpapers are now `Slot.png` and `Slot Blur.png` in `Wallpapers/`, so you can delete them like any other.
- Changing Wallpaper Tint shows the shelf for a moment with the new tint.

## [1.15.2-plus2.8](https://github.com/nelynes/slotPlus/releases/tag/v1.15.2-plus2.8)

RetroAchievements for WonderSwan, WonderSwan Color and Atari Lynx games, and slotPlus brought up to Slot 1.15.2. See [Slot's 1.15.2 notes](https://github.com/slot-cfw/slot/releases/tag/v1.15.2).

To upgrade, use Settings → Tools → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **RetroAchievements for WonderSwan and Lynx.** Download Achievement Sets now checks `.ws`, `.wsc`, `.lnx` and `.lyx` games too, a gold trophy marks the ones with a set, and they earn softcore achievements like the Game Boy family. The WonderSwan's save RAM is included, and a `.lnx` game is matched without its header, as RetroAchievements does.
- Load State on Insert is now Auto Load State, with a new Power On option: carts you insert start fresh, but powering on still picks up the game you were playing. On and Off are now Always and Never. Save State on Eject is now Eject Save State.
- With Wallpaper set to None, Cart Studio's cutting mat now slides in once instead of appearing twice.
- When the update check can't reach the update info, it now says so and asks you to try again later.

## [1.15.1-plus2.7](https://github.com/nelynes/slotPlus/releases/tag/v1.15.1-plus2.7)

slotPlus brought up to Slot 1.15.1: Collections, Kid Mode, Game Boy Advance Video behind Game Boy Advance, cart clocks in your own time zone, rumble in Gambatte, ROM names with a trailing space or dot fixed at boot, slot.local, the LCD shader that fits 4:3 screens, Pikachu's voice back in Pokémon Yellow, and game titles that fade behind the collection screens. See [Slot's 1.15.0](https://github.com/slot-cfw/slot/releases/tag/v1.15.0) and [1.15.1](https://github.com/slot-cfw/slot/releases/tag/v1.15.1) notes.

To upgrade, use Settings → Tools → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- Collections take WonderSwan and Lynx games too.
- The Transparent shader stays alongside Slot's new LCD.
- Check for Updates still only offers slotPlus's own releases, for the RG SP.

## [1.14.0-plus2.7](https://github.com/nelynes/slotPlus/releases/tag/v1.14.0-plus2.7)

**RetroAchievements are back,** reworked so nothing happens behind your back and Wi-Fi stays off while you play, as in Slot.

To upgrade, use Settings → Tools → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- **Download Achievement Sets,** in Settings → RetroAchievements, checks every Game Boy, Game Boy Color and Game Boy Advance game on the card and downloads its set and badges while you watch: the game it's on, systems done, sets new and already on the card, games with no achievements, and badges. B stops it, keeping what it has. Games already on the card are skipped; X (Refresh All) asks again for every one, picking up changed sets and achievements earned elsewhere.
- **A gold trophy** on the shelf marks a game with a downloaded set, and **Achievements Ready** shows with it for three seconds when that game starts. The red RA stop sign is gone.
- **Wi-Fi stays off in games.** A game earns from its downloaded set; what you earn is kept on the card and sent from the shelf, along with the games you played, so they show on your RetroAchievements profile.
- RetroAchievements' own notices ("Unknown Emulator", "Unsupported Game Version") are no longer counted as achievements, so a ROM version RetroAchievements doesn't support gets no trophy.
- `Logs/slot.log` notes each set loaded, achievement earned and unlock sent.

## [1.14.0-plus2.6](https://github.com/nelynes/slotPlus/releases/tag/v1.14.0-plus2.6)

slotPlus brought up to Slot 1.14.0: Gambatte for Game Boy and Game Boy Color (the default on new cards; existing cards stay on mGBA, and START on a Game Boy cart switches), Game Boy audio without pops, six extra dim steps below the lowest brightness, X to take a game off Recents, smoother scrolling on big shelves, and a Tools page in Settings. See [Slot's 1.14.0 notes](https://github.com/BrandonKowalski/slot/releases/tag/v1.14.0).

To upgrade, use Settings → Tools → Check for Updates, or replace the `System` folder on your card with the one from the zip.

- WonderSwan and Lynx carts keep their own shapes, shadows and labels with Slot's faster shelf, and START on a Lynx cart still chooses how it's held.
- **RetroAchievements is switched off for now** while it's finished. Settings → RetroAchievements is greyed out, no game is tracked and nothing is sent; your account file and unlocks stay on the card for when it returns.
- Wi-Fi's settings moved with Slot's to Settings → General → Wi-Fi; Check for Updates, Gamebit and Fetch Missing Art are under Settings → Tools.

## [1.13.0-plus2.6](https://github.com/nelynes/slotPlus/releases/tag/v1.13.0-plus2.6)

**RetroAchievements** for Game Boy, Game Boy Color and Game Boy Advance games, and slotPlus brought up to Slot 1.13.0: Wi-Fi, updates over the air, Gamebit for managing the card from a browser, the on-device Cart Studio with art fetched over Wi-Fi, the clock set from network time, and a Shelf wallpaper. See [Slot's 1.13.0 notes](https://github.com/BrandonKowalski/slot/releases/tag/v1.13.0).

To upgrade, replace the `System` folder on your card with the one from the zip. After this one, Settings → Wireless → Check for Updates can do it for you.

- **RetroAchievements** for Game Boy, Game Boy Color and Game Boy Advance games (softcore, in mGBA and gpSP). Ported from Prashant Vaibhav's fork of Slot, with the official rcheevos.
  - Enter your account in Settings → RetroAchievements and join Wi-Fi. The page also has Encore, to let achievements you already have go off again, and Cheevo Mode, which is Casual. `Config/retroachievements.toml` still works by hand.
  - Earned achievements pop up as a banner in Slot's style, with the achievement's own badge and a quiet chime.
  - While the shelf sits idle on Wi-Fi, slotPlus prepares every Game Boy family game on the card, so achievements work offline. Ones earned while you play are kept on the card and sent when you're back on the shelf. A small sync mark by the clock shows when it's working.
  - A game whose set isn't on the card yet keeps Wi-Fi up until it has downloaded, for up to two minutes. Until the set is active, a small red RA stop sign sits in the corner: nothing earned then will count.
- **Updates come from slotPlus.** Check for Updates looks at slotPlus's own releases, never Slot's, so it can't swap slotPlus for plain Slot, and slotPlus and slotPlusUltra each get their own download. BaseOS updates are offered as in Slot.
- **Gamebit knows slotPlus's systems:** WonderSwan and Atari Lynx have their own pages for games, labels, bezels and saves, and the Lynx's page takes its `lynxboot.img` (slotPlusUltra adds Game Gear, NeoGeo Pocket, TurboGrafx-16 and Nintendo DS).
- **Cart Studio on the handheld** works on slotPlus's carts too, with each cart's own label shape. Fetch Missing Art finds labels for the Game Boy family; slotPlus's other systems keep their labels from Cart Studio+ or your own PNGs.
- The footer's Wi-Fi and sync marks, and the menu and keyboard legends, take each shelf's ink, so they show on the light WonderSwan and DS Lite Cart Slots.
- The Shelf wallpaper works for slotPlus's shelves: name a wallpaper after the shelf, such as `ws.png` or `lynx.png`.

## [1.12.0-plus2.5](https://github.com/nelynes/slotPlus/releases/tag/v1.12.0-plus2.5)

slotPlus brought up to Slot 1.12.0: game guides with an in-game viewer, a Reset Game shortcut, the Shimmerless shader, Saturation and Contrast, bezels made for one Scale, and Boktai's solar sensor on mGBA. See [Slot's 1.12.0 notes](https://github.com/BrandonKowalski/slot/releases/tag/v1.12.0).

To upgrade, replace the `System` folder on your card with the one from the zip.

- **Two-tone carts.** The Japanese Famicom Mini GBA carts now have their red front and muted white back, and the white shows when the cart opens to pick a core. Any game can be given a two-tone shell in `Config/cart_shell.txt` or in [Cart Studio+](https://nelynes.github.io/slotPlus-studio/).
- On slotPlus's own systems: Shimmerless is on every system's Shader list, and guides work for every system, in `Guides/WS` and `Guides/Lynx` (and in slotPlusUltra, `Guides/GG`, `Guides/NGP`, `Guides/TG16` and `Guides/NDS`). Saturation and Contrast apply to every system.
- On the Game Boy and Game Boy Color, Shimmerless comes before slotPlus's Transparent shader in the list.

## [1.11.0-plus2.4](https://github.com/nelynes/slotPlus/releases/tag/v1.11.0-plus2.4)

slotPlus brought up to Slot 1.11.0: a 1.5x fast forward speed, a Fast Forward Toggle shortcut, no more buzz in headphones after the sound stops, and the CPU left at its full fixed speed again. See [Slot's 1.11.0 notes](https://github.com/BrandonKowalski/slot/releases/tag/v1.11.0).

To upgrade, replace the `System` folder on your card with the one from the zip.

- Fast Forward Toggle is handy in slotPlusUltra's DS games, where R2, the Fast Forward shortcut's own button, is the stylus: bind the toggle to a button combo on the Shortcuts page.

## [1.10.0-plus2.4](https://github.com/nelynes/slotPlus/releases/tag/v1.10.0-plus2.4)

To upgrade, replace the `System` folder on your card with the one from the zip.

- **Nintendo DS, in slotPlusUltra.** Put `.nds` games in `Games/NDS/`. They play on DSperate, at full speed on the RG SP, and no BIOS is needed.
- **Screen layouts:** L2 swaps the main screen, and SELECT + L2 steps through Both Screens, One Screen, Full Screen, Side by Side and Picture in Picture. Each game remembers its own.
- **A stylus:** hold R2 and the D-pad moves a cursor over the bottom screen, and A touches.
- **The DS game card** has its own cart on the shelf, and with Cart Slot set to Bespoke the slot is the back of a silver DS Lite.
- **DS Lite bezels** for every layout, bundled and on by default. Your own can be one PNG, or a folder with a PNG for each layout.
- In heavy 3D scenes, DS games skip drawing the odd frame rather than slow down, and the CPU runs at full clock while one plays. DS games have no rewind, since their states are about 6 MB each.

See the [systems guide](https://github.com/nelynes/slotPlus/blob/main/SYSTEMS.md#nintendo-ds) for the controls, layouts and label art size.

## [1.10.0-plus2.3](https://github.com/nelynes/slotPlus/releases/tag/v1.10.0-plus2.3)

slotPlus brought up to Slot 1.10.0: screenshots, Scale and Frame Blending on each Screen page, a Game Boy Stretch setting, a clock set by city with daylight saving, and a Game Boy Advance Video shelf (`Games/GBAV`). See [Slot's 1.10.0 notes](https://github.com/BrandonKowalski/slot/releases/tag/v1.10.0).

To upgrade, replace the `System` folder on your card with the one from the zip.

On slotPlus's own systems:

- The WonderSwan and Lynx (and in slotPlusUltra, the Game Gear, NeoGeo Pocket and TurboGrafx-16) keep their picture as before: Scale, Stretch and Frame Blending are the Game Boy family's, and are left out of those systems' in-game menus.
- A new default wallpaper, with new stickers, in slotPlus and in slotPlusUltra.

## [1.9.0-plus2.3](https://github.com/nelynes/slotPlus/releases/tag/v1.9.0-plus2.3)

To upgrade, replace the `System` folder on your card with the one from the zip.

- Cart Slot, a new row on the General page of Settings: set it to Bespoke and the slot at the bottom of each shelf becomes the back of that system's handheld, where its carts go in.

## [1.9.0-plus2.2](https://github.com/nelynes/slotPlus/releases/tag/v1.9.0-plus2.2)

slotPlus brought up to Slot 1.9.0, with Slot 1.8.1 on the way. Both versions get everything below.

To upgrade, replace the `System` folder on your card with the one from the zip.

- Saves, save states, settings and the log reach the card as soon as they are written, and a game's own save is written every minute while it plays, so a reset or a dead battery loses far less.
- Undo Save and Undo Load: for 30 seconds after a save or a load, the in-game menu offers to undo it, under Resume. X on the state switcher does the same.
- Load State on Insert, a new row on the Gameplay page, decides whether putting a cart in loads its state. Auto Save on Eject is now Save State on Eject.
- A core that stops answering no longer freezes the handheld, and a game that crashes while loading starts you on the shelf next time instead of loading it again.
- GBA bezels on 640x480 handhelds: put .png files in `Bezels/GBA` and pick one under Settings > Screen > Game Boy Advance > Bezel.
- Game Boy games on an MBC2 cartridge, such as Kirby's Pinball Land, no longer freeze after the boot screen.
- Fast Forward can be turned off, save states are smaller, and holding Up or Down on the shelf to jump a letter at a time no longer empties it.
- The shelves follow Slot's new order: Game Boy Advance, Game Boy Color, Game Boy, then WonderSwan and Atari Lynx (and the Game Gear, NeoGeo Pocket and TurboGrafx-16 in slotPlusUltra).
- Card repair no longer hangs on a badly damaged card, and the BaseOS startup sound plays again.

## [1.11.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.11.0)

- Headphones no longer buzz a few seconds after the sound stops. slot keeps the audio device open while headphones are in. ([#163](https://github.com/BrandonKowalski/slot/issues/163))
- slot leaves the CPU at its full fixed speed again, as it did in 1.9.0. `schedutil` will have to be revisited. ([#162](https://github.com/BrandonKowalski/slot/issues/162))
- Fast Forward Toggle is a new shortcut. One press turns fast-forward on and the next turns it off. It's unbound by default. ([#164](https://github.com/BrandonKowalski/slot/issues/164))
- Fast Forward has a 1.5x speed, for games where 2x is too fast. ([#161](https://github.com/BrandonKowalski/slot/issues/161))

## [1.10.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.10.0)

- Screenshots: Press SELECT + X while you play. Once you take one, you can pick Screenshots in the in-game menu to view them. They're saved as `.png` in `Screenshots/`. ([#94](https://github.com/BrandonKowalski/slot/issues/94))
- Scale, a new row on each system's Screen page, sets how big the picture is. ([#121](https://github.com/BrandonKowalski/slot/issues/121))
- Stretch, on the Game Boy and Game Boy Color Screen pages, sets how far L1 stretches: Classic, matching GBA SP behavior of only widening, or Full Screen.
- The Default Game Boy and Game Boy Color bezels have additional versions that fit the Integer and Fit modes.
- Frame Blending can be toggled on each system's Screen page. This smooths games that flicker sprites every other frame. Mix blends each frame with the last; LCD Ghosting, on mGBA only, leaves a fading trail like the original screens. ([#66](https://github.com/BrandonKowalski/slot/issues/66))
- Date & Time takes a city instead of an offset from UTC, and moves the clock for daylight saving on its own. A new Clock row allows you to pick 24-hour or 12-hour time.
- Game Boy Advance Video carts get their own shelf when placed in `Games/GBAV`. Game Boy Player support is disabled for this shelf. ([#140](https://github.com/BrandonKowalski/slot/issues/140))
- Removed the last brightness step that turned the backlight completely off.
- Powering off or restarting closes the audio device first. ([#142](https://github.com/BrandonKowalski/slot/issues/142))
- The jumped-to letter on the shelf is drawn at the title size. ([#151](https://github.com/BrandonKowalski/slot/issues/151))

## [1.9.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.9.0)

- mGBA no longer crashes on an empty resume state, which a card repair can leave behind. Booting with that cart in the slot crashed slot every time.
- Saves, states, settings and slot's log reach the card as soon as they are written, not up to 30 seconds later. That shrinks the window in which pressing reset or the battery dying can leave the card read-only. ([#72](https://github.com/BrandonKowalski/slot/issues/72), [#144](https://github.com/BrandonKowalski/slot/issues/144))
- A game's own save is written to the card every minute while it plays. The resume state is written every 5 minutes instead of every minute.
- If a game takes slot down while it loads, slot starts on the shelf next time instead of loading it again.
- A core that stops answering no longer freezes slot. Saving waits at most 2 seconds for it, and ejecting at most 10 before slot restarts.
- Caching New Labels no longer stays up forever on a label it cannot read. After 20 seconds without progress the shelf comes up, and a label that crashes its decoder is skipped.
- GBA can use your own bezels on 640x480 devices. Add .png files to `Bezels/GBA` and pick one in Settings > Screen > Game Boy Advance > Bezel. On 720x480 devices a GBA game fills the screen, so there is no bezel.
- A card repair no longer hangs on a card too damaged to check. Each step is given up on after a time limit, the repair reports that it failed, and the device restarts.
- For 30 seconds after a save or a load, the in-game menu now offers Undo Save or Undo Load under Resume. This option is also accessible with X on the state switcher screen.

## [1.8.1](https://github.com/BrandonKowalski/slot/releases/tag/v1.8.1)

- Game Boy games on an MBC2 cartridge, such as Kirby's Pinball Land, no longer freeze after the boot screen. mGBA crashed on the first read of their save RAM; slot now builds it with upstream's fix. ([#137](https://github.com/BrandonKowalski/slot/issues/137))
- Load State on Insert, a new row on the Gameplay page, decides whether putting a cart in, or booting with one in the slot, loads its state. Auto Save on Eject is renamed Save State on Eject and only decides whether ejecting saves one.
- Holding Up or Down to jump through the shelf a letter at a time no longer empties the shelf.
- The BaseOS startup sound plays again. slot no longer takes the speaker while it boots, only once it has something to play. ([#135](https://github.com/BrandonKowalski/slot/issues/135))
- Save states and rewind are smaller: slot no longer keeps the extra space mGBA sets aside before a game finds its save chip. Metroid Fusion's states drop from 528 KB to 430 KB. ([#126](https://github.com/BrandonKowalski/slot/issues/126))
- Fast Forward can be set to Off, so holding it does nothing. ([#123](https://github.com/BrandonKowalski/slot/issues/123))

## [1.8.0-plus2.2](https://github.com/nelynes/slotPlus/releases/tag/v1.8.0-plus2.2)

slotPlus 2.2 adds a rotation picker for Atari Lynx games. Both versions get it.

To upgrade, replace the `System` folder on your card with the one from the zip.

- Atari Lynx: START on a Lynx cart turns it over to choose how the handheld is held for that game: Upright, 90CCW, 90CW or 180. The game starts upright for that hold, with the D-pad turned to match, and the choice is kept in `Config/lynx_hold.txt`.
- Atari Lynx: a game made to be held turned clockwise, such as Klax, now plays that way at full size, instead of upside down with the handheld turned the other way. SELECT switches between the chosen rotation and the picture upright.
- The card's `Labels/README.txt` and `Bezels/README.txt` cover slotPlus's systems and point to Cart Studio+.

## [1.8.0-plus2.1](https://github.com/nelynes/slotPlus/releases/tag/v1.8.0-plus2.1)

slotPlus 2.1 brings slotPlus up to Slot 1.8.0. It comes in two versions, both built from this release:

- **`slot-plus.zip`, slotPlus:** Game Boy Advance, Game Boy and Game Boy Color, plus WonderSwan and Atari Lynx.
- **`slot-plusultra.zip`, slotPlusUltra:** everything in slotPlus, plus Game Gear, NeoGeo Pocket and TurboGrafx-16.

To upgrade, replace the `System` folder on your card with the one from the zip.

### Both versions

- Everything from Slot 1.8.0, below: remappable controls, Brightness and Blue Light rows, one Palette row for the Game Boy, SD card repair and safer saving. Run-Ahead is gone from slotPlus too.
- HDMI: pulling the cable on an RG SP no longer brings the picture back squashed on the handheld's screen. Slot now takes the screen's size from the display driver, and a handheld already stuck squashed is put right the next time Slot starts.
- The In-Game controls page covers the WonderSwan and Atari Lynx. Both keep the L and R rows, since L1 and R1 are the Lynx's Option 1 and Option 2 and the WonderSwan's Y pad. In a WonderSwan game the Turbo A and Turbo B rows are called X Button and Y Button, since those buttons also work the Y pad with R1 held and the X pad in vertical games.

### slotPlusUltra

- The Game Gear, NeoGeo Pocket and TurboGrafx-16 get the In-Game controls page without L and R rows, since L1 and R1 stretch the picture there.
- The SD card repair stops the NeoGeo Pocket core first, as powering off does, so its save is written if the card still takes it.
- The Game Gear, NeoGeo Pocket and TurboGrafx-16 bezels are fitted to the screen's own size, as Slot 1.8.0 does for the Game Boy's.
- The Screen settings page scrolls, since General and the eight consoles are more rows than fit.

## [1.8.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.8.0)

- Controls are remappable. Split between three categories: In-Game buttons, Shortcuts, Shelf keys. All three are global. ([#23](https://github.com/BrandonKowalski/slot/issues/23), [#92](https://github.com/BrandonKowalski/slot/issues/92))
- The in-game menu and the shelf menu share the carousel footer, with button art legends that follow the light and dark themes. ([#102](https://github.com/BrandonKowalski/slot/issues/102), @MarkusMaribu)
- Game audio plays at 48 kHz through a filtered resampler, so high frequencies no longer fold back as grit. mGBA benefits most.
- When the SD card turns read-only, SELECT + START repairs it: slot steps aside, checks FAT32 or exFAT, and restarts. ([#72](https://github.com/BrandonKowalski/slot/issues/72), [#111](https://github.com/BrandonKowalski/slot/issues/111))
- Power off, including the shutdown after the lid has been closed for 3 minutes, no longer hangs on a black screen: the Wi-Fi driver is unloaded first, as Restart already does.
- If slot stops responding with the lid closed, a separate watcher powers off a minute after the Lid Off time.
- Run-Ahead is removed. It scrambled saves in games with a 128 KB flash chip, such as Super Mario Advance 4. May revisit in the future. ([#104](https://github.com/BrandonKowalski/slot/issues/104))
- Turbo A and Turbo B have their own rows on the In-Game controls page and can be moved off X and Y. ([#127](https://github.com/BrandonKowalski/slot/issues/127))
- Shortcuts and shelf keys take any two buttons held together, such as L1+R1. In a game the first button still reaches the game at once; the second fires the shortcut. SELECT, START and MENU only work as the first button.
- Setting a control that something else already uses shows a warning naming it, such as "Same as Fast Forward", and marks both rows with a warning triangle.
- Loading a state while a game is saving to a 128 KB flash chip no longer writes the save into the wrong half of the chip.
- The cart insertion animation no longer stutters, and a large ROM still loading after the cart seats powers the screen on to a blank panel that brightens until the game appears. ([#119](https://github.com/BrandonKowalski/slot/issues/119))
- On Anbernics with a left stick, the stick works as the D-pad. Left Stick as D-Pad on the Gameplay page turns it off. ([#106](https://github.com/BrandonKowalski/slot/issues/106), [#107](https://github.com/BrandonKowalski/slot/issues/107))
- `Labels/`, `Wallpapers/` and `Bezels/` each hold a `README.txt` with the sizes and formats they take, and the site's Shelf questions cover them too. ([#122](https://github.com/BrandonKowalski/slot/issues/122))
- On 640x480 devices a 640x480 wallpaper and a 640x480 bezel now show pixel for pixel. Both used to be scaled to 720x480 first. Bezels, including the default Game Boy and Game Boy Color ones, now reach the top and bottom of the screen. ([#122](https://github.com/BrandonKowalski/slot/issues/122))
- Brightness and Blue Light have their own rows: Settings → Screen → General on the shelf, and at the end of the in-game Screen page.
- One Palette row on the Game Boy screen page replaces the Palettes switch: Auto, then mGBA's 48 palettes. Every choice changes a running game at once, including Grayscale for plain monochrome, and SELECT + L2 / R2 step through the same list. ([#124](https://github.com/BrandonKowalski/slot/issues/124))
- slot no longer writes a full memory dump to the SD card when it crashes. The last 5 crash logs are kept.
- Power off and Restart write everything to the card before unloading the Wi-Fi driver, and give the driver 5 seconds, so a driver that hangs can no longer leave unsaved data behind.
- The resume state is not rewritten when nothing changed, and files a power cut left half-written are cleaned up at boot.
- The boot partition is only opened for writing when the boot logo changes.
- The card repair waits for a charge below 20% battery, and runs fsck until the card comes back clean instead of reporting a card it fixed as failed.
- The red card alarm no longer clears when an unrelated write succeeds, and a failed save state raises it too.
- Deleting a save state asks first: Y opens the question, X deletes and B keeps it.

## [1.7.0-plus2.0](https://github.com/nelynes/slotPlus/releases/tag/v1.7.0-plus2.0)

slotPlus 2.0 comes in two versions, both built from this release. Pick one from the release's downloads:

- **`slot-plus.zip`, slotPlus:** Game Boy Advance, Game Boy and Game Boy Color, plus WonderSwan and Atari Lynx.
- **`slot-plusultra.zip`, slotPlusUltra:** everything in slotPlus, plus Game Gear, NeoGeo Pocket and TurboGrafx-16.

To upgrade, replace the `System` folder on your card with the one from the zip. Switching between the two versions works the same way.

### Both versions

- HDMI output on handhelds with a mini-HDMI port, such as the RG SP. Plug in a TV and the shelf and games show on the TV at 1080p, with the sound there too and the handheld's screen off. Plug in or pull the cable at any time: Slot saves the game, starts again on the other screen within a few seconds and picks up where you were. Closing the lid doesn't sleep the handheld while it's on the TV.
- The README now covers both versions, with a table of the added systems and which version has each, and shows the Plus and Ultra shelves in motion. Controls, label art sizes, bezels, saves and the games that turn sideways are in a new systems guide, [SYSTEMS.md](SYSTEMS.md).

### slotPlusUltra: TurboGrafx-16

- TurboGrafx-16 HuCard games (`.pce`) get their own shelf, for the TurboExpress. Put them in `Games/TG16/`. They run on the Beetle PCE Fast core with the two-button pad. No BIOS is needed. CD and SuperGrafx games are not supported.
- HuCards are drawn as the real card: white, with gold contacts across the top over a dark textured panel, a square label in the lower half (art goes in `Labels/TG16/`, 191 px wide and up to 163 tall; it keeps its own shape, spans the card's width and sits at the bottom, so a shorter label leaves plain card above it, as on real HuCards) and a ridged grip tab at the foot. A HuCard turns end over end before it goes into the slot, so it goes in contacts first, and turns back upright when it comes out.
- The TurboGrafx-16 picture is shown at 2x and follows the width each game draws, from 256 up to the 512-wide mode. L1 stretches it to fill the screen and R1 gives it back. The Screen menu has a TurboGrafx-16 page with its own Shader (Off, LCD3x, Grid or Dot, Grid by default) and Bezel: four bundled, TG16 (a dark face with the TurboGrafx-16 logo down the left side) and PCE (the PC Engine's white case either side of the screen), each with a Wide version for games that draw 320 wide, or your own PNGs in `Bezels/TG16/`. A bundled bezel can now have a name of its own in the Bezel row, rather than Default.
- The buttons follow the TurboExpress: the left face button is II, the right one I, Start is Run and Select is Select.
- The `TG16` folders under `Games`, `Labels`, `Saves`, `States` and `Bezels` are created for you on first boot.

### slotPlusUltra: NeoGeo Pocket

- NeoGeo Pocket and NeoGeo Pocket Color games (`.ngp`, `.ngc`, `.ngpc`) get one shared shelf. Put them in `Games/NGP/`. They run on the Beetle NeoPop core, in English where a game has both languages. No BIOS is needed.
- NeoGeo Pocket carts are drawn in 1.7.0's look: a ridged cap, a wide label in a recessed frame (art goes in `Labels/NGP/`, about 246x133) and a lower band with a down arrow and SNK and NGP plaques pressed into it, their letters raised, with a dark grey default shell.
- The NeoGeo Pocket picture is shown actual size at 3x. L1 stretches it to fill the screen and R1 gives it back. The Screen menu has a NeoGeo Pocket page with its own Shader (Off, LCD3x, Grid or Simpletex) and Bezel: a bundled Default with the NeoGeo Pocket name and logo down the left side, or your own PNGs in `Bezels/NGP/`.
- NeoGeo Pocket saves go to `Saves/NGP/`. The core writes them when the game stops, so slot now stops it before powering off or restarting.
- The buttons follow the NeoGeo Pocket's layout: the left face button is its A and the right one its B. Start is Option.
- The `NGP` folders under `Games`, `Labels`, `Saves`, `States` and `Bezels` are created for you on first boot.

### slotPlusUltra: Game Gear

- Sega Game Gear games (`.gg`) get their own shelf. Put them in `Games/GG/`. They run on the Gearsystem core. No BIOS is needed.
- Game Gear carts are drawn in 1.7.0's look: grey moulded plastic tinted by the shell colour, with the raised hood and grip ridges over a squarish label (art goes in `Labels/GG/`, about 290x200), and a black default shell.
- The Game Gear picture is shown actual size at 3x. L1 stretches it to fill the screen and R1 gives it back.
- The Screen menu has a Game Gear page with its own Shader (Off, LCD3x, Grid or Simpletex) and Bezel. For the bezel there is a bundled Default, a black face with the Game Gear's green power light glowing above the screen, as well as your own PNGs in `Bezels/GG/` and the SP frame on 4:3 screens. SELECT + B / A in a game changes the Game Gear shader too.
- SELECT does nothing in a Game Gear game. Gearsystem would take it as a console reset, which the Game Gear does not have.
- The `GG` folders under `Games`, `Labels`, `Saves`, `States` and `Bezels` are created for you on first boot.

### slotPlusUltra: everything else

- The 1.7.0-plus1.1 menu freeze fix covers the Game Gear and NeoGeo Pocket too.
- On 4:3 handhelds such as the RG 35XXSP, a stretched game now fills the whole screen instead of its 3:2 window above the SP frame. This is every system but the Game Boy and Game Boy Color, which keep 1.7.0's stretch.
- The Bezel rows on every added system's Screen page now show which bezel is picked.

## [1.7.0-plus1.2](https://github.com/nelynes/slotPlus/releases/tag/v1.7.0-plus1.2)

- WonderSwan carts default to the shell the game came in: black for a WonderSwan game (`.ws`), frosted clear with the board showing for a WonderSwan Color game (`.wsc`). Before, every WonderSwan cart was clear. A shell set in `Config/cart_shell.txt` still wins.

## [1.7.0-plus1.1](https://github.com/nelynes/slotPlus/releases/tag/v1.7.0-plus1.1)

- Fixed: opening the menu froze the handheld after playing a WonderSwan or Atari Lynx game, until it was switched off.

## [1.7.0-plus1](https://github.com/nelynes/slotPlus/releases/tag/v1.7.0-plus1)

slotPlus: Slot 1.7.0 plus WonderSwan and Atari Lynx.

- Brings in everything from Slot 1.7.0, below.
- WonderSwan and Lynx carts are redrawn in 1.7.0's look: grey moulded plastic tinted by the shell colour, with light and dark themes. The WonderSwan has its oval nameplate and the bare board below its shoulder; the Lynx is the curved-lip card with its contacts behind a clear strip. Their label art sizes change a little: about 324x132 for WonderSwan and 284x190 for Lynx.
- The Screen menu has a WonderSwan page and an Atari Lynx page, each with its own Shader and Bezel. A bezel for either is your own PNG in `Bezels/WS/` or `Bezels/Lynx/`, or the SP frame on 4:3 screens.
- The Transparent shader is on both the Game Boy and Game Boy Color pages.
- WonderSwan gets LCD3x, which 1.7.0 offers for GB and GBC.
- A new Transparent screen shader for Game Boy and Game Boy Color games. It is LCD3x with the screen left unlit: light pixels let a warm, grainy backing show through instead of glaring white, and dark pixels cast soft drop shadows onto it. Pick it from the Shader row on the Game Boy or Game Boy Color page of the Screen menu, or with SELECT + B / A in a game. The idea comes from Matt Akins' Pixel Transparency shader for RetroArch; slot's version is written from scratch.

## [1.7.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.7.0)

- The slot, carts and shelf now have a skeuomorphic effect, with light and dark themes and bundled wallpapers. Huge thanks to Markus for this amazing work! ([#74](https://github.com/BrandonKowalski/slot/issues/74), @MarkusMaribu)
- An in-game menu: tap MENU to pause the game behind it. A double tap still goes straight to States.
- Favorites: Y stars a cart onto its own shelf. ([#89](https://github.com/BrandonKowalski/slot/issues/89), @diluno)
- A Recents shelf of the last 10 games, switched on from Settings -> General.
- slot remembers the shelf and cart at power off and boots back onto them. ([#53](https://github.com/BrandonKowalski/slot/issues/53))
- Per-platform bezels. Markus again! ([#77](https://github.com/BrandonKowalski/slot/issues/77), @MarkusMaribu)
- On 4:3 panels the shelf fills the screen. ([#81](https://github.com/BrandonKowalski/slot/issues/81), @diluno)
- Game Titles on the General page fades the shelf name into the selected game's name. ([#84](https://github.com/BrandonKowalski/slot/issues/84))
- A 1 frame run-ahead setting for GBA games on mGBA. ([#56](https://github.com/BrandonKowalski/slot/issues/56), @454135431515)
- Wallpaper Tint darkens your own wallpaper on the shelf.
- GBA, GB and GBC each get their own Shader and Color Correction rows. ([#83](https://github.com/BrandonKowalski/slot/issues/83), @paulocoe-creator)
- LCD3x is offered for GB and GBC games. ([#88](https://github.com/BrandonKowalski/slot/issues/88), @paulocoe-creator)
- Game Boy stretch now properly only widens the picture.
- The backlight steps follow a curve, so the low-end goes dimmer. ([#54](https://github.com/BrandonKowalski/slot/issues/54), @flo333)
- Holding a direction repeats it in menus, the clock and the shelf letter jump, but never in play.
- RG34XX uses its own chords for brightness and the menu display. ([#85](https://github.com/BrandonKowalski/slot/issues/85), @paulocoe-creator)
- The RG28XX picture is turned the way BaseOS says.
- Restart no longer hangs on a black screen: the WiFi driver is unloaded first.
- Muted play keeps its frame rate. ([#51](https://github.com/BrandonKowalski/slot/issues/51), @flo333)
- Fast-forward no longer stutters on frames that take longer than average. ([#70](https://github.com/BrandonKowalski/slot/issues/70))
- gpSP no longer crashes when a crowded boot left its JIT cache unmapped.
- Core options follow the platform that is playing. ([#82](https://github.com/BrandonKowalski/slot/issues/82))
- Card logs moved into a `Logs` folder, and the session log rotates. Card alarms are logged too.

## [1.6.0-lyx2](https://github.com/nelynes/slotPlus/releases/tag/v1.6.0-lyx2)

- WonderSwan and Atari Lynx games get their own screen shaders. The Screen menu has a WS / WSC Shader row (Off, Grid or Simpletex) and a Lynx Shader row (Off, LCD3x, Grid or Dot), and SELECT + B / A in a game changes that system's shader alone. Before, the WonderSwan shared the Game Boy's shader and the Lynx shared the GBA's.
- Each starts on the shader it was sharing, so nothing changes until you pick a different one.

## [1.6.0-lyx](https://github.com/nelynes/slotPlus/releases/tag/v1.6.0-lyx)

slotPlus: Slot 1.6.0 plus WonderSwan and Atari Lynx.

- Atari Lynx games (`.lnx`, `.lyx`) get their own shelf. Put them in `Games/Lynx/`. They run on the Beetle Lynx core.
- Atari Lynx games need `lynxboot.img`, which is not included. Put your own copy in `BIOS/`.
- Lynx carts have their own shape, a label (art goes in `Labels/Lynx/`) and a dark default shell.
- Games made to be held on their side are played with the handheld turned 90 degrees counter-clockwise, like the vertical WonderSwan games: the picture fills the screen and the D-pad follows it. Klax, Gauntlet III, Lexis and NFL Football are recognised by name, so any dump of them works. `Config/lynx_rotation.txt` sets it for any other game.
- SELECT in a Lynx game that turns flips it to the usual way of holding the handheld: the picture upright and tall with bars at the sides. Press it again to turn the handheld back. Each launch starts turned.
- The `Lynx` folders under `Games`, `Labels`, `Saves` and `States` are created for you on first boot.
- Lynx games run at their own refresh rate. The core calls it 75 frames a second, but each game sets its own, so slot reads the real rate from the game's audio and runs it at that.
- Lynx has no battery saves. Use save states.

## [1.6.0-ws3](https://github.com/nelynes/slotPlus/releases/tag/v1.6.0-ws3)

- WonderSwan games now run on automatic frameskip, like GBA and GB. The setting was being sent to the Cygne core under the wrong name and ignored, so it ran with frameskip off. Heavy scenes hold their speed better.

## [1.6.0-ws2](https://github.com/nelynes/slotPlus/releases/tag/v1.6.0-ws2)

slotPlus: Slot 1.6.0 plus WonderSwan.

- WonderSwan and WonderSwan Color games (`.ws`, `.wsc`) get their own shelf. Put them in `Games/WS/`. They run on the Beetle WonderSwan (Cygne) core.
- WonderSwan carts have their own wide shape with a stepped plug, a wide label (art goes in `Labels/WS/`), and a smoke-translucent default shell.
- The WonderSwan's Y pad is reachable: hold L1 and the D-pad becomes the Y pad, hold R1 and X / A / B / Y become the Y pad.
- Turbo and the picture-mode shortcuts are off for WonderSwan games so the shoulder buttons can act as modifiers. SELECT turns a vertical game upright and back.
- SELECT only rotates vertical games. Horizontal WonderSwan games ignore it, so they can't be turned onto a layout their buttons don't follow.
- Vertical games get their own buttons: the D-pad is the Y pad, the face buttons are the X pad, L1 is A and R1 is B. The mapping follows whether the picture is upright (SELECT) or the device is turned counter-clockwise.
- Vertical games fit the screen: the whole picture shows at 2x with black bars at the sides. GBA, GB and GBC are unchanged.
- The `WS` folders under `Games`, `Labels`, `Saves` and `States` are created for you on first boot.
- The core picker works again on GBA games.

## [1.6.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.6.0)

- Runs on the RG28XX: its panel is mounted portrait, so slot turns the picture onto it. ([#35](https://github.com/BrandonKowalski/slot/issues/35), @GamerAnim)
- Pokémon Pinball: Ruby & Sapphire rumble. mGBA now sees the game's Game Boy Player check. You still need to turn rumble on in game settings. ([#25](https://github.com/BrandonKowalski/slot/issues/25))
- A red alarm shows when the SD card turns read-only or a save fails to write.
- A new shortcut for mute: SELECT + VOL+ / VOL-. The 34XX has a fake volume wheel so VOL+ + VOL- isn't possible. ([#39](https://github.com/BrandonKowalski/slot/issues/39))
- Game Boy cartridge clocks are kept in the .sav. ([#22](https://github.com/BrandonKowalski/slot/issues/22))
- The GBA cartridge clock keeps running on gpSP while the game is off.
- Large libraries now should boot faster, and the first frame shows sooner.
- Games start faster: resting on a cart reads its ROM ahead, so big ROMs no longer wait on the SD card when you insert them.
- Wallpapers are dealt from a shuffled deck, so none repeats until all have shown.
- PNG art is turned the way its EXIF orientation tag says.
- When slot crashes it logs where, and keeps that run's log in `crash/` to attach to a bug report.
- The BaseOS startup sound no longer leaves slot silent. ([#20](https://github.com/BrandonKowalski/slot/issues/20))
- A user defined `Config/bootlogo.bmp` will take precedence over the shipped one. ([#30](https://github.com/BrandonKowalski/slot/issues/30))
- Cart shell, core and video mode files are now `.txt` instead of `.ini`, so Chrome on Windows opens them. slot renames them on first boot. ([#15](https://github.com/BrandonKowalski/slot/issues/15))
- The grid shader's lines stay even on the RG34XX and at fractional scales, and the dot shader no longer darkens a white screen as much. ([#26](https://github.com/BrandonKowalski/slot/issues/26), [#36](https://github.com/BrandonKowalski/slot/issues/36))

## [1.5.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.5.0)

- Rumble regression fixed.
- The boot logo is built to the size of the one BaseOS installed, so it fits every panel instead of only 720x480.
- Runs on the RG35XXSP: the picture fills the 4:3 screen's width and a GBA SP bezel sits underneath while a game plays.
- Screen shaders chosen per platform: Off, LCD3x, Grid or Dot for GBA, and Off, Grid or Simpletex for Game Boy and Game Boy Color.
- SELECT + B / A in game steps back and forth through the screen shaders. A game's own soft reset that holds SELECT with A or B no longer reaches it; hold A on the carousel to start a game fresh instead.
- New settings: auto save on eject, turbo buttons and rewind can each be switched off.
- Settings are grouped into Screen and Gameplay pages, and every value wraps from the last choice to the first.
- Label art is cached on the card, so the shelf no longer stutters building cart faces. New labels are cached once at boot behind a Caching New Labels screen.
- Named palettes for Game Boy games: turn on GB Palettes in the Screen settings, then SELECT + L2 / R2 in game steps back and forth through mGBA's 48 palettes.
- The speaker no longer buzzes while nothing is playing. slot lets go of the audio device after 3 seconds of silence and takes it back when sound starts. Thanks to flo333 for finding it.

## [1.4.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.4.0)

- The volume bar shows a headphones icon while they are plugged in.
- Speaker and headphones keep their own volume and mute, and switch the moment you plug / unplug.
- Settings moved from `System/` to a new `Config/` folder, so replacing `System/` on update no longer resets them. slot moves them on first boot.
- The quick menu and power menu wrap from the last item to the first, and back.

## [1.3.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.3.0)

- The SP boots to a slot logo instead of BaseOS's. slot installs `System/bootlogo.bmp` on first run and keeps the original as `bootlogo.baseos.bmp`.

## [1.2.2](https://github.com/BrandonKowalski/slot/releases/tag/v1.2.2)

- Fix for hitch in games caused by autosave. The autosave now writes to the card in the background.

## [1.2.1](https://github.com/BrandonKowalski/slot/releases/tag/v1.2.1)

- Shell colors from Cart Studio now apply to games with accented names.
- Clear GBA carts no longer show their circuit board above the label.

## [1.2.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.2.0)

- Hold X for turbo A and Y for turbo B.
- Carts on the shelf are larger, and shrink into the slot as they go in.
- Carts are drawn at their real proportions, so full label scans fit without cropping.
- Jumping a letter with Up or Down shows the letter in the slot.
- Saves now stick for games whose save is smaller than the core first reports, such as Golden Sun on mGBA.
- The seated cart no longer shows through the slot as a game starts.
- SELECT reaches the game as soon as it can no longer be the start of a shortcut.

## [1.1.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.1.0)

- Fast-forward runs several game frames per refresh, so it is properly fast, and rewind no longer records while fast forwarding.
- The About label credits BaseOS.

## [1.0.0](https://github.com/BrandonKowalski/slot/releases/tag/v1.0.0)

- Game Boy and Game Boy Color, each on its own shelf. L1 and R1 switch shelves, and carts are drawn at their own size in their own plastics.
- Two cores, mGBA and gpSP. Press START on a cart to open it and swap the chip.
- Link play between two RG SPs over WiFi: the link cable and the Wireless Adapter for Pokémon trades and Advance Wars, mGBA's link mode for Mario Kart, and Game Boy link for Tetris.
- A quick menu on the shelf for fast forward speed and sound, rumble, color correction, the date and time, and About.
- Game Boy games stretch to fill the screen with L1 and go back with R1.
- The real BIOS boot animation plays when the card has one.
- Per-cart shell colors, set in `cart_shell.ini`.
- Up and Down jump through the shelf a letter at a time.
- Your own folder layout on the card is kept, and slot runs on upstream BaseOS.

## [0.1.1](https://github.com/BrandonKowalski/slot/releases/tag/v0.1.1)

- The game holds still behind the power menu.
- Rewind records at every speed and replays exactly what happened.

## [0.1.0](https://github.com/BrandonKowalski/slot/releases/tag/v0.1.0)

- First release: a GBA-only shelf of cartridges with an insert scrape and clunk.
- The game in the slot resumes on the next boot. Closing the lid sleeps and saves.
- Save states with a switcher, rewind, fast-forward, brightness, blue light and volume.
- A power menu on a held POWER, and an About label.
