<p align="center">
  <img src="assets/quickshot.png" alt="Quickshot Logo" width="110" />
</p>

<h1 align="center">Quickshot</h1>

<p align="center">
  A super lightweight, native Windows screenshot tool written in Rust.<br/>
  Instant multi-monitor freeze, quick annotations, and ~3 MB idle RAM in the system tray.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square" alt="Windows" />
  <img src="https://img.shields.io/badge/language-Rust-DEA584?style=flat-square" alt="Rust" />
</p>

---

Quickshot is a small personal open-source project inspired by Lightshot, built to be fast, minimal, and out of the way. It sits quietly in the Windows system tray until you hit your hotkey (or click the tray icon), freezes all monitors immediately, and lets you crop, annotate, copy, or save in seconds.

## Features

- **Ultra-lightweight:** ~3 MB RAM and ~0% CPU while idle in the system tray—no Electron or heavy GUI runtime.
- **Instant screen freeze:** Captures all monitors across your virtual desktop with Windows 11 DWM open animations disabled so the freeze snaps in immediately.
- **Smooth selection & resizing:** Drag to select an area, resize from 8 handles, or move the selection box with a live `W × H` pixel readout.
- **Inline editing tools:**
  - Freehand **Pen** & semi-transparent **Highlighter**
  - **Arrow**
  - **Rectangle** (click again to toggle **Outline / Filled**)
  - **Blur / Pixelate** (great for hiding sensitive info)
  - **Text**
  - 7-color palette, 3 stroke sizes, and `Ctrl+Z` Undo
- **Custom hotkeys (any keyboard layout):** Click the hotkey box in Settings to bind any key or modifier combo (e.g. `PrintScreen`, `Ctrl + Shift + S`, `Ctrl + #` on ISO/European layouts). Press `Esc` while recording to reset to `PrintScreen`.
- **Save & Clipboard:** Saves timestamped PNGs to `Documents\quickshot` (configurable), optionally copies to clipboard automatically, and shows a native Windows toast notification—clicking it opens Explorer with the saved file selected.

## Controls & Shortcuts

| Action | Shortcut / Input |
| :--- | :--- |
| Take screenshot | Configured hotkey (default `PrintScreen`) or **Left-click** tray icon |
| Open Settings / Folder / Exit | **Right-click** tray icon |
| Save screenshot | `Ctrl+S`, `Enter`, or **Save** button |
| Copy to clipboard | `Ctrl+C` or **Copy** button |
| Undo last edit | `Ctrl+Z` or **Undo** button |
| Toggle Rectangle Fill | Click the **Rectangle** icon again while selected |
| Cancel / Back to Move tool | `Esc` or **Right-click** |

> **Note for Windows 11 users:** If you want to use `PrintScreen` as your hotkey, disable *Windows Settings → Accessibility → Keyboard → "Use the Print screen key to open screen capture"* so Snipping Tool doesn't claim the key first.

## Build from Source

### Prerequisites
- Windows 10 / 11 (x64)
- [Rust toolchain](https://rustup.rs/) (edition 2024)

### Run or Build
```powershell
# Clone the repo
git clone https://github.com/Tengaku21/quickshot.git
cd quickshot

# Build optimized release executable
cargo build --release
```

The standalone executable will be at:
```text
target\release\quickshot.exe
```

## Build the Windows Installer (`setup.exe`)

If you want a proper installer with Start Menu shortcuts, notification icon registration, and Windows Task Manager startup support:

1. Install [Inno Setup](https://jrsoftware.org/isinfo.php) (v6 or v7).
2. Run the build script from PowerShell:
   ```powershell
   .\installer\build_installer.ps1
   ```
3. The installer will be generated in `dist\QuickshotSetup.exe`.

During installation you can opt into starting Quickshot with Windows, which registers a standard startup entry you can enable or disable anytime in **Task Manager → Startup apps**.

## Project Structure

```text
src/
├── main.rs         # Thin binary entry point
├── lib.rs          # Crate root exporting internal modules
├── app/            # System tray, global hotkey & winit/softbuffer event loop
├── capture/        # Multi-monitor capture, PNG export, clipboard, Explorer & toast notifications
├── core/           # Shared structs, config storage, hotkey & 2D drawing helpers
├── editor/         # Annotation rendering (vector, blur, text) & floating icon toolbar
├── overlay/        # Frozen-screen selection, resize, annotation input & fast blitting
└── settings/       # Lightweight Settings window & hotkey recorder
tests/              # Integration tests covering selection, config, toolbar, annotations, overlay & settings
assets/             # App icon (PNG & multi-size Windows ICO)
installer/          # Inno Setup script & installer build helper
```

## License

This project is open source and available under the [MIT License](LICENSE).
