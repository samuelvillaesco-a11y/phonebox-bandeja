# Decisiones
## 2026-11-27 — Programa aparte, no fork de PhoneBox
- Tocar el agente .NET choca con cada actualización oficial. Un binario aparte (~3,5 MB) solo lee la API local.
- `ksni` (StatusNotifierItem puro Rust, sin GTK) y `ureq` sin TLS (solo 127.0.0.1).
- "Conectado" = el agente vio al teléfono hace < 30 s (`lastSeen` de /api/phones).
- Ajustes en ventana `chrome --app`: la interfaz de ajustes de PhoneBox es web; reescribirla nativa no vale la pena.
- Licencia MIT (2026-11-27), como PhoneBox, para poder proponerla upstream.
