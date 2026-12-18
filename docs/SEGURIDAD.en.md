# Security
- Talks only with `http://127.0.0.1:8765` (constant in the code); opens no ports.
- Runs a single external command, fixed and without outside data: `systemctl --user restart phonebox`. The settings window is a process of itself (`phonebox-bandeja --ajustes`) that loads only `http://127.0.0.1:8765`; no browser in between.
- The agent's output is displayed only as text in the menu, without control characters and cut to 40. Redirects from the agent are not followed.

## Audit 2026-12-04
- Git history checked with gitleaks: no secrets.
- `cargo audit`: no known vulnerabilities. "Unmaintained" warnings for `zbus_names`, `zvariant` and `zvariant_derive` (pulled in by `ksni`, no fixed version): accepted. `pin-project-lite` 0.2.18 was yanked: moved to 0.2.19.
- The phone name sent by the agent is shown as is in the menu and the icon tooltip. Only a phone already paired with PhoneBox can set it; if the agent is ever opened to the network, it should be trimmed.

## Audit 2026-12-18
- `serde_json` 1.0.157 and `serde` 1.0.230 (RustSec advisories and yanked versions are gone). `cargo audit` only warns about unmaintained `zbus_names`/`zvariant` (from `ksni`, accepted).
- Spawned processes are waited on in a thread: no more zombies. A far-future `lastSeen` no longer counts as connected.
- If there is no system tray at startup, it retries every 5 s instead of crashing.
- The settings window uses embedded WebKitGTK (`wry`/`tao`); its security is that of the system WebKitGTK. It only loads the local agent.
