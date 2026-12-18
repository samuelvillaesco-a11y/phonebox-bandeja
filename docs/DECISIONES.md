# Decisiones
## 2026-11-27 — Programa aparte, no fork de PhoneBox
- Tocar el agente .NET choca con cada actualización oficial. Un binario aparte (~3,5 MB) solo lee la API local.
- `ksni` (StatusNotifierItem puro Rust, sin GTK) y `ureq` sin TLS (solo 127.0.0.1).
- "Conectado" = el agente vio al teléfono hace < 30 s (`lastSeen` de /api/phones).
- Ajustes en ventana propia (2026-12-18, antes Brave `--app`): la interfaz de PhoneBox es web; en vez de reescribirla, la bandeja abre su propia ventana con WebKitGTK embebido (`wry` + `tao`, `--ajustes`). Sin navegador de intermediario. Una sola ventana a la vez.
- Licencia MIT (2026-11-27), como PhoneBox, para poder proponerla upstream.
