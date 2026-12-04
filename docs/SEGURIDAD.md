# Seguridad
- Solo habla con `http://127.0.0.1:8765` (constante en el código); no abre puertos.
- Ejecuta solo unos comandos fijos, sin datos de fuera: `flatpak info com.brave.Browser`, `flatpak run com.brave.Browser --app=http://127.0.0.1:8765`, `xdg-open http://127.0.0.1:8765`, `systemctl --user restart phonebox`.
- Lo que devuelve el agente solo se muestra como texto en el menú.

## Auditoría 2026-12-04
- Historial de git revisado con gitleaks: sin secretos.
- `cargo audit`: sin fallas conocidas. Avisos de "sin mantenimiento" en `zbus_names`, `zvariant` y `zvariant_derive` (vienen de `ksni`, sin versión arreglada): se aceptan. `pin-project-lite` 0.2.18 estaba retirada (yanked): se pasó a 0.2.19.
- El nombre del teléfono que manda el agente se muestra tal cual en el menú y en la descripción del ícono. Solo lo puede poner un teléfono ya emparejado con PhoneBox; si un día se abre el agente a la red, habría que recortarlo.
