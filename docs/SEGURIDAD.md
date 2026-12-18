# Seguridad
- Solo habla con `http://127.0.0.1:8765` (constante en el código); no abre puertos.
- Ejecuta un solo comando externo, fijo y sin datos de fuera: `systemctl --user restart phonebox`. La ventana de ajustes es un proceso de sí mismo (`phonebox-bandeja --ajustes`) que carga solo `http://127.0.0.1:8765`; no hay navegador de por medio.
- Lo que devuelve el agente solo se muestra como texto en el menú, sin caracteres de control y recortado a 40. No se siguen redirecciones del agente.

## Auditoría 2026-12-04
- Historial de git revisado con gitleaks: sin secretos.
- `cargo audit`: sin fallas conocidas. Avisos de "sin mantenimiento" en `zbus_names`, `zvariant` y `zvariant_derive` (vienen de `ksni`, sin versión arreglada): se aceptan. `pin-project-lite` 0.2.18 estaba retirada (yanked): se pasó a 0.2.19.
- El nombre del teléfono que manda el agente se muestra tal cual en el menú y en la descripción del ícono. Solo lo puede poner un teléfono ya emparejado con PhoneBox; si un día se abre el agente a la red, habría que recortarlo.

## Auditoría 2026-12-18
- `serde_json` 1.0.157 y `serde` 1.0.230 (los avisos de RustSec y las versiones retiradas quedan atrás). `cargo audit` solo avisa de `zbus_names`/`zvariant` sin mantenimiento (vienen de `ksni`, aceptado).
- Los procesos lanzados se esperan en un hilo: ya no quedan zombis. Un `lastSeen` muy en el futuro ya no cuenta como conectado.
- Si no hay bandeja del sistema al arrancar, reintenta cada 5 s en vez de caerse.
- La ventana de ajustes usa WebKitGTK embebido (`wry`/`tao`); su seguridad es la del WebKitGTK del sistema. Solo carga el agente local.
