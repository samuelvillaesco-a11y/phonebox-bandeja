# PhoneBox Tray

🇺🇸 English · 🇲🇽 [Español](README.md)

Tray icon for [PhoneBox](https://github.com/ersinkoc/phonebox) on Linux (KDE and any desktop with StatusNotifierItem). PhoneBox ships a tray icon only on Windows; on Linux, its settings live in the browser.

- Phone icon = connected; no network icon = no phone or agent turned off. Checks every 10 s.
- Click: opens settings in a standalone app window (Chrome `--app`, without tabs).
- Menu: status, Open settings, Restart agent (`systemctl --user restart phonebox`), Remove icon.
- Does not modify PhoneBox: only reads `http://127.0.0.1:8765/api/phones`.

## Install
```bash
cargo build --release
install -m755 target/release/phonebox-bandeja ~/.local/bin/
cp phonebox-bandeja.desktop ~/.config/autostart/ ~/.local/share/applications/
```
Requirements: Rust 1.85+, PhoneBox agent as `phonebox` systemd --user service, Chrome flatpak (otherwise it uses the default browser).

## License
[MIT](LICENSE), same as PhoneBox, to allow proposing it to the original project.
