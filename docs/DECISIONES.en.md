# Decisions
## 2026-11-27 — Separate program, not a fork of PhoneBox

- Touching the .NET agent conflicts with every official update. A separate binary (~3.5 MB) only reads the local API.
- `ksni` (pure Rust StatusNotifierItem without GTK) and `ureq` without TLS (only 127.0.0.1).
- "Connected" = the agent saw the phone within < 30 seconds (`lastSeen` from /api/phones).
- Settings in its own window (2026-12-18, was Brave `--app`): PhoneBox's interface is web-based; instead of rewriting it, the tray opens its own window with embedded WebKitGTK (`wry` + `tao`, `--ajustes`). No browser in between. One window at a time. The tray itself stays GTK-free: the window is a separate process.
- MIT License (2026-11-27), like PhoneBox, to allow proposing it upstream.
