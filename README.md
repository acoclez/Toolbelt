# Toolbelt

A light Windows tray app that bundles small desktop utilities as modules you can switch on and off: autoclicker, screenshot with annotation, macros, screen recording, and key remapping.

Status: early development. See [docs/PLAN.md](docs/PLAN.md) for the roadmap.

## Develop

Requirements: Node.js LTS, Rust stable (MSVC), WebView2 (preinstalled on Windows 10/11).

```powershell
npm install
npm run tauri dev
```

Build the installer:

```powershell
npm run tauri build
```

Tests: `npm run check` (frontend types) and `cargo test --manifest-path src-tauri/Cargo.toml`.

## License

MIT
