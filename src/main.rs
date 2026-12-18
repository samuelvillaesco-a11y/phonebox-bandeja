//! Ícono de bandeja para el agente PhoneBox en Linux (KDE/StatusNotifierItem).
//! Solo habla con 127.0.0.1:8765; no toca el código del agente.
use ksni::blocking::TrayMethods;
use ksni::menu::StandardItem;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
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
        // abs_diff: un lastSeen muy en el futuro (reloj raro) no cuenta como conectado.
        .filter(|t| t["lastSeen"].as_u64().is_some_and(|v| ahora_ms.abs_diff(v) < CONECTADO_SI_VISTO_HACE_MS))
        .map(|t| {
            let nombre = limpio(t["name"].as_str().or(t["model"].as_str()).unwrap_or("teléfono"));
            format!("{nombre} · {}", limpio(t["via"].as_str().unwrap_or("?")))
        })
        .next()
        .map_or(Estado::SinTelefono, Estado::Conectado)
}

/// Texto del agente para mostrar: sin caracteres de control y de 40 como máximo.
fn limpio(t: &str) -> String {
    t.chars().filter(|c| !c.is_control()).take(40).collect()
}

/// Lanza un programa y lo espera en un hilo, para no dejar procesos zombi.
fn lanzar(cmd: &mut Command) -> std::io::Result<()> {
    let mut hijo = cmd.spawn()?;
    std::thread::spawn(move || { let _ = hijo.wait(); });
    Ok(())
}

fn consultar() -> Estado {
    // Sin redirecciones: otro proceso local podría suplantar el puerto y mandarnos a otro sitio.
    let resp = ureq::get(&format!("{AGENTE}/api/phones"))
        .config().timeout_global(Some(Duration::from_secs(3))).max_redirects(0).build()
        .call()
        .ok()
        .and_then(|mut r| r.body_mut().read_to_string().ok());
    let ahora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    estado_de(resp.as_deref(), ahora)
}

/// Ventana propia con los ajustes del agente (WebKitGTK embebido; sin navegador).
/// Corre en otro proceso (`phonebox-bandeja --ajustes`) para que un fallo de la ventana no tumbe la bandeja.
fn ventana_ajustes() {
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoop};
    use tao::platform::unix::WindowExtUnix;
    use tao::window::WindowBuilder;
    use wry::{WebViewBuilder, WebViewBuilderExtUnix};
    let eventos = EventLoop::new();
    let Ok(ventana) = WindowBuilder::new().with_title("PhoneBox").with_inner_size(LogicalSize::new(1100.0, 760.0)).build(&eventos)
    else { eprintln!("phonebox-bandeja: no pude crear la ventana"); std::process::exit(1) };
    // build_gtk sirve en X11 y en Wayland (build solo en X11).
    let Some(caja) = ventana.default_vbox() else { std::process::exit(1) };
    let Ok(_web) = WebViewBuilder::new().with_url(AGENTE).build_gtk(caja)
    else { eprintln!("phonebox-bandeja: no pude crear el visor web"); std::process::exit(1) };
    eventos.run(move |e, _, flujo| {
        *flujo = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = e { *flujo = ControlFlow::Exit }
    });
}

/// Abre la ventana de ajustes; si ya hay una abierta no abre otra.
fn abrir_ajustes() {
    static ABIERTA: AtomicBool = AtomicBool::new(false);
    if ABIERTA.swap(true, Ordering::SeqCst) {
        return;
    }
    let hijo = std::env::current_exe().ok().and_then(|yo| Command::new(yo).arg("--ajustes").spawn().ok());
    match hijo {
        // El hilo espera al hijo apenas se cierra: sin zombis, y libera el candado.
        Some(mut h) => { std::thread::spawn(move || { let _ = h.wait(); ABIERTA.store(false, Ordering::SeqCst); }); }
        None => ABIERTA.store(false, Ordering::SeqCst),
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
                    let _ = lanzar(Command::new("systemctl").args(["--user", "restart", "phonebox"]));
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
    if std::env::args().nth(1).as_deref() == Some("--ajustes") {
        return ventana_ajustes();
    }
    // Si el panel aún no está listo (arranque de la sesión), reintenta en vez de caerse.
    let handle = loop {
        match (Bandeja { estado: consultar() }).spawn() {
            Ok(h) => break h,
            Err(e) => { eprintln!("phonebox-bandeja: sin bandeja del sistema ({e}); reintento en 5 s"); std::thread::sleep(Duration::from_secs(5)); }
        }
    };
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

    #[test]
    fn lastseen_en_el_futuro_no_cuenta() {
        let j = r#"[{"model":"x","lastSeen":9000000000000,"via":"USB"}]"#;
        assert_eq!(estado_de(Some(j), 5_000), Estado::SinTelefono);
    }

    #[test]
    fn texto_del_agente_se_limpia() {
        let j = format!(r#"[{{"model":"a\u001b[31mb{}","lastSeen":1000,"via":"USB"}}]"#, "z".repeat(80));
        let e = estado_de(Some(&j), 1000);
        let Estado::Conectado(t) = e else { panic!("{e:?} con {j}") };
        assert!(!t.contains('\u{1b}') && t.chars().count() <= 40 + " · USB".len());
    }
}
