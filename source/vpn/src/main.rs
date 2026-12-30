#[cfg(target_os = "macos")]
mod macos;
mod theme;

use eframe::egui::{self, RichText};
use serde_json::Value;
use std::{
    io,
    process::Command,
    sync::mpsc,
    time::{Duration, Instant},
};

mod desktop {
    use std::{env, path::PathBuf};
    pub fn config_home() -> PathBuf {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config")
            })
    }
}

const SCUTIL: &str = "/usr/sbin/scutil";
const TAILSCALE: &str = "/usr/local/bin/tailscale";
const VPN_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.NetworkExtensionSettingsUI.NESettingsUIExtension";
const EUROPE: &str = "Toggle Corporate VPN Europe";

#[derive(Clone)]
struct Service {
    id: String,
    name: String,
    status: String,
    tailscale: bool,
}

#[derive(Clone)]
struct Account {
    id: String,
    label: String,
    selected: bool,
}

enum Action {
    Refresh,
    Toggle(Service),
    Account(String),
    Europe,
    Settings,
}

fn run(bin: &str, args: &[&str]) -> io::Result<String> {
    let out = Command::new(bin)
        .args(args)
        .env("TAILSCALE_BE_CLI", "1")
        .output()?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let error = String::from_utf8_lossy(&out.stderr);
        Err(io::Error::other(
            error
                .lines()
                .find(|line| !line.trim().is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| format!("Command exited with {}", out.status)),
        ))
    }
}

fn parse_services(text: &str) -> Vec<Service> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim().strip_prefix('*')?.trim_start();
            let (status, details) = line.strip_prefix('(')?.split_once(')')?;
            let id = details.split_whitespace().next()?;
            if id.len() != 36 || !id.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-') {
                return None;
            }
            let (_, label) = details.split_once('"')?;
            let (name, provider) = label.rsplit_once('"')?;
            Some(Service {
                id: id.into(),
                name: name.into(),
                status: status.into(),
                tailscale: provider.to_ascii_lowercase().contains("tailscale"),
            })
        })
        .collect()
}

fn accounts() -> Vec<Account> {
    let Ok(raw) = run(TAILSCALE, &["switch", "--list", "--json"]) else {
        return Vec::new();
    };
    let Ok(rows) = serde_json::from_str::<Vec<Value>>(&raw) else {
        return Vec::new();
    };
    rows.iter()
        .filter_map(|row| {
            let id = row["id"].as_str()?.to_owned();
            let label = ["nickname", "tailnet"]
                .iter()
                .find_map(|field| row[*field].as_str().filter(|s| !s.is_empty()))?;
            Some(Account {
                id,
                label: label.to_owned(),
                selected: row["selected"].as_bool().unwrap_or(false),
            })
        })
        .collect()
}

fn perform(action: Action) -> io::Result<()> {
    match action {
        Action::Refresh => {}
        Action::Europe => {
            run("/usr/bin/shortcuts", &["run", EUROPE])?;
        }
        Action::Settings => {
            run("/usr/bin/open", &[VPN_SETTINGS])?;
        }
        Action::Account(id) => {
            run(TAILSCALE, &["switch", &id])?;
        }
        Action::Toggle(service) => {
            let connecting = service.status == "Disconnected";
            if service.tailscale {
                run(TAILSCALE, &[if connecting { "up" } else { "down" }])?;
            } else {
                run(
                    SCUTIL,
                    &[
                        "--nc",
                        if connecting { "start" } else { "stop" },
                        &service.id,
                    ],
                )?;
            }
        }
    }
    Ok(())
}

struct Snapshot {
    services: Vec<Service>,
    accounts: Vec<Account>,
    message: Option<String>,
}

struct App {
    theme: theme::Theme,
    snapshot: Option<Snapshot>,
    pending: Option<mpsc::Receiver<Snapshot>>,
    next_refresh: Instant,
    was_focused: bool,
}

