#[cfg(not(target_os = "macos"))]
use crate::theme::Theme;
use crate::{
    desktop::WindowControl,
    model::{Goal, Note, Task, valid_deadline},
    storage::Store,
};
use eframe::egui::{self, Color32, Key, Modifiers, RichText};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Tasks,
    Goals,
    Later,
    Notes,
}

impl Tab {
    fn step(self, forward: bool) -> Self {
        match (self, forward) {
            (Self::Tasks, true) | (Self::Later, false) => Self::Goals,
            (Self::Goals, true) | (Self::Notes, false) => Self::Later,
            (Self::Later, true) | (Self::Tasks, false) => Self::Notes,
            (Self::Notes, true) | (Self::Goals, false) => Self::Tasks,
        }
    }
}

pub struct Planner {
    store: Store,
    _window: WindowControl,
    #[cfg(not(target_os = "macos"))]
    theme: Theme,
    tab: Tab,
    tasks: Vec<Task>,
    goals: Vec<Goal>,
    notes: Vec<Note>,
    active_note: i64,
    draft_note: Option<String>,
    reveal_note: bool,
    draft_task: String,
    draft_goal: String,
    focus_new: bool,
    inserting: bool,
    error: Option<String>,
    delete_goal: Option<i64>,
    version: i64,
    next_check: Instant,
}

impl Planner {
    pub fn new(store: Store, window: WindowControl) -> rusqlite::Result<Self> {
        // Read the version first so an external write during the initial load
        // is picked up by the next poll.
        let version = store.version()?;
        Ok(Self {
            tasks: store.tasks()?,
            goals: store.goals()?,
            notes: store.notes()?,
            active_note: 1,
            draft_note: None,
            reveal_note: false,
            store,
            _window: window,
            #[cfg(not(target_os = "macos"))]
            theme: Theme::new(),
            tab: Tab::Tasks,
            draft_task: String::new(),
            draft_goal: String::new(),
            focus_new: false,
            inserting: false,
            error: None,
            delete_goal: None,
            version,
            next_check: Instant::now(),
        })
    }

    fn record<T>(&mut self, result: rusqlite::Result<T>) -> Option<T> {
        match result {
            Ok(value) => {
                self.error = None;
                Some(value)
            }
            Err(error) => {
                self.error = Some(error.to_string());
                None
            }
        }
    }

    fn refresh_tasks(&mut self) {
        let result = self.store.tasks();
        if let Some(tasks) = self.record(result) {
            self.tasks = tasks;
        }
    }

