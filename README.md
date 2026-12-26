# PvZ Replanted Trainer

A small external trainer for the Steam version of **Plants vs. Zombies: Replanted** (64-bit, Unity IL2CPP), written in Rust with a native Windows UI.

> Intended for offline, single-player use only. Not compatible with *Plants vs. Zombies GOTY*.

## Features

| Control | Feature | Description |
|---|---|---|
| F1 | Sun | Unlimited (9990) or a custom amount. Press Enter to set it once, or toggle on to lock it |
| F2 | Coins | Unlimited (9,999,990) or a custom amount as shown in the shop. Press Enter to set it once, or toggle on to lock it |
| F3 | No cooldown | Seed packets, Potato Mines, and Chompers are ready almost immediately |
| F4 | Damage | Multiplies damage to zombies by 1.5, 2, 3, 4, or 5, or kills in a single hit (Instant kill also covers Wall-nut Bowling) |
| F5 | Freeze zombies | Zombies stop advancing while their walk animation keeps playing |
| F6 | Invincible plants | Blocks bites, crushing, and catapult projectiles. A Zomboni that runs into a plant is destroyed |
| F7 | Auto collect | Collects sun and coins automatically |
| F8 | Remove fog | Clears the fog on foggy levels |
| F9 | Free planting | Plants cost no sun |
| F10 | Plant anywhere | Ignores placement rules inside the lawn grid |
| F11 | Game speed | Multiplies the in-game speed by 1.5, 2, 3, 4, or 5 |
| Right-drag | Move plants | Drag a plant to another tile, including Lily Pads in the pool. Pumpkins move with the plant inside |
| Middle click | Spawn zombie | Spawns the selected zombie type on the tile under the cursor |
| Button | Instant win | Completes the current level |

- Click a row to toggle a feature, or press its hotkey.
- **Move plants** and **Spawn zombie** must be toggled on before using the mouse controls.
- Hotkeys are global. While the trainer is open, F1 to F11 are not passed to other applications.
- Instant win waits until the game is unpaused before it runs.
- The trainer reconnects automatically when the game is restarted. Toggles are reset.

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
2. Run `pvz-replanted-trainer.exe`. The status shows `Terhubung` (connected) once the trainer is attached.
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
- Move plants works on day, night, pool, and fog levels. Roof support is not yet verified.
- Spawn zombie supports day and night lawns only.
- Moving plants onto graves has not been tested. Plant anywhere can produce unusual behavior.
- Spawning a zombie type in a level where it does not normally appear may be unstable.
- Not yet verified: F3 on other timed plants and sleeping mushrooms, F4 on some zombie types and the final boss, and F6 against Spikerock damage, explosions, and boss attacks.
- Coins and level progress changed by the trainer may persist in your save. Back up your save first.
- If the trainer is force-closed, restart the game.
- Antivirus software may flag the trainer because it reads, writes, and patches another process's memory.

## Disclaimer

This is an unofficial, educational project. It is not affiliated with or endorsed by PopCap Games or Electronic Arts. Use it at your own risk.