impl App {
    fn start(&mut self, action: Action, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        let (send, receive) = mpsc::channel();
        self.pending = Some(receive);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut message = perform(action).err().map(|e| e.to_string());
            let services = match run(SCUTIL, &["--nc", "list"]) {
                Ok(text) => parse_services(&text),
                Err(e) => {
                    message.get_or_insert_with(|| e.to_string());
                    Vec::new()
                }
            };
            let accounts = if services.iter().any(|s| s.tailscale) {
                accounts()
            } else {
                Vec::new()
            };
            let _ = send.send(Snapshot {
                services,
                accounts,
                message,
            });
            ctx.request_repaint();
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.theme.refresh(ctx);
        if let Some(receive) = &self.pending {
            if let Ok(snapshot) = receive.try_recv() {
                self.snapshot = Some(snapshot);
                self.pending = None;
                self.next_refresh = Instant::now() + Duration::from_secs(4);
            }
        }
        if self.pending.is_none() && Instant::now() >= self.next_refresh {
            self.start(Action::Refresh, ctx);
        }
        let focused = ctx.input(|i| i.focused);
        if (self.was_focused && !focused) || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.was_focused |= focused;
        let mut action = None;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(16),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_enabled_ui(self.pending.is_none(), |ui| {
                        let europe = self.snapshot.as_ref().and_then(|snapshot| {
                            snapshot.services.iter().find(|service| {
                                service.name.eq_ignore_ascii_case("Corporate VPN Europe")
                            })
                        });
                        ui.horizontal(|ui| {
                            if ui
                                .button("Corporate VPN Europe")
                                .on_hover_text("Toggle connection")
                                .clicked()
                            {
                                action = Some(Action::Europe);
                            }
                            connection_status(ui, europe.map(|service| service.status.as_str()));
                        });
                        if let Some(snapshot) = &self.snapshot {
                            for service in &snapshot.services {
                                if europe.is_some_and(|europe| europe.id == service.id) {
                                    continue;
                                }
                                ui.horizontal(|ui| {
                                    let can_toggle = matches!(
                                        service.status.as_str(),
                                        "Connected" | "Disconnected"
                                    );
                                    if ui
                                        .add_enabled(can_toggle, egui::Button::new(&service.name))
                                        .on_hover_text(if service.status == "Connected" {
                                            "Disconnect"
                                        } else {
                                            "Connect"
                                        })
                                        .clicked()
                                    {
                                        action = Some(Action::Toggle(service.clone()));
                                    }
                                    connection_status(ui, Some(&service.status));
                                });
                            }
                            if snapshot.accounts.len() > 1 {
                                ui.separator();
                                ui.label(RichText::new("Tailscale accounts").strong());
                                for account in &snapshot.accounts {
                                    if ui
                                        .selectable_label(account.selected, &account.label)
                                        .clicked()
                                        && !account.selected
                                    {
                                        action = Some(Action::Account(account.id.clone()));
                                    }
                                }
                            }
                        }
                        if ui.button("VPN Settings…").clicked() {
                            action = Some(Action::Settings);
                        }
                    });
                    if self.pending.is_some() && self.snapshot.is_none() {
                        ui.spinner();
                    }
                    if let Some(message) = self.snapshot.as_ref().and_then(|s| s.message.as_ref()) {
                        ui.colored_label(ui.visuals().error_fg_color, message);
                    }
                });
            });
        if let Some(action) = action {
            self.start(action, ctx);
        }
        ctx.request_repaint_after(Duration::from_millis(400));
    }
}

fn connection_status(ui: &mut egui::Ui, status: Option<&str>) {
    match status {
        Some("Connected") => {
            ui.colored_label(
                ui.visuals().selection.bg_fill,
                RichText::new("● On").strong(),
            );
        }
        Some("Disconnected") => {
            ui.label("○ Off");
        }
        Some(status) => {
            ui.label(status);
        }
        None => {
            ui.label("Unknown").on_hover_text("macOS does not report this VPN profile here. Check VPN Settings for its current state.");
        }
    }
}

fn main() -> eframe::Result {
    #[cfg(target_os = "macos")]
    let anchors = macos::read_anchors();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("omarchy-vpn")
            .with_inner_size([268.0, 166.0])
            .with_decorations(false)
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Omarchy VPN",
        options,
        Box::new(move |cc| {
            #[cfg(target_os = "macos")]
            macos::attach(cc, &anchors)?;
            let mut app = App {
                theme: theme::Theme::new(),
                snapshot: None,
                pending: None,
                next_refresh: Instant::now(),
                was_focused: false,
            };
            app.theme.refresh(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_vpn_name_and_state_without_using_display_name_as_id() {
        let services = parse_services(
            "Available services\n* (Disconnected)   00000000-0000-4000-8000-000000000001 VPN (io.tailscale.ipn.macsys) \"Tailscale\" [VPN:io.tailscale.ipn.macsys]\n",
        );
        assert_eq!(services.len(), 1);
        assert!(services[0].tailscale);
        assert_eq!(services[0].status, "Disconnected");
    }
}