    fn refresh_goals(&mut self) {
        let result = self.store.goals();
        if let Some(goals) = self.record(result) {
            self.goals = goals;
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        if now >= self.next_check {
            self.next_check = now + Duration::from_millis(500);
            #[cfg(not(target_os = "macos"))]
            for action in crate::desktop::window_actions(self._window.events()) {
                match action {
                    crate::desktop::WindowAction::Toggle => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close)
                    }
                    crate::desktop::WindowAction::Show => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                    crate::desktop::WindowAction::Start => {}
                }
            }
            #[cfg(target_os = "macos")]
            crate::macos::refresh_theme();
            #[cfg(not(target_os = "macos"))]
            self.theme.refresh(ctx);
            if let Ok(version) = self.store.version()
                && version != self.version
            {
                self.version = version;
                self.refresh_tasks();
                self.refresh_goals();
            }
        }
        ctx.request_repaint_after(self.next_check.saturating_duration_since(now));
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "macos")]
        if !egui::Popup::is_any_open(ctx)
            && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            crate::macos::dismiss();
        }
        let ctrl = Modifiers::CTRL;
        if ctx.input_mut(|input| input.consume_key(ctrl, Key::Tab)) {
            self.switch_tab(ctx, true);
        }
        if self.tab != Tab::Later && ctx.input_mut(|input| input.consume_key(ctrl, Key::N)) {
            self.focus_new = true;
        }
    }

    fn switch_tab(&mut self, ctx: &egui::Context, forward: bool) {
        if let Some(id) = ctx.memory(|memory| memory.focused()) {
            ctx.memory_mut(|memory| memory.surrender_focus(id));
        }
        self.tab = self.tab.step(forward);
        self.inserting = false;
        self.focus_new = false;
    }

    fn focused_editor(ctx: &egui::Context) -> bool {
        ctx.memory(|memory| memory.focused())
            .is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some())
    }

    fn tasks_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.draft_task)
                    .id_salt("draft_task")
                    .desired_width((ui.available_width() - 63.0).max(60.0))
                    .hint_text("Add a task"),
            );
            if std::mem::take(&mut self.focus_new) {
                field.request_focus();
                self.inserting = true;
            }
            let enter = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            let ready = !self.draft_task.trim().is_empty();
            if (ui.add_enabled(ready, egui::Button::new("Add")).clicked() || enter) && ready {
                let result = self.store.add_task(&self.draft_task);
                if self.record(result).is_some() {
                    self.draft_task.clear();
                    self.refresh_tasks();
                }
                field.request_focus();
                self.inserting = true;
            }
        });

        self.checklist(ui, false);
    }

    fn notes_tab(&mut self, ui: &mut egui::Ui) {
        let reveal_note = std::mem::take(&mut self.reveal_note);
        let add_shortcut = std::mem::take(&mut self.focus_new);
        let add_clicked = ui
            .horizontal(|ui| {
                let add_clicked = ui
                    .add_enabled(self.draft_note.is_none(), egui::Button::new("+"))
                    .on_hover_text("Add a note tab")
                    .clicked();
                egui::ScrollArea::horizontal()
                    .id_salt("note_tabs")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for note in &self.notes {
                                let tab = ui.push_id(note.id, |ui| {
                                    ui.selectable_value(&mut self.active_note, note.id, &note.title)
                                });
                                if reveal_note && self.active_note == note.id {
                                    tab.inner.scroll_to_me(Some(egui::Align::Max));
                                }
                            }
                        });
                    });
                add_clicked
            })
            .inner;
        let focus_name = add_clicked || add_shortcut;
        if focus_name {
            self.draft_note.get_or_insert_with(String::new);
        }
        if let Some(title) = &mut self.draft_note {
            let (add, cancel) = ui
                .horizontal(|ui| {
                    let field = ui.add(
                        egui::TextEdit::singleline(title)
                            .id_salt("note_tab_name")
                            .hint_text("Tab name")
                            .desired_width(160.0),
                    );
                    if focus_name {
                        field.request_focus();
                        self.inserting = true;
                    }
                    let enter =
                        field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
                    let ready = !title.trim().is_empty();
                    let add = ui.add_enabled(ready, egui::Button::new("Add")).clicked();
                    (ready && (add || enter), ui.button("Cancel").clicked())
                })
                .inner;
            if cancel {
                self.draft_note = None;
            } else if add {
                let result = self.store.add_note(title);
                if let Some(note) = self.record(result) {
                    self.active_note = note.id;
                    self.notes.push(note);
                    self.draft_note = None;
                    self.reveal_note = true;
                    ui.ctx().request_repaint();
                }
            }
        }

        let Some(note) = self
            .notes
            .iter_mut()
            .find(|note| note.id == self.active_note)
        else {
            return;
        };
        let height = ui.available_height().max(65.0);
        let editor = egui::ScrollArea::vertical()
            .id_salt(("note_body", note.id))
            .max_height(height)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut note.body)
                        .id_salt(("note_editor", note.id))
                        .desired_width(f32::INFINITY)
                        .min_size(egui::vec2(0.0, height - 8.0))
                        .hint_text("Write a note"),
                )
            })
            .inner;
        if reveal_note {
            editor.request_focus();
            self.inserting = true;
        }
        if editor.changed() {
            let result = self.store.save_note(note);
            self.record(result);
        }
    }

    fn checklist(&mut self, ui: &mut egui::Ui, deferred: bool) {
        let mut edit = None;
        let mut reorder = None;
        let mut delete = None;
        let mut transfer = None;
        let visible: Vec<_> = (0..self.tasks.len())
            .filter(|&index| self.tasks[index].deferred == deferred)
            .collect();
        let (move_label, move_hint) = if deferred {
            ("Restore", "Move back to Tasks")
        } else {
            ("Later", "Move to Later")
        };
        egui::ScrollArea::vertical()
            .id_salt(("checklist", deferred))
            .max_height(ui.available_height())
            .show(ui, |ui| {
                if visible.is_empty() {
                    ui.weak(if deferred {
                        "No tasks saved for later."
                    } else {
                        "No tasks yet."
                    });
                }
                for (row, &index) in visible.iter().enumerate() {
                    let task = &mut self.tasks[index];
                    ui.push_id(task.id, |ui| {
                        ui.horizontal(|ui| {
                            let checked = ui
                                .checkbox(&mut task.done, "")
                                .on_hover_text("Toggle completion")
                                .changed();
                            let title = ui.add(
                                egui::TextEdit::singleline(&mut task.title)
                                    .desired_width((ui.available_width() - 270.0).max(55.0))
                                    .hint_text("Task title"),
                            );
                            let previous_goal = task.goal_id;
                            let goal_title = self
                                .goals
                                .iter()
                                .find(|goal| Some(goal.id) == task.goal_id)
                                .map_or("No goal", |goal| goal.title.as_str());
                            egui::ComboBox::from_id_salt("link")
                                .width(78.0)
                                .truncate()
                                .selected_text(goal_title)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut task.goal_id, None, "No goal");
                                    for goal in &self.goals {
                                        ui.selectable_value(
                                            &mut task.goal_id,
                                            Some(goal.id),
                                            &goal.title,
                                        );
                                    }
                                });
                            if checked
                                || (title.changed() && !task.title.trim().is_empty())
                                || previous_goal != task.goal_id
                            {
                                edit = Some(task.clone());
                            }
                            if ui
                                .add_enabled(row > 0, egui::Button::new("↑"))
                                .on_hover_text("Move up")
                                .clicked()
                            {
                                reorder = Some((index, visible[row - 1]));
                            }
                            if ui
                                .add_enabled(row + 1 < visible.len(), egui::Button::new("↓"))
                                .on_hover_text("Move down")
                                .clicked()
                            {
                                reorder = Some((index, visible[row + 1]));
                            }
                            if ui.button(move_label).on_hover_text(move_hint).clicked() {
                                transfer = Some(task.id);
                            }
                            if ui.button("×").on_hover_text("Delete task").clicked() {
                                delete = Some(task.id);
                            }
                        });
                    });
                }
            });
        if let Some(task) = edit {
            let result = self.store.save_task(&task);
            if self.record(result).is_none() {
                return;
            }
        }
        if let Some((first, second)) = reorder {
            let result = self
                .store
                .swap_tasks(self.tasks[first].id, self.tasks[second].id);
            if self.record(result).is_some() {
                self.tasks.swap(first, second);
            }
        }
        if let Some(id) = delete {
            let result = self.store.delete_task(id);
            if self.record(result).is_some() {
                self.refresh_tasks();
            }
        }

        if let Some(id) = transfer {
            let result = self.store.set_task_deferred(id, !deferred);
            if self.record(result).is_some() {
                self.refresh_tasks();
            }
        }
    }

    fn goals_tab(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Long-term goals").strong().size(17.0));
        ui.horizontal(|ui| {
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.draft_goal)
                    .id_salt("draft_goal")
                    .desired_width((ui.available_width() - 63.0).max(60.0))
                    .hint_text("Add a goal"),
            );
            if std::mem::take(&mut self.focus_new) {
                field.request_focus();
                self.inserting = true;
            }
            let enter = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            let ready = !self.draft_goal.trim().is_empty();
            if (ui.add_enabled(ready, egui::Button::new("Add")).clicked() || enter) && ready {
                let result = self.store.add_goal(&self.draft_goal);
                if self.record(result).is_some() {
                    self.draft_goal.clear();
                    self.refresh_goals();
                }
                field.request_focus();
                self.inserting = true;
            }
        });

        let mut changes = Vec::new();
        let mut delete = None;
        egui::ScrollArea::vertical()
            .id_salt("goals")
            .show(ui, |ui| {
                if self.goals.is_empty() {
                    ui.weak("No goals yet.");
                }
                for goal in &mut self.goals {
                    ui.push_id(goal.id, |ui| {
                        egui::Frame::new()
                            .fill(ui.visuals().faint_bg_color)
                            .corner_radius(6)
                            .inner_margin(10)
                            .show(ui, |ui| {
                                let mut changed = false;
                                ui.horizontal(|ui| {
                                    changed |= ui
                                        .add(
                                            egui::TextEdit::singleline(&mut goal.title)
                                                .hint_text("Goal title")
                                                .desired_width(
                                                    (ui.available_width() - 114.0).max(60.0),
                                                ),
                                        )
                                        .changed();
                                    if self.delete_goal == Some(goal.id) {
                                        if ui.button("Delete").clicked() {
                                            delete = Some(goal.id);
                                        }
                                        if ui.button("Cancel").clicked() {
                                            self.delete_goal = None;
                                        }
                                    } else if ui.button("×").on_hover_text("Delete goal").clicked()
                                    {
                                        self.delete_goal = Some(goal.id);
                                    }
                                });
                                ui.horizontal(|ui| {
                                    changed |= ui
                                        .add(
                                            egui::TextEdit::singleline(&mut goal.category)
                                                .hint_text("Category")
                                                .desired_width(115.0),
                                        )
                                        .changed();
                                    changed |= ui
                                        .add(
                                            egui::TextEdit::singleline(&mut goal.deadline)
                                                .hint_text("YYYY-MM-DD")
                                                .desired_width(106.0),
                                        )
                                        .on_hover_text("Optional deadline")
                                        .changed();
                                    if !valid_deadline(&goal.deadline) {
                                        ui.colored_label(
                                            ui.visuals().error_fg_color,
                                            "Enter a valid date",
                                        );
                                    }
                                });
                                if changed {
                                    changes.push(goal.clone());
                                }
                            });
                    });
                }
            });
        for goal in changes {
            let result = self.store.save_goal(&goal);
            self.record(result);
        }
        if let Some(id) = delete {
            let result = self.store.delete_goal(id);
            if self.record(result).is_some() {
                self.delete_goal = None;
                self.goals.retain(|goal| goal.id != id);
                self.refresh_tasks();
            }
        }
    }
}

