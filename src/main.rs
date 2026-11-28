//! Ícono de bandeja para el agente PhoneBox en Linux (KDE/StatusNotifierItem).
//! Solo habla con 127.0.0.1:8765; no toca el código del agente.
use ksni::blocking::TrayMethods;
use ksni::menu::StandardItem;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const AGENTE: &str = "http://127.0.0.1:8765";
const CONECTADO_SI_VISTO_HACE_MS: u64 = 30_000;

#[derive(Default)]
struct Bandeja {
    estado: Estado,
}

#[derive(Default, Debug, PartialEq)]
enum Estado {
    #[default]
    AgenteApagado,
    SinTelefono,
    Conectado(String),
}

/// Decide el estado a partir de la respuesta de /api/phones (o None si el agente no responde).
fn estado_de(json: Option<&str>, ahora_ms: u64) -> Estado {
    let Some(json) = json else { return Estado::AgenteApagado };
    let Ok(serde_json::Value::Array(tels)) = serde_json::from_str(json) else { return Estado::AgenteApagado };
    tels.iter()
        .filter(|t| t["lastSeen"].as_u64().is_some_and(|v| ahora_ms.saturating_sub(v) < CONECTADO_SI_VISTO_HACE_MS))
        .map(|t| {
            let nombre = t["name"].as_str().or(t["model"].as_str()).unwrap_or("teléfono");
            format!("{nombre} · {}", t["via"].as_str().unwrap_or("?"))
        })
        .next()
        .map_or(Estado::SinTelefono, Estado::Conectado)
}

fn consultar() -> Estado {
    let resp = ureq::get(&format!("{AGENTE}/api/phones"))
        .config().timeout_global(Some(Duration::from_secs(3))).build()
        .call()
        .ok()
        .and_then(|mut r| r.body_mut().read_to_string().ok());
    let ahora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    estado_de(resp.as_deref(), ahora)
}

fn abrir_ajustes() {
    // Ventana de app (sin pestañas ni barra) con Brave; si no está, el navegador por defecto (Zen).
    let hay_brave = Command::new("flatpak")
        .args(["info", "com.brave.Browser"])
        .stdout(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    let brave = hay_brave.then(|| {
        Command::new("flatpak")
            .args(["run", "com.brave.Browser", &format!("--app={AGENTE}"), "--class=PhoneBox"])
            .spawn()
    });
    if !matches!(brave, Some(Ok(_))) {
        let _ = Command::new("xdg-open").arg(AGENTE).spawn();
    }
}

impl ksni::Tray for Bandeja {
    fn id(&self) -> String { "phonebox-bandeja".into() }
    fn title(&self) -> String { "PhoneBox".into() }
    fn icon_name(&self) -> String {
        match self.estado { Estado::Conectado(_) => "smartphone", _ => "network-offline" }.into()
    }
    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip { title: format!("PhoneBox: {}", self.texto()), ..Default::default() }
    }
    fn activate(&mut self, _x: i32, _y: i32) { abrir_ajustes() }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            StandardItem { label: self.texto(), enabled: false, ..Default::default() }.into(),
            ksni::MenuItem::Separator,
            StandardItem { label: "Abrir ajustes".into(), icon_name: "configure".into(),
                activate: Box::new(|_: &mut Self| abrir_ajustes()), ..Default::default() }.into(),
            StandardItem { label: "Reiniciar agente".into(), icon_name: "view-refresh".into(),
                activate: Box::new(|_: &mut Self| {
                    let _ = Command::new("systemctl").args(["--user", "restart", "phonebox"]).spawn();
                }), ..Default::default() }.into(),
            StandardItem { label: "Quitar ícono".into(), icon_name: "application-exit".into(),
                activate: Box::new(|_: &mut Self| std::process::exit(0)), ..Default::default() }.into(),
        ]
    }
}

impl Bandeja {
    fn texto(&self) -> String {
        match &self.estado {
            Estado::AgenteApagado => "Agente apagado".into(),
            Estado::SinTelefono => "Sin teléfono conectado".into(),
            Estado::Conectado(t) => format!("Conectado: {t}"),
        }
    }
}

fn main() {
    let handle = Bandeja { estado: consultar() }.spawn().expect("no se pudo crear el ícono de bandeja");
    loop {
        std::thread::sleep(Duration::from_secs(10));
        let nuevo = consultar();
        handle.update(|b| if b.estado != nuevo { b.estado = nuevo });
        if handle.is_closed() { break; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn estados() {
        assert_eq!(estado_de(None, 0), Estado::AgenteApagado);
        assert_eq!(estado_de(Some("basura"), 0), Estado::AgenteApagado);
        assert_eq!(estado_de(Some("[]"), 0), Estado::SinTelefono);
        let j = r#"[{"model":"moto g22","lastSeen":1000,"via":"USB","name":null}]"#;
        assert_eq!(estado_de(Some(j), 5_000), Estado::Conectado("moto g22 · USB".into()));
        assert_eq!(estado_de(Some(j), 1000 + CONECTADO_SI_VISTO_HACE_MS), Estado::SinTelefono);
    }
}
