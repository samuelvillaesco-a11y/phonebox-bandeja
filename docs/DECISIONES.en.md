# Decisions
## 2026-11-27 — Separate program, not a fork of PhoneBox

- Touching the .NET agent conflicts with every official update. A separate binary (~3.5 MB) only reads the local API.
- `ksni` (pure Rust StatusNotifierItem without GTK) and `ureq` without TLS (only 127.0.0.1).
- "Connected" = the agent saw the phone within < 30 seconds (`lastSeen` from /api/phones).
- Settings in `chrome --app`: the PhoneBox settings interface is web-based; rewriting it natively isn't worth it.
- MIT License (2026-11-27), like PhoneBox, to allow proposing it upstream.