impl eframe::App for Planner {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        let focused_editor = Self::focused_editor(ctx);
        let was_inserting = self.inserting;
        let popup_open = egui::Popup::is_any_open(ctx);
        input.events.retain_mut(|event| match event {
            egui::Event::Text(_)
            | egui::Event::Paste(_)
            | egui::Event::Cut
            | egui::Event::Ime(_) => was_inserting && self.inserting,
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                repeat,
                ..
            } => {
                if self.inserting {
                    if *key == Key::Escape && *modifiers == Modifiers::NONE {
                        self.inserting = false;
                        return false;
                    }
                    return true;
                }
                if *key == Key::Escape && (*repeat || was_inserting) {
                    return false;
                }
                if *modifiers == Modifiers::NONE {
                    match *key {
                        Key::J | Key::K => {
                            let backwards = *key == Key::K;
                            *key = Key::Tab;
                            modifiers.shift = backwards;
                            return true;
                        }
                        Key::H | Key::L if !popup_open => {
                            self.switch_tab(ctx, *key == Key::L);
                            return false;
                        }
                        Key::I if !*repeat && !popup_open => {
                            if Self::focused_editor(ctx) {
                                self.inserting = true;
                            } else {
                                match self.tab {
                                    Tab::Tasks | Tab::Goals => self.focus_new = true,
                                    Tab::Notes => self.reveal_note = true,
                                    Tab::Later => {}
                                }
                            }
                            return false;
                        }
                        Key::Enter if focused_editor => {
                            self.inserting = true;
                            return false;
                        }
                        _ => {}
                    }
                }
                !(focused_editor && matches!(*key, Key::Backspace | Key::Delete | Key::Enter))
            }
            _ => true,
        });
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "macos")]
        {
            crate::macos::after_first_update();
            if crate::macos::visible() {
                self.poll(ctx);
            }
        }
        #[cfg(not(target_os = "macos"))]
        self.poll(ctx);
        self.shortcuts(ctx);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(16),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Planner").size(23.0).strong());
                    ui.separator();
                    ui.selectable_value(&mut self.tab, Tab::Tasks, "Tasks")
                        .on_hover_text("Switch tabs · Ctrl+Tab");
                    ui.selectable_value(&mut self.tab, Tab::Goals, "Goals")
                        .on_hover_text("Switch tabs · Ctrl+Tab");
                    ui.selectable_value(&mut self.tab, Tab::Later, "Later")
                        .on_hover_text("Switch tabs · Ctrl+Tab");
                    ui.selectable_value(&mut self.tab, Tab::Notes, "Notes")
                        .on_hover_text("Switch tabs · Ctrl+Tab");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        #[cfg(target_os = "macos")]
                        if ui.button("×").on_hover_text("Dismiss · Esc").clicked() {
                            crate::macos::dismiss();
                        }
                        if self.tab != Tab::Later {
                            ui.weak("Ctrl+N  Add");
                        }
                        ui.weak(if self.inserting { "INSERT" } else { "NORMAL" })
                            .on_hover_text("h/l tabs · j/k controls · i edit · Esc normal");
                    });
                });
                ui.separator();
                if let Some(error) = &self.error {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        format!("Could not save or load: {error}"),
                    );
                }
                match self.tab {
                    Tab::Tasks => self.tasks_tab(ui),
                    Tab::Goals => self.goals_tab(ui),
                    Tab::Later => self.checklist(ui, true),
                    Tab::Notes => self.notes_tab(ui),
                }
            });
        if Self::focused_editor(ctx) {
            self.inserting |= ctx.input(|input| input.pointer.any_pressed());
        } else {
            self.inserting = false;
        }
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        Color32::to_normalized_gamma_f32(visuals.panel_fill)
    }
}
