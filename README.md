# PhoneBox Bandeja

🇲🇽 Español · 🇺🇸 [English](README.en.md)

Ícono de bandeja para [PhoneBox](https://github.com/ersinkoc/phonebox) en Linux (KDE y cualquier escritorio con
StatusNotifierItem). PhoneBox trae bandeja solo en Windows; en Linux sus ajustes viven en el navegador.

- Ícono de teléfono = conectado; ícono sin red = sin teléfono o agente apagado. Revisa cada 10 s.
- Clic: abre los ajustes en una ventana de app propia (Chrome `--app`, sin pestañas).
- Menú: estado, Abrir ajustes, Reiniciar agente (`systemctl --user restart phonebox`), Quitar ícono.
- No modifica PhoneBox: solo lee `http://127.0.0.1:8765/api/phones`.

## Instalar
```bash
cargo build --release
install -m755 target/release/phonebox-bandeja ~/.local/bin/
cp phonebox-bandeja.desktop ~/.config/autostart/ ~/.local/share/applications/
```
Requisitos: Rust 1.85+, agente PhoneBox como servicio `phonebox` de systemd --user, Chrome flatpak (si no, usa el navegador por defecto).

## Licencia
[MIT](LICENSE), igual que PhoneBox, para poder proponerlo al proyecto original.
