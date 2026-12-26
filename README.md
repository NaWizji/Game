# Synthwave Survival

A complete, dependency-free 2D top-down arena survival game written in Rust with [macroquad](https://macroquad.rs/).

Dark synthwave cavern arena with procedurally drawn neon crystals and grid, three enemy types, wave progression, XP level-up choices, screen shake, floating damage numbers, persistent high score, and full localization in Polish, English, Russian, and Spanish.

## Features

- **Controls:** WASD / arrows to move, mouse to aim, left click or Space to slash, Shift / right click to dash, Esc / P to pause.
- **Enemies:** Cavern Beetle (blue chaser), Shadow Bat (purple swooper), Crimson Brute (red tank).
- **Wave system:** Waves 1–20 plus endless mode, XP orbs that magnetize, level-up modal (pick 1 of 3 upgrades).
- **Juice:** hit-flash, screen shake, particle bursts, floating damage numbers, dash afterimage.
- **Localization:** PL / EN / RU / ES on every UI screen, language remembered across launches.
- **Support / Donate:** heart button on Main Menu, Pause Menu, and Game Over screen opens `https://tipply.pl/@hypeclock`.
- **Persistence:** high score and selected language saved to `save.json` next to the executable.

## Project structure

```
Cargo.toml
README.md
assets/font.ttf          <- place a UTF-8 TTF font here (see below)
src/
  main.rs                # window config + main loop + state machine
  i18n.rs                # PL / EN / RU / ES translations
  game.rs                # player, enemies, waves, collisions, particles, upgrades
  ui.rs                  # menus, buttons, HUD overlays
  storage.rs             # high score & language persistence
.github/workflows/release.yml
```

## Running locally

Requires [Rust](https://rustup.rs/).

```powershell
cargo run --release
```

The game opens a 1280×720 window. No external sprite or audio assets are required — all visuals are generated in code.

### Font for Cyrillic / Polish / Spanish characters

macroquad's built-in font does not include Cyrillic glyphs, so Russian text will show missing boxes unless a UTF-8 TTF is supplied.

1. Download a UTF-8 TrueType font that covers Latin, Polish diacritics, and Cyrillic (for example **DejaVuSans.ttf**).
2. Rename it to `font.ttf` and place it in `assets/font.ttf` next to the executable.
3. The code loads `assets/font.ttf` automatically; if the file is missing, it falls back to the default font with a console warning and non-Latin text may render as boxes.

### Building for Windows

```powershell
cargo build --release
```

The `.exe` appears at `target/release/synthwave_survival.exe`.

## Localization

All UI strings live in `src/i18n.rs` for Polish (`pl`), English (`en`), Russian (`ru`), and Spanish (`es`). A language switcher is available on the Main Menu and inside the Pause Menu. The choice is persisted to `save.json`.

## Publishing on GitHub Releases

The repository includes `.github/workflows/release.yml`. When you push a tag like `v1.0.0`, GitHub Actions automatically:

1. Builds the Windows `.exe` with `cargo build --release --target x86_64-pc-windows-msvc`.
2. Creates a GitHub Release and attaches the binary.

```powershell
git tag v1.0.0
git push origin v1.0.0
```

## Controls summary

| Action | Key / Mouse |
|---|---|
| Move | WASD or arrow keys |
| Aim / slash | Mouse aim + left click or Space |
| Dash | Shift or right click |
| Pause | Esc or P |
| Quit | QUIT button on Main Menu |

## License

MIT — feel free to modify and distribute.
