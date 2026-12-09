use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Label, Orientation,
};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

extern "C" {
    fn mc_detect_backend(out_path: *mut c_char, out_path_len: c_int) -> c_int;
    fn mc_backend_name(code: c_int) -> *const c_char;
    fn mc_launch_backend(code: c_int, path: *const c_char) -> c_int;
}

#[derive(Clone, Debug)]
struct BackendInfo {
    code: i32,
    path: String,
    name: String,
}

fn detect_backend() -> BackendInfo {
    let mut buf = vec![0 as c_char; 1024];
    let code = unsafe { mc_detect_backend(buf.as_mut_ptr(), buf.len() as c_int) as i32 };
    let c_path = unsafe { CStr::from_ptr(buf.as_ptr()) };
    let path = c_path.to_string_lossy().to_string();
    let name_ptr = unsafe { mc_backend_name(code as c_int) };
    let name = unsafe { CStr::from_ptr(name_ptr) }
        .to_string_lossy()
        .to_string();
    BackendInfo { code, path, name }
}

fn launch(info: &BackendInfo) -> Result<(), String> {
    let c_path = CString::new(info.path.clone()).map_err(|_| "Ruta inválida".to_string())?;
    let rc = unsafe { mc_launch_backend(info.code as c_int, c_path.as_ptr()) };
    if rc == 0 {
        Ok(())
    } else {
        Err("No se pudo iniciar el backend".to_string())
    }
}

fn build_ui(app: &Application) {
    let info = detect_backend();

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Zavrex Bedrock Launcher")
        .default_width(520)
        .default_height(320)
        .resizable(false)
        .build();

    let root = GtkBox::new(Orientation::Vertical, 16);
    root.set_margin_top(24);
    root.set_margin_bottom(24);
    root.set_margin_start(24);
    root.set_margin_end(24);
    root.set_valign(Align::Center);

    let title = Label::new(Some("Minecraft Bedrock"));
    title.add_css_class("title-1");
    title.set_halign(Align::Center);

    let subtitle = Label::new(Some("Launcher nativo para Linux (Rust + C++ + GTK4) — Zavrex Tonal / IXTELAVAR"));
    subtitle.add_css_class("dim-label");
    subtitle.set_halign(Align::Center);

    let backend_label = Label::new(Some(&format!("Backend detectado: {}", info.name)));
    backend_label.set_halign(Align::Center);
    backend_label.set_wrap(true);

    let detail = if info.code == 0 {
        "No se encontró mcpelauncher instalado.\n\nProyecto no oficial de IXTELAVAR S.A.S. (Zavrex Tonal).\n\
Para jugar Bedrock en Linux necesitas mcpelauncher y una copia legítima del juego.\n\
Instalación recomendada:\n  flatpak install flathub io.mrarm.mcpelauncher\n\n\
Nota: no existe cliente Bedrock nativo oficial para Linux; este launcher usa un backend nativo en Linux \
(no el contenedor Android), pero el juego sigue siendo la versión Bedrock a través de mcpelauncher."
            .to_string()
    } else {
        format!("Ruta/comando: {}\n\nListo para iniciar.", info.path)
    };

    let detail_label = Label::new(Some(&detail));
    detail_label.set_wrap(true);
    detail_label.set_halign(Align::Start);
    detail_label.set_selectable(true);

    let status = Label::new(Some(""));
    status.set_halign(Align::Center);
    status.set_wrap(true);

    let buttons = GtkBox::new(Orientation::Horizontal, 12);
    buttons.set_halign(Align::Center);

    let play_btn = Button::with_label("Jugar");
    play_btn.add_css_class("suggested-action");
    play_btn.add_css_class("pill");
    play_btn.set_sensitive(info.code != 0);

    let install_btn = Button::with_label("Instalar backend");
    install_btn.add_css_class("pill");

    let folder_btn = Button::with_label("Abrir datos");
    folder_btn.add_css_class("pill");

    let help_btn = Button::with_label("Guía");
    help_btn.add_css_class("pill");

    let close_btn = Button::with_label("Cerrar");
    close_btn.add_css_class("pill");

    let status_clone = status.clone();
    let info_clone = info.clone();
    play_btn.connect_clicked(move |_| {
        match launch(&info_clone) {
            Ok(_) => {
                status_clone.set_text("Minecraft Bedrock se está iniciando...");
            }
            Err(e) => {
                status_clone.set_text(&format!("Error: {}", e));
            }
        }
    });

    let status_clone2 = status.clone();
    install_btn.connect_clicked(move |_| {
        // Try to open the Flatpak ref in a software manager; fallback to docs.
        let try_flatpak = std::process::Command::new("xdg-open")
            .arg("https://flathub.org/apps/io.mrarm.mcpelauncher")
            .spawn();
        if try_flatpak.is_ok() {
            status_clone2.set_text("Se abrió la página de instalación de mcpelauncher (Flathub).");
        } else {
            status_clone2.set_text("No se pudo abrir el navegador. Instala: flatpak install flathub io.mrarm.mcpelauncher");
        }
    });

    let status_clone3 = status.clone();
    folder_btn.connect_clicked(move |_| {
        let home = std::env::var("HOME").unwrap_or_default();
        let path = format!("{}/.local/share/mcpelauncher", home);
        let p = std::path::Path::new(&path);
        let target = if p.exists() { path } else { home.clone() };
        match std::process::Command::new("xdg-open").arg(&target).spawn() {
            Ok(_) => status_clone3.set_text(&format!("Se abrió: {}", target)),
            Err(_) => status_clone3.set_text(&format!("No se pudo abrir la carpeta: {}", target)),
        }
    });

    let status_clone4 = status.clone();
    help_btn.connect_clicked(move |_| {
        let _ = std::process::Command::new("xdg-open")
            .arg("https://mcpelauncher.readthedocs.io/en/latest/getting_started/index.html")
            .spawn();
        status_clone4.set_text("Se abrió la guía de instalación en el navegador.");
    });

    let window_clone = window.clone();
    close_btn.connect_clicked(move |_| {
        window_clone.close();
    });

    buttons.append(&play_btn);
    buttons.append(&install_btn);
    buttons.append(&folder_btn);
    buttons.append(&help_btn);
    buttons.append(&close_btn);

    root.append(&title);
    root.append(&subtitle);
    root.append(&backend_label);
    root.append(&detail_label);
    root.append(&buttons);
    root.append(&status);

    window.set_child(Some(&root));
    window.present();
}

fn print_help() {
    println!("Zavrex Bedrock Launcher");
    println!("Launcher nativo para Minecraft Bedrock en Linux (no oficial)");
    println!();
    println!("Uso:");
    println!("  zavrex-bedrock-launcher           Abre la interfaz gráfica");
    println!("  zavrex-bedrock-launcher --check   Detecta el backend y sale");
    println!("  zavrex-bedrock-launcher --version Muestra la versión");
    println!("  zavrex-bedrock-launcher --help    Muestra esta ayuda");
}

fn print_check() {
    let info = detect_backend();
    println!("backend_code={}", info.code);
    println!("backend_name={}", info.name);
    println!("backend_path={}", info.path);
    if info.code == 0 {
        println!("status=not-found");
        println!("suggestion=flatpak install flathub io.mrarm.mcpelauncher");
    } else {
        println!("status=ready");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return;
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("zavrex-bedrock-launcher {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.iter().any(|a| a == "--check") {
        print_check();
        return;
    }

    // Ensure GTK can work in typical desktop sessions
    let app = Application::builder()
        .application_id("com.ixtelavar.zavrex.bedrocklauncher")
        .build();

    app.connect_activate(build_ui);
    app.run();
}
