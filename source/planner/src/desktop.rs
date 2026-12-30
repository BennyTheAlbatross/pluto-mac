use std::{
    env, fs,
    fs::{File, OpenOptions},
    io,
    path::PathBuf,
};

pub fn config_home() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
}

fn home() -> PathBuf {
    PathBuf::from(env::var_os("HOME").unwrap_or_else(|| ".".into()))
}

pub fn database_path() -> PathBuf {
    if let Some(path) = env::var_os("OMARCHY_PLANNER_DB") {
        return PathBuf::from(path);
    }
    let root = if cfg!(target_os = "macos") {
        home().join("Library/Application Support")
    } else {
        env::var_os("XDG_DATA_HOME")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home().join(".local/share"))
    };
    root.join("omarchy-planner/planner.sqlite3")
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WindowAction {
    Start,
    Show,
    Toggle,
}

impl WindowAction {
    fn file_contents(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Show => "show",
            Self::Toggle => "toggle",
        }
    }
}

pub struct WindowControl {
    _lock: File,
    events: PathBuf,
}

impl WindowControl {
    // A local directory queues show/toggle requests for the one window owner.
    // The OS releases the advisory lock if the process exits.
    pub fn acquire(db: &std::path::Path, action: WindowAction) -> io::Result<Option<Self>> {
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(db.with_extension("window-lock"))?;
        let events = db.with_extension("window-events");
        fs::create_dir_all(&events)?;
        match lock.try_lock() {
            Ok(()) => Ok(Some(Self {
                _lock: lock,
                events,
            })),
            Err(std::fs::TryLockError::WouldBlock) => {
                if action != WindowAction::Start {
                    let epoch = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_nanos();
                    let temporary = events.join(format!(".{epoch:020}-{}", std::process::id()));
                    let request = events.join(format!("{epoch:020}-{}.event", std::process::id()));
                    fs::write(&temporary, action.file_contents())?;
                    fs::rename(temporary, request)?;
                }
                Ok(None)
            }
            Err(std::fs::TryLockError::Error(error)) => Err(error),
        }
    }

    pub fn events(&self) -> &std::path::Path {
        &self.events
    }
}

pub fn window_actions(events: &std::path::Path) -> Vec<WindowAction> {
    let Ok(entries) = fs::read_dir(events) else {
        return Vec::new();
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "event")
        })
        .collect();
    files.sort_unstable();
    files
        .into_iter()
        .filter_map(|path| {
            let request = fs::read_to_string(&path).ok()?;
            fs::remove_file(path).ok()?;
            match request.as_str() {
                "show" => Some(WindowAction::Show),
                "toggle" => Some(WindowAction::Toggle),
                _ => None,
            }
        })
        .collect()
}

#[cfg(target_os = "macos")]
pub fn sketchybar() -> std::process::Command {
    std::process::Command::new(
        env::var_os("OMARCHY_PLANNER_SKETCHYBAR")
            .unwrap_or_else(|| "/opt/homebrew/bin/sketchybar".into()),
    )
}
