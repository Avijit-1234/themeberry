# Themeberry

A lightweight, portable Windows desktop utility for backing up, transferring, and restoring classic **Windows PowerShell** console themes using a single `.tberry` file.

Built in Rust with `eframe`/`egui`—runs as a standalone `.exe` with no installer, no runtime dependencies, and no admin privileges required.

## Features

- **Single-File `.tberry` Format:** Packs your `HKCU\Console` registry settings and Start Menu Windows PowerShell shortcuts (`.lnk`) into one portable file.
- **One-Click Export & Drag-and-Drop Import:** Export your current setup to a `.tberry` file, then drop or browse that file on any Windows 10/11 PC to apply it.
- **Optional Safety Backup:** Check **Create backup file of current theme (`undo-to-last.tberry`)** in the Import card to automatically save your previous theme right next to the imported file before overwriting.
- **Live Console Inspector:** View active `HKCU\Console` status, default font, colors, window opacity, PowerShell subkeys, and Start Menu shortcut counts.
- **Light & Dark Mode:** Clean frameless UI with persistent preferences stored in `%LOCALAPPDATA%\Themeberry\config.json`.

## Usage

### Download
Grab the latest `themeberry.exe` from the [Releases](../../releases) page and run it directly.

### Exporting a Theme
1. Open `themeberry.exe`.
2. In the **Export** card, click **Export Current Theme**.
3. Save the `.tberry` file anywhere (Desktop, cloud folder, or USB drive).

### Importing a Theme
1. Drag and drop a `.tberry` file onto the **Import** drop zone (or click the zone to browse).
2. Optionally enable **Create backup file of current theme (`undo-to-last.tberry`)**.
3. Click **Import Theme**.
4. Close all open classic Windows PowerShell windows and launch a fresh one from the **Start Menu** to see the changes.

### Reverting a Theme
If the backup option was checked during import, Themeberry saves your previous setup as `undo-to-last.tberry` in the same folder as the imported file. Drop `undo-to-last.tberry` back into **Import** and apply it to revert.

## Compatibility Notes

- **Classic Windows PowerShell (`conhost.exe`) only:** Themeberry targets Windows 10/11 classic PowerShell console settings (`HKCU\Console` and Start Menu `.lnk` shortcuts). It does not modify **Windows Terminal** (`wt.exe`).
- **Taskbar-pinned shortcuts:** Windows stores a separate `.lnk` for taskbar-pinned PowerShell icons. If a pinned taskbar shortcut retains old colors after import, unpin it and re-pin Windows PowerShell from the Start Menu.

## Building from Source

Requires the Rust toolchain (`rustc` and `cargo`) on Windows.

```powershell
git clone [https://github.com/Avijit-1234/themeberry.git](https://github.com/Avijit-1234/themeberry.git)
cd themeberry
cargo test
cargo build --release
```

The standalone binary is generated at `target\release\themeberry.exe`.

## Project Structure

```text
themeberry/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
└── src/
    ├── main.rs          # Viewport config, icon, font styles
    ├── config.rs        # Lightweight JSON settings in %LOCALAPPDATA%\Themeberry
    ├── theme.rs         # HKCU\Console export/import & .tberry bundle format
    ├── shortcuts.rs     # Start Menu PowerShell .lnk reader/restorer
    └── app/
        ├── mod.rs       # Application state, layout shell, drag-and-drop
        ├── style.rs     # Light/dark palettes & workspace gradient rendering
        ├── chrome.rs    # Custom frameless ribbon bar, tabs, window controls
        ├── widgets.rs   # Cards, gradient buttons, custom checkbox, vector icons
        └── views.rs     # Sync, Inspector, and Settings/Help screens
```

## License

This project is licensed under the terms of the [LICENSE](LICENSE) file.

<p align="center">─────  · ※ ·  ─────</p>