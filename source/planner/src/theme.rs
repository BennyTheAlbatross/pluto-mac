use crate::desktop::config_home;
use eframe::egui::{self, Color32};
use std::{env, fs, path::PathBuf};

pub struct Theme {
    path: PathBuf,
    source: Option<String>,
}

fn color(text: &str, name: &str, fallback: [u8; 3]) -> Color32 {
    let value = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("export "))
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| *key == name)
        .and_then(|(_, value)| {
            let hex = value.trim().trim_matches(['\'', '"']).strip_prefix("0x")?;
            (hex.len() == 8)
                .then(|| u32::from_str_radix(hex, 16).ok())
                .flatten()
        });
    value
        .map(|rgb| Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8))
        .unwrap_or_else(|| Color32::from_rgb(fallback[0], fallback[1], fallback[2]))
}

impl Theme {
    pub fn new() -> Self {
        Self {
            path: env::var_os("OMARCHY_PLANNER_THEME")
                .map(PathBuf::from)
                .unwrap_or_else(|| config_home().join("sketchybar/theme.sh")),
            source: None,
        }
    }

    pub fn refresh(&mut self, ctx: &egui::Context) {
        let text = fs::read_to_string(&self.path).unwrap_or_default();
        if self.source.as_ref() == Some(&text) {
            return;
        }
        let bg = color(&text, "BG", [16, 19, 21]);
        let dark = color(&text, "DARKBG", [12, 14, 16]);
        let fg = color(&text, "FG", [202, 204, 204]);
        let accent = color(&text, "ACCENT", [121, 129, 134]);
        let muted = color(&text, "MUTED", [75, 78, 85]);
        let selected = color(&text, "SEL", [45, 52, 57]);
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.button_padding = egui::vec2(10.0, 4.0);
        style.visuals = if text
            .lines()
            .any(|line| line.trim() == "export THEME_MODE=\"light\"")
        {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        let visuals = &mut style.visuals;
        visuals.panel_fill = bg;
        visuals.window_fill = bg;
        visuals.extreme_bg_color = dark;
        visuals.faint_bg_color = dark;
        visuals.override_text_color = Some(fg);
        visuals.selection.bg_fill = accent;
        visuals.selection.stroke.color =
            if accent.r() as u16 + accent.g() as u16 + accent.b() as u16 > 384 {
                Color32::BLACK
            } else {
                Color32::WHITE
            };
        visuals.hyperlink_color = accent;
        visuals.error_fg_color = color(&text, "WARN", [222, 97, 69]);
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            widget.bg_fill = selected;
            widget.weak_bg_fill = selected;
            widget.bg_stroke.color = muted;
            widget.fg_stroke.color = fg;
        }
        ctx.set_style(style);
        self.source = Some(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_from_the_theme_picker_change_the_live_palette() -> std::io::Result<()> {
        let path =
            std::env::temp_dir().join(format!("omarchy-planner-theme-{}", std::process::id()));
        let mut theme = Theme { path, source: None };
        let ctx = egui::Context::default();
        fs::write(
            &theme.path,
            "export THEME_MODE=\"dark\"\nexport BG=0xff102030\n",
        )?;
        theme.refresh(&ctx);
        assert_eq!(
            ctx.style().visuals.panel_fill,
            Color32::from_rgb(16, 32, 48)
        );
        fs::write(
            &theme.path,
            "export THEME_MODE=\"light\"\nexport BG=0xffe0e1e2\n",
        )?;
        theme.refresh(&ctx);
        assert_eq!(
            ctx.style().visuals.panel_fill,
            Color32::from_rgb(224, 225, 226)
        );
        assert!(!ctx.style().visuals.dark_mode);
        fs::remove_file(theme.path)?;
        Ok(())
    }
}
