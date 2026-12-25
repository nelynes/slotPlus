# slotPlus on Android

For 3:2 Android handhelds with a 960x640 screen: the MagicX One35 and the KONKR Pocket Advance.
Any other screen gets a message saying so. The code is upstream slot's Android port (1.17), kept
close to it so new upstream work can be merged.

- **Build:** `task apk:debug`, on a Mac or Linux, with the SDK (`ANDROID_HOME`), NDK
  30.0.15729638 (`ANDROID_NDK`), Rust's `aarch64-linux-android` target and Bun. The
  `android test build` workflow does the same on every push to `android`.
- **App ids:** a release is `com.nelynes.slotplus`. A test build is `com.nelynes.slotplus.test`,
  signed with the public `test.keystore`; never sign a release with it.
- **Files:** the SD card when there is one, otherwise `Slot` in internal storage. Games are in `Roms`
  or `Games` there (any case; `Roms` wins when it has both).
- **Log:** `Logs/slot.log` on that card or folder. It names the device, its screen, and any button
  slot has no use for, by key code.
- **WonderSwan:** `.ws` and `.wsc` games go in `WS`, beside `GBA`, `GB` and `GBC`. No BIOS is
  needed. Games made to be held sideways start that way; SELECT turns the picture upright. The core
  is Beetle Cygne, built from `cores/cygne`.
- **Telling them apart:** the Pocket Advance calls itself an "ARBOR GT78-VN". A handheld slot does not
  recognise is named in the log; add it to `crates/slot/src/android_device.rs`.
- **MENU:** the round button on the Pocket Advance. On the One35, the extra shoulder on its top edge,
  except in a sideways game, where that is the right shoulder. A click of its stick is MENU anywhere,
  and so is its back button, though Android may take a hold of that to go home. A tap opens the menu
  and holding it for a second goes back to the shelf.
- **Sideways games** (WonderSwan and Lynx) are laid out for how each handheld is turned, whichever
  way the game was made to be held:

  | | Pocket Advance | One35 |
  |---|---|---|
  | Turned | counter-clockwise | clockwise |
  | Directions | D-pad | right-hand D-pad (or the left) |
  | WonderSwan X1 (left) | R2 | B |
  | WonderSwan X2 (top) | R1 | Y |
  | WonderSwan X3 (right) | SELECT | X |
  | WonderSwan X4 (bottom) | START | A |
  | WonderSwan A, B | A, B | left, right shoulder |
  | Lynx A, B | SELECT, START (or A, B) | X, A (hold Y, B for turbo) |
  | Lynx Option 1, 2 | R1, R2 | left, right shoulder |
  | START (Pause on the Lynx) | Y | START |
  | SELECT (stands the picture up) | X | SELECT |
  | Fast forward, rewind | L1, L2 | R2, L2 |

  Stood up, a game goes back to its usual buttons. Any other handheld keeps the usual buttons for a
  sideways game too, to be set by hand in Settings. The One35's shoulders, turned, are the extra ones
  on its bottom and top edges, which are also L1 and R1. `SLOT_DEVICE="Pocket Advance"` or
  `"One35"` lays them out the same way in a build for a computer.
- **Pokémon mini:** `.min` games go in `PokeMini`. No BIOS is needed; the core has a free one, and
  uses `BIOS/bios.min` if it is there. L1 is Shake, R1 is C and SELECT is Power. Its saves are
  `Saves/<game>.eep`, as in slotPlus. The core is PokeMini, built from `cores/pokemini`.
- **Atari Lynx:** `.lnx` and `.lyx` games go in `Lynx`. They need the console's boot ROM at
  `BIOS/lynxboot.img`, which is not included. L1 and R1 are Option 1 and 2 and START is Pause. A
  game made to be held on its side fills the screen that way, and SELECT stands it up.
  `Config/lynx_rotation.txt` can say how a game is turned, as in slotPlus. The core is Beetle Lynx,
  built from `cores/lynx`.
- **Cart switcher:** a double tap of MENU in a game, or Swap Cart in its menu, shows the last six
  games over the paused one. A swaps to the chosen one and B goes back. Settings → Controls →
  Shortcuts → Double-Tap MENU gives the double tap back to States.
- **Pick for Me:** SELECT + Y on a shelf spins it and lands on a random cart, unplayed ones first.
- **Picture:** Settings → Screen has a page for each system with games on the card: Shader, Bezel,
  Size, Frame Blending, Palette and Color Correction, with Saturation and Contrast for the whole
  screen under General. The same page is under Settings in a game's menu. There, holding SELECT for
  3 seconds gives the game settings of its own, and again drops them. They are in
  `Config/game_screen/<system>/<game>.txt`.
- **RetroArch shaders:** GLSL presets (`.glslp`, or a single `.glsl`) in `Shaders`, or in
  `Shaders/<system>` for one system, come after slot's own in the Shader setting. The newer
  `.slangp` ones need a compiler slot doesn't have. `crates/slot-gfx/src/chain.rs` runs them, and
  `cargo run -p slot-gfx --features host --example shader_check -- picture.png out preset...` tries
  presets on a computer. Of the 623 in https://github.com/libretro/glsl-shaders, 547 draw there.
  The rest have mistakes that OpenGL ES doesn't let through, or need textures that aren't PNGs. A
  preset that can't be drawn says why in the menu, and the game shows without one. `Logs/slot.log` has
  more. Files a preset names are also looked for beside it and in `shaders` beside it, for a preset
  copied without its folders.
- **Bezels:** PNGs in `Bezels/<system>`. `card/Bezels/README.txt` has the sizes.
- **armGBA:** a third core on the boards of Game Boy, Game Boy Color and Game Boy Advance games, picked
  as the others are: START on the cart, then the D-pad, with armGBA in the top socket of a Game Boy
  Advance board. mGBA and Gambatte are still the defaults. It is version 2.1.1 (since renamed arqGBA),
  built from `cores/armgba` with slotPlus's two patches. Link play stays on mGBA and gpSP. Its Auto
  palette runs a Game Boy game on a Game Boy Color, so going between Auto and the others shows when
  the game is started fresh, by holding A on the cart.
- **Cart boards:** START opens a WonderSwan or Pokémon mini cart to its board, and turns a Lynx card
  over. The time played is on a sticker there, and on a gold one how far the achievement set has got.
- **Shelf Life:** as in slotPlus 3.4.3, a game never played is in shrink wrap that tears off as it goes
  in, a cart left alone gathers dust, a well-played one wears, and a beaten or mastered game has a
  stamp. A game with a save or a state on the card is never wrapped. Holding B wipes a cart.
  Settings → General → Shelf Life turns each off. Play time is in `Saves/play_log.txt`, which slotPlus
  reads too. The monthly summary isn't here yet.
- **RetroAchievements:** Settings → Tools → RetroAchievements takes a username and password, and
  Download Achievement Sets gets the sets for the games on the card. Every system
  earns, in casual mode, on every core and offline too. A gold trophy on the shelf marks a game with
  a set. The list is Achievements in a game's menu, or SELECT on a cart opened with START.
  Achievements are sent as they are earned. With no connection they are kept on the card and sent
  when it returns, in a game or on the shelf. How it works, and the file on the card, are in
  `crates/slot-achievements/README.md`.
