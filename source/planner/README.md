# Omarchy Planner

A compact native planner. **Tasks** holds the active checklist. In the **Notes** tab, click **+** and give the new note a name. Each note saves its own text. Use a task’s **Later** button to set it aside, then **Restore** in the **Later** tab to return it to Tasks. **Goals** holds editable objectives with categories and optional deadlines. Link tasks to a goal from the task dropdown. Upgrading from the dated planner brings existing tasks into one checklist and merges earlier notes in chronological order.

## Build and run

Install Rust 1.89 or later and the platform development tools (Xcode Command Line Tools on macOS, or a C compiler and OpenGL, Wayland, and X11 development libraries on Linux). Then run:

```sh
cargo build --release --locked
./target/release/omarchy-planner open
```

The default SQLite file is `~/Library/Application Support/omarchy-planner/planner.sqlite3` on macOS or `${XDG_DATA_HOME:-$HOME/.local/share}/omarchy-planner/planner.sqlite3` on Linux. Set `OMARCHY_PLANNER_DB` to use a different file, for example for testing. Edits save as you make them. There is no network activity at runtime.

On macOS the planner is a borderless, resident panel. Its window stays in memory when dismissed and shows without an animation. The SketchyBar launcher anchors it to the bar, with a top-right fallback if item geometry is unavailable. Linux keeps a regular egui window.

The window follows `${XDG_CONFIG_HOME:-$HOME/.config}/sketchybar/theme.sh` while it is open. On Linux or a custom setup, point `OMARCHY_PLANNER_THEME` to a compatible palette file. Its shell assignments are parsed as text. A built-in dark theme is used when the file is missing.

## Keyboard

| Shortcut | Action |
| --- | --- |
| h / l | Switch to the previous or next planner tab in Normal mode |
| j / k | Move to the next or previous control in Normal mode |
| i | Edit the focused text field or focus the add field |
| Ctrl+Tab | Cycle through Tasks, Goals, Later, and Notes |
| Ctrl+N | Focus the add field or start a new note |
| Tab / Shift+Tab | Move between controls |
| Enter | Submit the add field or activate a focused button |
| Escape | Return to Normal mode while editing, or dismiss the macOS dropdown from Normal mode |

## CLI

```sh
omarchy-planner count                   # Prints active checklist completed/total, for example 2/5
omarchy-planner add "Submit the report" # Adds to the checklist
omarchy-planner open                     # Opens or focuses the window
omarchy-planner toggle                   # Shows or dismisses the window
omarchy-planner start                    # Starts hidden on macOS
```

## SketchyBar and AeroSpace

Copy the release binary to `~/.local/bin/omarchy-planner`. Copy the scripts under `integration/sketchybar` to `~/.config/sketchybar/plugins-omarchy/planner/`. Source `item.sh` from `sketchybarrc` after the default item style is set. Click the Planner item to toggle the panel. Loading the item also starts the planner hidden, and reloading the bar reuses the running window. The Omarchy theme picker regenerates the palette the planner reads.

In AeroSpace, add this to `[mode.main.binding]` and reload the config:

```toml
alt-p = 'exec-and-forget "$HOME/.local/bin/omarchy-planner" toggle'
```

The Omarchy Mac mapping uses Option as Super. Add `exec-and-forget "$HOME/.local/bin/omarchy-planner" start` to AeroSpace's startup commands to prewarm it at login. If AeroSpace detects the panel, keep it floating:

```toml
[[on-window-detected]]
if.window-title-regex-substring = '^Omarchy Planner$'
run = 'layout floating'
```
