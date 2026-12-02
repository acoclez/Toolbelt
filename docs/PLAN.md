# Toolbelt — v1 plan

A light Windows tray app that bundles small desktop utilities as built-in modules you can switch on and off.

## Decisions

| Topic | Decision |
|---|---|
| Platform | Windows 10/11 only for v1. Linux after v1.0 (Ubuntu 24.04 LTS as the reference distro). macOS out of scope. |
| Stack | Tauri 2, Rust, Svelte 5, Tailwind 4, TypeScript, Vite |
| Modules | All compiled into one binary. Each one can be enabled or disabled in settings, and a disabled module registers no hotkeys, starts no threads and shows no UI. No runtime plugins. |
| Video encoding | Windows Media Foundation, through the `windows-capture` crate. No ffmpeg. |
| Macro | Two kinds: hotkey → keystroke/text sequence, and record & replay of keyboard and mouse input |
| Screenshot | Freeze the screen, select a region, annotate, then save or copy |
| Out of v1 | Code signing, auto-update, Linux, per-app remapping, cross-monitor selection, plugin API |

"Light" budget: installer under 10 MB. No webview stays alive while idle: the settings window is destroyed when closed, not hidden, so the idle app is only the tray icon plus the Rust process.

## Architecture

```
src-tauri/src/
  main.rs / lib.rs     tray, single-instance, window creation, module start/stop
  config.rs            one serde struct ⇄ config.json in the app config dir
  input/
    send.rs            SendInput wrapper (keys, text, mouse) shared by every module
    hook.rs            WH_KEYBOARD_LL / WH_MOUSE_LL thread with a message loop, fanning events out to subscribers
  modules/
    autoclicker.rs
    screenshot.rs
    macros.rs
    recorder.rs
    remap.rs
src/                   Svelte frontend; one Vite entry that picks its view from the window label
  views/Settings.svelte          sidebar with one panel per enabled module
  views/Overlay.svelte           screenshot region selection and editor
  modules/<name>/Panel.svelte    settings UI for each module
```

- **Module registry:** a const list of module ids plus a `match` that calls `start(app)` / `stop(app)` for each. That's enough for five modules, so there's no trait. Toggling a module in settings calls stop or start right away, with no restart.
- **Hotkeys:** registered through `tauri-plugin-global-shortcut`. Any conflict is reported in that module's settings panel.
- **Input layer:** the `windows` crate is used directly, with no `rdev` or `enigo`. The hook thread is only started while a module needs it (macro recording or remapping). Our own injected events carry `LLKHF_INJECTED` and are ignored, which prevents record and remap loops.
- **Storage:** `config.json` holds module flags, hotkeys and per-module settings. Each macro is stored as its own JSON file in `macros/` under the app data directory.
- **Plugins:** `global-shortcut`, `single-instance`, `autostart`, `clipboard-manager` (image write), `dialog` (Save as). The tray uses Tauri's built-in `tray-icon` feature.

## Milestones

Each milestone ends with the app working and a manual test checklist in the PR.

### M0 — Scaffold
- `create-tauri-app` (Svelte + TS), Tailwind 4 via `@tailwindcss/vite`, MIT license, README
- Tray icon: left click opens settings; menu with Open and Quit (module toggles live in the settings window only)
- Settings window with sidebar and module on/off switches, persisted in `config.json`
- single-instance, autostart option
- GitHub Actions: build on `windows-latest` for every push, and attach the installer to tags

### M1 — Autoclicker
Builds and tests `input/send.rs`.
- Settings: mouse button, interval (ms), click count or infinite, toggle hotkey
- Clicks run on a worker thread and stop on the hotkey or when the count is reached
- Unit test: interval and count logic

### M2 — Screenshot
- On the hotkey, capture every monitor with `xcap` (GDI, no capture border) and keep the images in memory
- Open one borderless, topmost overlay window per monitor, sized to it, showing the frozen image through a custom URI scheme. One window per monitor keeps mixed DPI scaling correct.
- Drag to select a region, then a toolbar appears beside it with: pen, rectangle, arrow, text, highlighter, blur/pixelate, preset colors, and undo
- Drawing happens on a `<canvas>`. Exporting composites the cropped region and sends the PNG to Rust, which saves it to `Pictures\Toolbelt\` by default, offers Save as, and copies it to the clipboard
- Esc cancels
- Shortcut: a selection can't span two monitors

### M3 — Macro, part 1: hotkey → sequence
- A macro is a list of steps: key combo, typed text, delay. It is bound to a hotkey and played through `send.rs`.
- Edited as a step list in the module panel
- Unit test: JSON round trip and step expansion

### M4 — Macro, part 2: record & replay
- Builds `input/hook.rs`
- Recording stores keyboard and mouse events with timestamps, until a stop hotkey
- Replay options: speed multiplier, repeat count
- A recorded macro is saved in the same file format as part 1. The two kinds share one list in the UI.
- Known limit: injected input can't reach elevated (admin) windows unless Toolbelt itself runs elevated. This is documented, not worked around.

### M5 — Screen recording
- `windows-capture` (Windows.Graphics.Capture plus a hardware-accelerated encoder) writing H.264 MP4
- Record the full monitor or a single window, with a start/stop hotkey and a small tray indicator while recording
- Then system audio through WASAPI loopback, sent to the encoder as PCM
- Known limit: Windows 10 draws a yellow border around the captured area and it can't be removed. Windows 11 lets it be disabled.

### M6 — Input remapping
- Reuses `hook.rs`. The keyboard hook swallows the source key (returns 1) and injects the target key.
- Settings: a table of key → key rules, plus a master on/off switch
- Unit test: remap table resolution
- Known limit: games that read raw input or use anti-cheat may ignore it, and only a driver could do better. Out of scope.

### v1.0
- NSIS installer from the Tauri bundler, release workflow, README with a screenshot of each module

## Testing

- `cargo test` for pure logic (macro format, remap table, autoclicker timing). Hooks and capture are checked manually against each milestone's checklist.
- Linux and WSL aren't needed until after v1.0.
