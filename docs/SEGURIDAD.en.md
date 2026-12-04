# Security
- Talks only with `http://127.0.0.1:8765` (constant in the code); opens no ports.
- Runs only a few fixed commands, without external data: `flatpak info com.brave.Browser`, `flatpak run com.brave.Browser --app=http://127.0.0.1:8765`, `xdg-open http://127.0.0.1:8765`, `systemctl --user restart phonebox`.
- The agent's output is displayed only as text in the menu.

## Audit 2026-12-04
- Git history checked with gitleaks: no secrets.
- `cargo audit`: no known vulnerabilities. "Unmaintained" warnings for `zbus_names`, `zvariant` and `zvariant_derive` (pulled in by `ksni`, no fixed version): accepted. `pin-project-lite` 0.2.18 was yanked: moved to 0.2.19.
- The phone name sent by the agent is shown as is in the menu and the icon tooltip. Only a phone already paired with PhoneBox can set it; if the agent is ever opened to the network, it should be trimmed.
