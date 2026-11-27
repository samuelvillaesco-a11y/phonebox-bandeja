# Security
- Talks only with `http://127.0.0.1:8765` (constant in the code); opens no ports.
- Runs only three fixed commands, without external data: `flatpak run com.google.Chrome --app=...`, `xdg-open`, `systemctl --user restart phonebox`.
- The agent's output is displayed only as text in the menu.
