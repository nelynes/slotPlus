# slotPlus link play guide

Two handhelds running slotPlus can link over Wi-Fi as if a link cable, or the GBA's Wireless Adapter, joined them: to trade and battle Pokémon, race in Mario Kart, or play Advance Wars and Tetris against a friend.

This guide covers the Game Boy, Game Boy Color and Game Boy Advance shelves. The other shelves, PokeDaisy's included, don't link. Where everything else is, see the [settings guide](SETTINGS.md) and the [systems guide](SYSTEMS.md).

- [Trade Pokémon in five steps](#trade-pokémon-in-five-steps)
- [Before you link](#before-you-link)
- [Hosting and joining](#hosting-and-joining)
- [Pokémon: trade between versions](#pokémon-trade-between-versions)
- [Other games](#other-games)
- [While you're linked](#while-youre-linked)
- [Ending a link](#ending-a-link)
- [Kid Mode](#kid-mode)
- [If it doesn't link](#if-it-doesnt-link)

## Trade Pokémon in five steps

1. **Save in the game** on both handhelds.
2. On one handheld, hold **SELECT** and press **MENU**, then press **A** on **Host**.
3. On the other, hold **SELECT** and press **MENU**, press **Right** to **Join**, then **A**. Do this within 30 seconds of the host.
4. Once the plugs click in, go upstairs in a Pokémon Center on both, and trade or battle as you would with a cable.
5. When you're done, save in the game, then hold **SELECT**, press **MENU** and press **A** on **End Link**.

The two games don't need to be the same: Red trades with Blue, Crystal with Yellow, and Sapphire with Emerald. The rest of this guide explains each step.

## Before you link

- **slotPlus on both.** Trading between different Pokémon games needs slotPlus 3.3 or later on both handhelds. A handheld on 3.2 or older still links, but only with the very same game.
- **No internet needed.** The host makes a small Wi-Fi network of its own and the joiner connects to it, so you don't need a router or a home network. Link play is for two handhelds in the same room; it doesn't work over the internet.
- **Set a Nickname** (Settings → System → Nickname). It's the name the other handheld sees.
- **Save in the game first** when trading Pokémon. The link starts the game again from its in-game save (see [Pokémon](#pokémon-trade-between-versions)), so anything since you last saved is lost.
- **Two players, two handhelds.** A link joins one host and one joiner.

## Hosting and joining

**SELECT + MENU** in a game opens the link screen: a Game Boy Advance's link port with a plug over it.

| Button | What it does |
|---|---|
| **Left / Right** | Choose **Host** or **Join**. The screen remembers which you used last. |
| **SELECT** | The host's choice of link cable or Wireless Adapter, for the games that have both (see below). The joiner follows the host. |
| **A** | Start hosting or joining. |
| **B** | Close the link screen, or stop waiting. |

One handheld hosts and the other joins. It doesn't matter who goes first: each waits 30 seconds for the other. When they find each other, the plug drops into the port with a click and the game carries on, linked. A game may start again once while the link is set up; that's expected.

## Pokémon: trade between versions

From slotPlus 3.3, any two Pokémon games of the same generation link, as they did on real hardware. Each handheld plays its own game and its own save.

| Generation | Games | How |
|---|---|---|
| **Game Boy and Game Boy Color** | Red, Blue, Green, Yellow, Gold, Silver, Crystal | Link cable. Gold, Silver and Crystal reach Red, Blue, Green and Yellow through the Time Capsule. |
| **Game Boy Advance** | Ruby, Sapphire, FireRed, LeafGreen, Emerald | FireRed, LeafGreen and Emerald: the Wireless Adapter or the link cable, picked with **SELECT** on the link screen. Ruby and Sapphire: the link cable only. |

- **Any core.** The link always runs on armGBA, whichever core the game normally plays on. When you host or join, the game starts again on armGBA from its in-game save, and when the link ends it goes back to its own core. That's why you save in the game first, and save again before you end the link.
- **Cable or adapter.** The host picks, and the joiner follows. FireRed, LeafGreen and Emerald start on the Wireless Adapter; the host presses **SELECT** on the link screen to use the cable instead. Ruby and Sapphire only hear a host on the cable, so to trade with them, host on the cable.
- **In the game,** go upstairs in a Pokémon Center: the Cable Club for a cable link, the Union Room for the Wireless Adapter.

Trading between versions is experimental. If something goes wrong, tell us, and send `Logs/slot.log` from both cards.

## Other games

Other games link with **the same game on both handhelds**, on the core that carries their link. To change a game's core, press **START** on its cart on the shelf to open its board, move the chip with **Left** and **Right**, and press **A** to solder it in.

| Core | Links | For example |
|---|---|---|
| **mGBA** | Game Boy, Game Boy Color and Game Boy Advance games, by link cable. Both handhelds play in step. | Mario Kart: Super Circuit, Tetris |
| **gpSP** | Game Boy Advance games that use the link cable or the Wireless Adapter. | Advance Wars and Advance Wars 2 |
| **armGBA** | Its own link, for any game on it. | |
| **Gambatte** | Doesn't link; use mGBA for a Game Boy game you want to link. | |

For a link on mGBA or gpSP, both handhelds also need the same BIOS: either both have `gba_bios.bin` in `BIOS/`, or neither does.

## While you're linked

- A link badge shows in the corner: purple on the host, grey on the joiner.
- The game keeps running behind the menus, so if one player pauses, the other's game waits too.
- Fast forward, rewind, save states, Swap Cart and RetroAchievements are off until the link ends.

## Ending a link

- Hold **SELECT**, press **MENU**, and press **A** on **End Link**. The plug comes out and the other handheld shows *Your friend unplugged*.
- Taking the cart out, closing the lid or switching off also ends the link.
- If one handheld goes quiet for a couple of seconds (out of range, for example), the link ends on both.

After a Pokémon link, the game goes back to its own core from its in-game save, so save in the game before you end the link.

## Kid Mode

A handheld in Kid Mode can't open the link screen, but it can join. When another handheld hosts a game the kid's card has, an invite appears on the kid's screen with the host's nickname and the game, in a game or on the shelf. **A** joins and **B** says not now. For a Pokémon invite, any game of that generation on the kid's card can answer. The kid's game is put back as it was when the link ends.

## If it doesn't link

| Message | What it means |
|---|---|
| *No one joined, try again* | The host waited 30 seconds and no one joined, or Join found no host. Start both within 30 seconds of each other, with the same game (or, for Pokémon, games of the same generation). Ruby and Sapphire need a host on the cable. |
| *The radio did not come up* | The handheld's Wi-Fi didn't start. Try again; if it keeps happening, report it with `Logs/slot.log`. |
| *The cable came loose* / *Lost the connection* | A cable or Wireless Adapter link dropped. Keep the two handhelds closer and link again. |
| *BIOS does not match* | One handheld has `gba_bios.bin` in `BIOS/` and the other doesn't (mGBA and gpSP). |
| *No link support* | This game can't link, or can't on this shelf. |
| *Please switch to gpSP* | This game links by the Wireless Adapter, which needs gpSP: change its core on the shelf. |
| *Switch to mGBA* | Gambatte doesn't link: change the game's core to mGBA. |
| *This device has no Wi-Fi* | slotPlus can't find the handheld's Wi-Fi. |

For the link screen and everything else Slot itself does, see the [Slot user guide](https://slot-cfw.fyi/guide/linking/).
