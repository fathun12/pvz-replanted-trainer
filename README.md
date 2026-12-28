# PvZ Replanted Trainer

A small external trainer for the Steam version of **Plants vs. Zombies: Replanted** (64-bit, Unity IL2CPP), written in Rust with a native Windows UI.

> Intended for offline, single-player use only. Not compatible with *Plants vs. Zombies GOTY*.

## Screenshots

<p align="center">
  <img src="assets/preview1.jpg" alt="Trainer next to the game's Steam library page" width="49%">
  <img src="assets/preview2.jpg" alt="Trainer running alongside a level" width="49%">
</p>

<p align="center">
  <img src="assets/preview3.jpg" alt="Trainer window, Main tab" width="360">
</p>

## Features

### Main

| Control | Feature | Description |
|---|---|---|
| F1 | Sun | Unlimited (9990), a custom amount, or a x2 to x6 multiplier on collected sun |
| F2 | Coins | Unlimited (9,999,990) or a custom amount as shown in the shop |
| F3 | No cooldown | Seed packets and timed plants are ready almost immediately, and sleeping mushrooms wake up |
| F4 | Damage | Multiplies damage to zombies by 1.5, 2, 3, 4, or 5, or kills in a single hit (Instant kill also covers Wall-nut Bowling) |
| F6 | Invincible plants | Blocks bites, crushing, and catapult projectiles. A Zomboni that runs into a plant is destroyed |
| F11 | Game speed | Multiplies the in-game speed by 1.5, 2, 3, 4, or 5 |
| Right-drag | Move plants | Drag a plant to another tile, including Lily Pads in the pool. Pumpkins move with the plant inside |
| Alt+3 | Clear lawn | Removes graves, Doom-shroom craters, and Zomboni ice trails |
| Ctrl+Shift+4 | Immortal mowers | Lawn mowers are not used up |

### Extra

| Control | Feature | Description |
|---|---|---|
| F9 | Free planting | Plants cost no sun |
| F10 | Plant anywhere | Ignores placement rules inside the lawn grid |
| Ctrl+Shift+1 | Rapid fire | Shooting plants attack x3, x5, x7, x9, or x15 as often. Each plant keeps its own shot pattern, such as two peas for Repeater and four for Gatling Pea |
| F7 | Auto collect | Collects sun and coins automatically |
| F8 | Remove fog | Clears the fog on foggy levels |
| Ctrl+4 | Refill mowers | Refills lanes that have no lawn mower |
| Ctrl+Shift+5 | More sun drops | Sun falls x2, x3, x5, or x10 as often |
| Ctrl+Shift+6 | Swap bullets | Changes plant projectiles to the type you choose |
| Ctrl+7 | Fast conveyor | Conveyor belt cards arrive and slide much faster |
| Ctrl+8 | Pick card | New conveyor belt cards are the type you choose, including Explode-o-nut and Giant Wall-nut in Wall-nut Bowling |

### Zombies

| Control | Feature | Description |
|---|---|---|
| F5 | Freeze zombies | Zombies stop advancing while their walk animation keeps playing |
| Ctrl+2 | Slow zombies | Slows zombies down |
| Middle click | Spawn zombie | Spawns the selected zombie type on the tile under the cursor |
| Ctrl+1 | Kill all | Kills every zombie on the lawn except the boss |
| Ctrl+3 | Hypnotize all | Turns zombies to your side. Some special zombies are skipped |
| Ctrl+5 | Hold waves | Stops the next wave from arriving |
| Ctrl+6 | Next wave | Calls the next wave right away |
| Alt+7 | Auto battle | Calls waves and kills zombies automatically, except the boss. Game speed is limited to x2 |

### Mini games

| Control | Feature | Description |
|---|---|---|
| Ctrl+9 | Reveal vases | Shows what is inside every vase in Vasebreaker |
| Ctrl+0 | Beghouled score | Sets the score to 75 in Beghouled and Beghouled Twist. If the level does not end right away, make one match |
| Alt+6 | Invincible zombies | Zombies take no damage, for I, Zombie. Overrides Damage while on |

