mod desktop;
#[cfg(target_os = "macos")]
mod macos;
mod model;
mod storage;
mod theme;
mod ui;

use desktop::{WindowAction, WindowControl, database_path};
use eframe::egui;
use std::{env, error::Error, fs, process::ExitCode};

const HELP: &str = "omarchy-planner [open|toggle|start|count|add <task>]
  open    Open or focus the planner (default)
  toggle  Show or dismiss the planner
  start   Start the macOS planner hidden
  count   Print the completed/total count
  add     Add a task to the checklist";

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "open".into());
    let rest: Vec<_> = args.collect();
    if matches!(command.as_str(), "-h" | "--help" | "help") {
        println!("{HELP}");
        return Ok(());
    }
    let title = rest.join(" ");
    match command.as_str() {
        "add" if !title.trim().is_empty() => {}
        "open" | "toggle" | "count" if rest.is_empty() => {}
        "start" if cfg!(target_os = "macos") && rest.is_empty() => {}
        _ => return Err(format!("Invalid arguments\n{HELP}").into()),
    }

    let path = database_path();
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    match command.as_str() {
        "count" => {
            let (done, total) = storage::Store::open(&path)?.counts()?;
            println!("{done}/{total}");
        }
        "add" => {
            storage::Store::open(&path)?.add_task(&title)?;
        }
        _ => {
            let action = match command.as_str() {
                "start" => WindowAction::Start,
                "toggle" => WindowAction::Toggle,
                _ => WindowAction::Show,
            };
            if let Some(window) = WindowControl::acquire(&path, action)? {
                #[cfg(target_os = "macos")]
                let events = window.events().to_owned();
                let planner = ui::Planner::new(storage::Store::open(&path)?, window)?;
                let mut viewport = egui::ViewportBuilder::default()
                    .with_app_id("omarchy-planner")
                    .with_inner_size([620.0, 510.0])
                    .with_min_inner_size([490.0, 420.0]);
                if cfg!(target_os = "macos") {
                    viewport = viewport.with_decorations(false).with_active(false);
                }
                let options = eframe::NativeOptions {
                    viewport,
                    vsync: true,
                    ..Default::default()
                };
                eframe::run_native(
                    "Omarchy Planner",
                    options,
                    Box::new(move |_cc| {
                        #[cfg(target_os = "macos")]
                        macos::attach(_cc, events, action)?;
                        Ok(Box::new(planner))
                    }),
                )?;
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("omarchy-planner: {error}");
            ExitCode::FAILURE
        }
    }
}
