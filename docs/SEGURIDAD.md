# Seguridad
- Solo habla con `http://127.0.0.1:8765` (constante en el código); no abre puertos.
- Ejecuta solo tres comandos fijos, sin datos de fuera: `flatpak run com.google.Chrome --app=...`, `xdg-open`, `systemctl --user restart phonebox`.
- Lo que devuelve el agente solo se muestra como texto en el menú.