| Ctrl+Shift+7 | Unlock all modes | Permanently opens Mini-games, Puzzle, and Survival by marking Adventure as finished and their levels as won. Endless scores are not changed |

For Slot Machine and I, Zombie, use F1 (Sun).

### Zen

| Control | Feature | Description |
|---|---|---|
| Alt+1 | Zen Garden stock | Keeps fertilizer and bug spray at 20, chocolate and tree food at 10, for items you already have |
| Alt+2 | Grow plants | Makes every Zen Garden plant fully grown |
| Alt+4 | Grow tree | Grows the Tree of Wisdom 10 times. Use only on the Tree of Wisdom screen |
| Alt+5 | Unlock shop | Unlocks upgrade plants, garden items, and all seed slots |
| Alt+8 | Stinky stays awake | Stinky never falls asleep |
| Alt+9 | More presents | Presents drop x5, x10, or x50 as often |
| Alt+0 | Care for all | Takes care of every Zen Garden plant at once |
| Ctrl+Shift+2 | Fast coins | Zen Garden plants produce coins much faster |
| Ctrl+Shift+3 | New plant gifts | Presents give plants you do not own yet |

**Instant win** is the button in the header. It completes the current level.

- Click a row to toggle a feature or run an action, or press its hotkey.
- **Move plants** and **Spawn zombie** must be toggled on before using the mouse controls.
- For Sun and Coins with a custom amount, press Enter to set it once, or toggle on to lock it.
- Hotkeys are global. While the trainer is open, F1 to F11, Ctrl+0 to Ctrl+9, Alt+0 to Alt+9, and Ctrl+Shift+1 to Ctrl+Shift+7 are not passed to other applications.
- Instant win waits until the game is unpaused before it runs.
- The trainer reconnects automatically when the game is restarted. Toggles are reset.
- Closing the trainer normally restores the patched game code, so it can be reopened while the game is running.

### Instant win in Survival

- One press is not enough. Survival needs several presses, one for each stage.
- The camera sometimes scrolls too far to the right. This is a known bug.
- **Play the final stage yourself.** If you finish Survival with Instant win, the game does not record the win.

## Requirements

- Windows 10 or 11
- Plants vs. Zombies: Replanted (Steam), running as `Replanted.exe`

## Building

You need [Rust](https://rustup.rs/) (edition 2024, 1.85 or newer) and the Microsoft C++ Build Tools.

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release
```

The executable, `pvz-replanted-trainer.exe`, is written to the `release` folder under `target\`.

## Usage

1. Start the game.
2. Run `pvz-replanted-trainer.exe`. The status shows `Connected` (`Terhubung`) once the trainer is attached.
3. Enter a level and enable the features you want.

The interface is available in Indonesian and English. Use the ID / EN button in the header to switch. The choice is remembered.

## Project Structure

```
src/
  main.rs
  logic/
    process/   process lookup, handles, memory access
    scan/      signature (AOB) parsing and searching
    game/      game-specific signatures and offsets
    cheats/    feature catalog, value freezing, hooks, byte patching
    app.rs     connects the modules and holds state
  ui/          native window, drawing, controls, hotkeys
```

## Limitations

- Signatures and offsets were built against one game build. A game update may break some or all features.
- Moving plants onto graves has not been tested. Plant anywhere can produce unusual behavior.
- Refill mowers also removes mowers that are currently moving.
- Spawning a zombie type in a level where it does not normally appear may be unstable.
- Coins, level progress, shop items, Zen Garden plants and stock, and Tree of Wisdom height changed by the trainer are saved permanently. Back up your save first.
- If the trainer is force-closed, restart the game.
- Antivirus software may flag the trainer because it reads, writes, and patches another process's memory.

## Disclaimer

This is an unofficial, educational project. It is not affiliated with or endorsed by PopCap Games or Electronic Arts. Use it at your own risk.