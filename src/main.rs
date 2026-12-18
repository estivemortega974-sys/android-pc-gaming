#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod diagnostic;

use diagnostic::{collect_pc_info, evaluate, report_text, test_engine, Check, PcInfo, Status};
use eframe::egui;
use std::path::PathBuf;

struct App {
    info: Option<PcInfo>,
    checks: Vec<Check>,
    message: String,
}

impl Default for App {
    fn default() -> Self {
        Self {
            info: None,
            checks: Vec::new(),
            message: "Pulsa «Analizar mi PC». No se envía nada a internet.".into(),
        }
    }
}

impl App {
    fn analyze(&mut self) {
        match collect_pc_info() {
            Ok(info) => {
                self.checks = evaluate(&info);
                self.info = Some(info);
                self.message = "Análisis terminado. Revisa los puntos en amarillo o rojo.".into();
            }
            Err(error) => {
                self.message = error;
            }
        }
    }

    fn enable_whpx(&mut self) {
        // Pide permiso de administrador (UAC) y activa las dos
        // características que necesita el motor. No reinicia solo:
        // el usuario decide cuándo reiniciar.
        let script = "$ErrorActionPreference='Continue'\r\n\
Enable-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform -All -NoRestart\r\n\
Enable-WindowsOptionalFeature -Online -FeatureName VirtualMachinePlatform -All -NoRestart\r\n\
Write-Host ''\r\n\
Write-Host 'Listo. Cierra esta ventana, reinicia el PC y vuelve a analizar.' -ForegroundColor Green\r\n\
Read-Host 'Pulsa Enter para cerrar'\r\n";
        let path = std::env::temp_dir().join("android-pc-gaming-activar-whpx.ps1");
        if let Err(error) = std::fs::write(&path, script) {
            self.message = format!("No se pudo preparar la activación: {error}");
            return;
        }
        let command = format!(
            "Start-Process powershell -Verb RunAs -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{}\"'",
            path.display()
        );
        match std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &command])
            .spawn()
        {
            Ok(_) => {
                self.message =
                    "Acepta el permiso de administrador, espera a que termine, reinicia el PC y vuelve a analizar."
                        .into()
            }
            Err(error) => self.message = format!("No se pudo abrir la activación: {error}"),
        }
    }

    fn export(&mut self) {
        let Some(info) = &self.info else {
            self.message = "Primero analiza el PC.".into();
            return;
        };
        let report = report_text(info, &self.checks);
        let mut path = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .map(|home| home.join("Documents"))
            .unwrap_or_else(|| PathBuf::from("."));
        path.push("Android-PC-Gaming-diagnostico.txt");
        match std::fs::write(&path, report) {
            Ok(()) => self.message = format!("Informe guardado en {}", path.display()),
            Err(error) => self.message = format!("No se pudo guardar el informe: {error}"),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);
            ui.heading("Android PC Gaming");
            ui.label("Android 17 como aplicación de Windows · desde Windows 10 en adelante");
            ui.label("v0.1.6 · Base limpia · Diagnóstico del PC");
            ui.add_space(8.0);
            ui.colored_label(
                egui::Color32::from_rgb(255, 193, 7),
                "Todavía no incluye Android. Esta primera pieza comprueba si tu PC puede entrar al proyecto.",
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Analizar mi PC").clicked() {
                    self.analyze();
                }
                if ui.button("Activar WHPX").clicked() {
                    self.enable_whpx();
                }
                if ui.button("Probar motor").clicked() {
                    self.message = test_engine();
                }
                if ui.button("Guardar informe").clicked() {
                    self.export();
                }
                if ui.button("Copiar informe").clicked() {
                    if let Some(info) = &self.info {
                        ui.ctx().copy_text(report_text(info, &self.checks));
                        self.message = "Informe copiado. Pégalo en el chat para revisarlo.".into();
                    } else {
                        self.message = "Primero analiza el PC.".into();
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(&self.message);
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.checks.is_empty() {
                    ui.label("Se comprobará:");
                    ui.label("• Windows 10 22H2 o Windows 11 x64");
                    ui.label("• Virtualización Intel VT-x / AMD-V");
                    ui.label("• Windows Hypervisor Platform (WHPX)");
                    ui.label("• RAM, procesador, GPU y espacio libre");
                    ui.add_space(10.0);
                    ui.label("Perfil inicial de Free Fire: WASD mueve, ratón mira, clic izquierdo dispara, clic derecho apunta, Shift corre, Espacio salta y R recarga. Sin macros.");
                } else {
                    for check in &self.checks {
                        let color = match check.status {
                            Status::Ok => egui::Color32::from_rgb(76, 201, 120),
                            Status::Warn => egui::Color32::from_rgb(255, 193, 7),
                            Status::Fail => egui::Color32::from_rgb(255, 92, 92),
                            Status::Unknown => egui::Color32::GRAY,
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.colored_label(color, check.status.label());
                            ui.strong(check.name);
                        });
                        ui.label(&check.detail);
                        ui.add_space(6.0);
                    }
                }
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([860.0, 640.0])
            .with_min_inner_size([640.0, 480.0])
            .with_title("Android PC Gaming — Diagnóstico Windows 10+"),
        ..Default::default()
    };
    eframe::run_native(
        "Android PC Gaming",
        options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    )
}
