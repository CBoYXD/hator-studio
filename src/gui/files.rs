use super::*;
use crate::portable;
use rfd::FileDialog;

fn dialog(title: &str) -> FileDialog {
    FileDialog::new()
        .set_title(title)
        .add_filter("JSON", &["json"])
}

fn destination(title: &str, filename: &str) -> Option<std::path::PathBuf> {
    let mut path = dialog(title).set_file_name(filename).save_file()?;
    if path.extension().is_none() {
        path.set_extension("json");
    }
    Some(path)
}

impl HatorStudio {
    pub(super) fn install_draft(&mut self, profile: Profile, name: &str) {
        self.shortcut.clear();
        if let Binding::Shortcut(keys) = &profile.buttons[self.button] {
            self.shortcut = keys.clone();
        }
        self.draft = Some(profile);
        self.message(format!("Loaded “{name}”"));
    }

    pub(super) fn load_draft(&mut self, draft: &mut Profile, name: &str, profile: Profile) {
        let Some(baseline) = &self.baseline else {
            return;
        };
        match portable::adapt(profile, &baseline.profile) {
            Ok(next) if next == *draft => self.message("This profile is already loaded"),
            Ok(next) if baseline.profile != *draft => {
                self.dialog = Some(Confirm::Load(name.into(), Box::new(next)));
            }
            Ok(next) => {
                *draft = next;
                self.select_button(draft, self.button);
                self.message(format!("Loaded “{name}”"));
            }
            Err(e) => self.problem(format!("{e:#}")),
        }
    }

    pub(super) fn profile_files(&mut self, ui: &mut Ui, draft: &mut Profile) {
        if btn(ui, "Export JSON", false)
            && let Some(path) = destination("Export profile to a new file", "profile.json")
        {
            match portable::validate(draft).and_then(|_| storage::export(&path, draft)) {
                Ok(()) => self.message("Exported profile"),
                Err(e) => self.problem(format!("{e:#}")),
            }
        }
        if btn(ui, "Import JSON", false)
            && let Some(path) = dialog("Open a Hator Studio profile").pick_file()
        {
            match portable::profile(&path) {
                Ok(profile) => {
                    let name = path
                        .file_stem()
                        .and_then(std::ffi::OsStr::to_str)
                        .unwrap_or("Profile");
                    self.load_draft(draft, name, profile);
                }
                Err(e) => self.problem(format!("{e:#}")),
            }
        }
    }

    pub(super) fn macro_files(&mut self, ui: &mut Ui) {
        if self.record {
            return;
        }
        ui.add_enabled_ui(self.macro_draft.validate().is_ok(), |ui| {
            if btn(ui, "Export", false)
                && let Some(path) = destination("Export macro to a new file", "macro.json")
            {
                match storage::export(&path, &self.macro_draft) {
                    Ok(()) => self.message("Exported macro"),
                    Err(e) => self.problem(format!("{e:#}")),
                }
            }
        });
        if btn(ui, "Import", false)
            && let Some(path) = dialog("Open a Hator Studio macro").pick_file()
        {
            match portable::sequence(&path) {
                Ok(seq) => {
                    self.macro_draft = seq;
                    self.message("Imported macro. Assign it to a button to use it.")
                }
                Err(e) => self.problem(format!("{e:#}")),
            }
        }
    }

    pub(super) fn review(&mut self, ctx: &Context) {
        let (Some(snapshot), Some(draft)) = (&self.baseline, &self.draft) else {
            return;
        };
        let changes = portable::differences(&snapshot.profile, draft);
        let mut done = false;
        let modal = Modal::new(Id::new("review"))
            .frame(
                Frame::popup(&ctx.style())
                    .inner_margin(18)
                    .corner_radius(15),
            )
            .show(ctx, |ui| {
                ui.set_width(605.);
                heading(ui, "Review changes");
                ui.add_space(5.);
                ui.columns(3, |cols| {
                    hint(&mut cols[0], "Setting");
                    hint(
                        &mut cols[1],
                        if self.demo.is_some() {
                            "Sample profile"
                        } else {
                            "On mouse"
                        },
                    );
                    hint(&mut cols[2], "Current draft");
                });
                ui.separator();
                ScrollArea::vertical()
                    .max_height(ctx.screen_rect().height() * 0.55)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for change in changes {
                            ui.columns(3, |cols| {
                                cols[0].label(RichText::new(change.label).font(bold(13.)));
                                cols[1].add(
                                    Label::new(RichText::new(change.before).color(DIM)).wrap(),
                                );
                                cols[2].add(
                                    Label::new(RichText::new(change.after).color(ACCENT)).wrap(),
                                );
                            });
                            ui.separator();
                        }
                    });
                if let Err(e) = draft.changes(&snapshot.profile) {
                    ui.colored_label(ERR, format!("{e:#}"));
                }
                ui.horizontal(|ui| {
                    hint(ui, "Close this view to keep editing or apply.");
                    right(ui, |ui| done = btn(ui, "Done", true));
                });
            });
        if done || modal.should_close() {
            self.reviewing = false;
        }
    }
}
