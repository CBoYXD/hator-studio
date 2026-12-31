mod art;
mod demo;
mod files;
mod mapping;
mod panels;
mod tester;

use crate::{
    action::*,
    device::{self, Quick, Snapshot},
    profile::*,
    storage,
};
use anyhow::{Context as _, Result};
use eframe::egui::{self as eg, *};
use std::{
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

type C = Color32;
const BG: C = C::from_rgb(22, 23, 27);
const SIDE: C = C::from_rgb(29, 30, 35);
const CARD: C = C::from_rgb(34, 36, 41);
const FIELD: C = C::from_rgb(49, 52, 59);
const BORDER: C = C::from_rgb(58, 61, 68);
const TEXT: C = C::from_rgb(243, 244, 246);
const DIM: C = C::from_rgb(166, 170, 182);
const ACCENT: C = C::from_rgb(94, 228, 209);
const ACTIVE: C = C::from_rgb(34, 65, 65);
const GOOD: C = C::from_rgb(90, 221, 153);
const ERR: C = C::from_rgb(255, 135, 128);
const PAGES: [&str; 8] = [
    "Overview",
    "Sensitivity",
    "Sensor",
    "Lighting",
    "Buttons",
    "Macros",
    "Profiles",
    "Device",
];

fn bold(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("strong".into()))
}
fn font(n: f32) -> FontId {
    FontId::proportional(n)
}
fn rgb([r, g, b]: Rgb) -> C {
    C::from_rgb(r, g, b)
}
fn hint(ui: &mut Ui, label: impl Into<String>) {
    ui.label(RichText::new(label).size(13.).color(DIM));
}
fn heading(ui: &mut Ui, label: &str) {
    ui.label(RichText::new(label).font(bold(15.)).color(TEXT));
}
fn section(ui: &mut Ui, label: &str) {
    ui.add_space(if compact(ui) { 3. } else { 8. });
    heading(ui, label);
    if !compact(ui) {
        ui.add_space(2.);
    }
}
fn compact(ui: &Ui) -> bool {
    ui.ctx().screen_rect().height() < 685.
}
fn card(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0f32, BORDER))
        .corner_radius(14)
        .inner_margin(if compact(ui) { 11 } else { 16 })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            f(ui);
        });
}
fn right(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), f);
}
fn row(ui: &mut Ui, label: &str, f: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(if compact(ui) { 30. } else { 34. });
        ui.label(label);
        right(ui, f);
    });
}
fn btn(ui: &mut Ui, s: &str, highlight: bool) -> bool {
    ui.add(
        Button::new(
            RichText::new(s)
                .font(bold(13.))
                .color(if highlight { BG } else { TEXT }),
        )
        .corner_radius(8)
        .min_size(vec2(0., 31.))
        .stroke(Stroke::NONE)
        .fill(if highlight { ACCENT } else { FIELD }),
    )
    .clicked()
}
fn choice<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, n: T, s: &str) {
    if btn(ui, s, *value == n) {
        *value = n
    }
}
fn dropdown<T: PartialEq + Copy>(ui: &mut Ui, tag: &str, value: &mut T, list: &[(T, &str)]) {
    ComboBox::from_id_salt(tag)
        .width(136.)
        .selected_text(
            list.iter()
                .find(|x| x.0 == *value)
                .map_or("Choose", |x| x.1),
        )
        .show_ui(ui, |ui| {
            for &(index, text) in list {
                ui.selectable_value(value, index, text);
            }
        });
}
fn toggle(ui: &mut Ui, b: &mut bool) {
    let (r, mut response) = ui.allocate_exact_size(vec2(42., 23.), Sense::click());
    if response.clicked() {
        *b = !*b;
        response.mark_changed()
    }
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *b, ""));
    let on = ui.ctx().animate_bool(response.id, *b);
    let color = if *b {
        ACCENT
    } else {
        C::from_gray(if response.hovered() { 113 } else { 82 })
    };
    ui.painter().rect_filled(r, 13, color);
    ui.painter().circle_filled(
        pos2(r.left() + 11.5 + on * 19., r.center().y),
        8.5,
        if *b { BG } else { TEXT },
    );
    response.on_hover_cursor(CursorIcon::PointingHand);
}
fn configure(ctx: &Context) {
    ctx.set_theme(eg::ThemePreference::Dark);
    let mut fonts = FontDefinitions::default();
    #[cfg(not(windows))]
    let paths = [
        ("symbols", "/usr/share/fonts/TTF/DejaVuSans.ttf"),
        ("ui", "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf"),
    ]
    .map(|(label, path)| (label, std::path::PathBuf::from(path)));
    #[cfg(windows)]
    let folder =
        std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default()).join("Fonts");
    #[cfg(windows)]
    let paths = [
        ("symbols", folder.join("seguisym.ttf")),
        ("ui", folder.join("segoeui.ttf")),
    ];
    for (label, path) in paths {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(label.into(), FontData::from_owned(bytes).into());
            fonts
                .families
                .get_mut(&FontFamily::Proportional)
                .unwrap()
                .insert(0, label.into());
        }
    }
    let mut faces = fonts.families[&FontFamily::Proportional].clone();
    #[cfg(not(windows))]
    let strong = "/usr/share/fonts/noto/NotoSans-SemiBold.ttf";
    #[cfg(windows)]
    let strong = folder.join("seguisb.ttf");
    if let Ok(bytes) = std::fs::read(strong) {
        fonts
            .font_data
            .insert("semibold".into(), FontData::from_owned(bytes).into());
        faces.insert(0, "semibold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("strong".into()), faces);
    ctx.set_fonts(fonts);
    let mut style = Style {
        visuals: Visuals::dark(),
        ..Default::default()
    };
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = SIDE;
    style.visuals.extreme_bg_color = C::from_rgb(17, 18, 22);
    style.visuals.selection.bg_fill = C::from_rgb(35, 118, 114);
    style.visuals.selection.stroke = Stroke::new(1.5f32, ACCENT);
    style.visuals.widgets.inactive.bg_fill = FIELD;
    style.visuals.widgets.inactive.weak_bg_fill = FIELD;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0f32, ACCENT);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.5f32, TEXT);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.5f32, ACCENT);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0f32, BORDER);
    style.visuals.slider_trailing_fill = true;
    style.spacing.item_spacing = vec2(9., 8.);
    style.spacing.button_padding = vec2(12., 6.);
    style.spacing.interact_size.y = 29.;
    style.spacing.slider_width = 180.;
    style.text_styles.insert(TextStyle::Body, font(14.));
    style.text_styles.insert(TextStyle::Button, font(14.));
    ctx.set_style_of(eg::Theme::Dark, style);
}

#[derive(PartialEq, Eq, Copy, Clone)]
enum Op {
    Read,
    Watch,
    Apply,
    Recover,
}
enum Reply {
    Sync(Box<Snapshot>),
    Watch(Quick),
}
struct Task {
    kind: Op,
    rx: Receiver<Result<Reply>>,
}
enum Confirm {
    Exit,
    Replace(String),
    Load(String, Box<Profile>),
    Delete(String),
    Reload,
    Recover,
}

struct HatorStudio {
    page: usize,
    demo: Option<demo::Demo>,
    mouse: TextureHandle,
    logo: TextureHandle,
    baseline: Option<Snapshot>,
    draft: Option<Profile>,
    task: Option<Task>,
    last: Instant,
    online: bool,
    conflict: bool,
    pending: bool,
    status: String,
    error: bool,
    dialog: Option<Confirm>,
    reviewing: bool,
    tester: Option<tester::InputTest>,
    closing: bool,
    profiles: Vec<String>,
    name: String,
    button: usize,
    shortcut: Vec<String>,
    shortcut_key: String,
    macro_draft: Sequence,
    macro_key: String,
    macro_delay: u16,
    macro_slot: usize,
    record: bool,
    held: Vec<String>,
    last_event: Option<Instant>,
    panel_enabled: bool,
    panel_available: bool,
}
impl HatorStudio {
    fn new(ctx: &Context, preview: bool) -> Result<Self> {
        configure(ctx);
        let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/mouse.png"))?;
        let img =
            ColorImage::from_rgba_unmultiplied([icon.width as _, icon.height as _], &icon.rgba);
        let sampling = TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear));
        let mouse = ctx.load_texture("htm640", img, sampling);
        let logo = eframe::icon_data::from_png_bytes(include_bytes!("../assets/hator-studio.png"))?;
        let logo = ctx.load_texture(
            "hator",
            ColorImage::from_rgba_unmultiplied([logo.width as _, logo.height as _], &logo.rgba),
            sampling,
        );
        let demo = preview.then(demo::Demo::new).transpose()?;
        let profiles = if let Some(demo) = &demo {
            demo.profiles.keys().cloned().collect()
        } else {
            storage::names().unwrap_or_default()
        };
        let mut app = Self {
            demo,
            logo,
            page: 0,
            mouse,
            baseline: None,
            draft: None,
            task: None,
            last: Instant::now(),
            online: false,
            conflict: false,
            pending: !preview && device::interrupted(),
            status: "Connecting…".into(),
            error: false,
            dialog: None,
            reviewing: false,
            tester: None,
            closing: false,
            profiles,
            name: String::new(),
            button: 3,
            shortcut: vec![],
            shortcut_key: "C".into(),
            macro_draft: Sequence::new(),
            macro_key: "A".into(),
            macro_delay: 50,
            macro_slot: 3,
            record: false,
            held: vec![],
            last_event: None,
            panel_enabled: !preview && panels::panel_present(true),
            panel_available: !preview && panels::panel_present(false),
        };
        app.start(ctx, Op::Read);
        Ok(app)
    }
    fn dirty(&self) -> bool {
        matches!((&self.draft,&self.baseline),(Some(d),Some(b)) if *d!=b.profile)
    }
    fn message(&mut self, s: impl Into<String>) {
        self.error = false;
        self.status = s.into();
    }
    fn problem(&mut self, s: impl Into<String>) {
        self.error = true;
        self.status = s.into();
    }
    fn start(&mut self, ctx: &Context, kind: Op) {
        if self.task.is_some() {
            return;
        }
        if self.demo.is_some() {
            if let Err(e) = self.demo_action(kind) {
                self.problem(format!("{e:#}"));
            }
            return;
        }
        let change = if kind == Op::Apply {
            self.baseline.clone().zip(self.draft.clone())
        } else {
            None
        };
        if let Some((before, after)) = &change
            && let Err(e) = after.changes(&before.profile)
        {
            self.problem(format!("{e:#}"));
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.task = Some(Task { kind, rx });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| -> Result<Reply> {
                Ok(match kind {
                    Op::Read => Reply::Sync(Box::new(Snapshot::read()?)),
                    Op::Watch => Reply::Watch(device::quick()?),
                    Op::Recover => Reply::Sync(Box::new(device::recover()?)),
                    Op::Apply => {
                        let (snapshot, p) = change.context("No mouse connected")?;
                        Reply::Sync(Box::new(snapshot.commit(&p)?))
                    }
                })
            })();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    fn poll(&mut self, ctx: &Context) {
        if self.demo.is_some() {
            return;
        }
        if let Some(task) = self.task.take() {
            let kind = task.kind;
            let result = match task.rx.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Empty) => {
                    self.task = Some(task);
                    ctx.request_repaint_after(Duration::from_millis(100));
                    return;
                }
                Err(_) => Err(anyhow::anyhow!("Device task interrupted")),
            };
            self.last = Instant::now();
            self.pending = device::interrupted();
            match result {
                Ok(Reply::Sync(s)) => {
                    self.online = true;
                    self.conflict = false;
                    self.draft = Some(s.profile.clone());
                    self.baseline = Some(*s);
                    self.profiles = storage::names().unwrap_or_default();
                    self.message(match kind {
                        Op::Recover => "Recovered and verified",
                        Op::Apply => "Applied and verified",
                        _ => "Synced with mouse",
                    });
                }
                Ok(Reply::Watch(q)) => {
                    let dirty = self.dirty();
                    let was_offline = !self.online;
                    self.online = true;
                    if let Some(b) = &mut self.baseline {
                        let changed = b.status.product_id != q.status.product_id
                            || b.status.profile != q.status.profile
                            || b.profile.rate != q.rate
                            || b.profile.active != q.active
                            || b.profile.count != q.count
                            || b.profile.current().dpi != q.dpi;
                        if (changed || was_offline) && !dirty {
                            self.start(ctx, Op::Read)
                        } else if changed {
                            self.conflict = true;
                            self.problem(
                                "Settings changed on the mouse. Save your draft or refresh.",
                            )
                        } else {
                            b.status = q.status;
                            if was_offline {
                                self.message("Reconnected. Draft retained")
                            }
                        }
                    } else {
                        self.start(ctx, Op::Read)
                    }
                }
                Err(e) => {
                    if kind == Op::Read && self.draft.is_none() {
                        self.draft = storage::load(storage::ORIGINAL).ok();
                    }
                    if kind == Op::Apply || kind == Op::Recover {
                        self.conflict = self.pending || e.to_string().contains("changed");
                    } else if !e.to_string().contains("busy") {
                        self.online = false;
                    }
                    if kind != Op::Watch || !self.online {
                        self.problem(format!("{e:#}"));
                    }
                }
            }
        }
        let period = Duration::from_secs(if self.online { 8 } else { 3 });
        if self.last.elapsed() >= period && self.task.is_none() {
            self.start(
                ctx,
                if self.baseline.is_some() {
                    Op::Watch
                } else {
                    Op::Read
                },
            );
        }
        ctx.request_repaint_after(
            period
                .saturating_sub(self.last.elapsed())
                .max(Duration::from_millis(120)),
        );
    }
    fn refresh(&mut self, ctx: &Context) {
        if self.dirty() {
            self.dialog = Some(Confirm::Reload)
        } else {
            self.start(ctx, Op::Read)
        }
    }
    fn confirm(&mut self, ctx: &Context) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        let (title, info, verb) = match &dialog {
            Confirm::Exit => (
                "Discard changes?",
                "Unsaved edits will be lost.".into(),
                "Discard and close",
            ),
            Confirm::Reload => (
                if self.demo.is_some() {
                    "Reset demo settings?"
                } else {
                    "Reload from mouse?"
                },
                "This will replace your draft.".into(),
                "Reload",
            ),
            Confirm::Load(name, _) => (
                "Replace the current draft?",
                format!("Loading “{name}” discards pending edits. The mouse will stay unchanged."),
                "Load profile",
            ),
            Confirm::Replace(s) => (
                "Replace profile?",
                format!("Overwrite “{s}” with the current draft?"),
                "Replace",
            ),
            Confirm::Delete(s) => (
                "Delete profile?",
                format!("Remove “{s}” from this computer?"),
                "Delete",
            ),
            Confirm::Recover => (
                "Restore previous settings?",
                "Undo the interrupted write and verify the mouse.".into(),
                "Recover",
            ),
        };
        let mut accepted = false;
        let mut cancel = false;
        let modal = Modal::new(Id::new("confirm"))
            .frame(
                Frame::popup(&ctx.style())
                    .inner_margin(18)
                    .corner_radius(15),
            )
            .show(ctx, |ui| {
                ui.set_width(370.);
                heading(ui, title);
                ui.label(info);
                ui.horizontal(|ui| {
                    right(ui, |ui| {
                        accepted = btn(ui, verb, true);
                        cancel = btn(ui, "Cancel", false);
                    })
                });
            });
        if accepted {
            match dialog {
                Confirm::Exit => {
                    self.closing = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close)
                }
                Confirm::Reload => self.start(ctx, Op::Read),
                Confirm::Recover => self.start(ctx, Op::Recover),
                Confirm::Load(name, profile) => self.install_draft(*profile, &name),
                Confirm::Replace(name) => {
                    if let Some(p) = self.draft.clone() {
                        self.save(&name, &p)
                    }
                }
                Confirm::Delete(name) => match self.remove_profile(&name) {
                    Ok(()) => {
                        self.profiles.retain(|s| s != &name);
                        self.message("Profile deleted")
                    }
                    Err(e) => self.problem(e.to_string()),
                },
            }
        } else if !cancel && !modal.should_close() {
            self.dialog = Some(dialog)
        }
    }
}

impl eframe::App for HatorStudio {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.render(ctx);
    }
}

impl HatorStudio {
    fn render(&mut self, ctx: &Context) {
        self.poll(ctx);
        let busy = self.task.as_ref().is_some_and(|t| t.kind != Op::Watch);
        let writing = self
            .task
            .as_ref()
            .is_some_and(|t| matches!(t.kind, Op::Apply | Op::Recover));
        if ctx.input(|i| i.viewport().close_requested())
            && !self.closing
            && (writing || self.dirty())
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if !writing {
                self.dialog = Some(Confirm::Exit)
            }
        }
        if self.page != 5 && self.record {
            self.stop_recording()
        }
        if !self.record
            && !self.reviewing
            && self.tester.is_none()
            && self.dialog.is_none()
            && self.task.is_none()
        {
            if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::R)) {
                self.refresh(ctx)
            }
            if self.dirty()
                && self.online
                && !self.pending
                && !self.conflict
                && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S))
            {
                self.start(ctx, Op::Apply)
            }
        }
        self.sidebar(ctx);
        self.footer(ctx);
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(
                26,
                if ctx.screen_rect().height() < 685. {
                    13
                } else {
                    20
                },
            )))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(PAGES[self.page]).font(bold(25.)));
                    right(ui, |ui| {
                        let (name, tint) = if self.demo.is_some() {
                            ("Demo mode", ACCENT)
                        } else if self.online {
                            ("Connected", GOOD)
                        } else if busy {
                            ("Connecting", DIM)
                        } else {
                            ("Offline", DIM)
                        };
                        ui.label(RichText::new(name).size(13.).color(tint));
                        let (r, _) = ui.allocate_exact_size(vec2(8., 8.), Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.7, tint);
                        if self.page == 4 && btn(ui, "Test input", false) {
                            self.tester = Some(tester::InputTest::default());
                        }
                    });
                });
                ui.add_space(7.);
                ScrollArea::vertical()
                    .id_salt(("page", self.page))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if compact(ui) {
                            ui.spacing_mut().item_spacing.y = 4.;
                        }
                        if self.pending {
                            card(ui, |ui| {
                                row(ui, "Previous write interrupted", |ui| {
                                    if btn(ui, "Recover", true) {
                                        self.dialog = Some(Confirm::Recover)
                                    }
                                })
                            });
                        }
                        if let Some(mut p) = self.draft.take() {
                            ui.add_enabled_ui(
                                !busy && (self.baseline.is_some() || self.page == 7),
                                |ui| match self.page {
                                    0 => self.overview(ui, &mut p),
                                    1 => self.dpi(ui, &mut p),
                                    2 => self.sensor(ui, &mut p),
                                    3 => self.lighting(ui, &mut p),
                                    4 => self.mapping(ui, &mut p),
                                    5 => self.macros(ui, &mut p),
                                    6 => self.profiles(ui, &mut p),
                                    _ => self.details(ui, &p),
                                },
                            );
                            self.draft = Some(p);
                        } else {
                            ui.add_space(45.);
                            ui.vertical_centered(|ui| {
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(160., 245.), Sense::hover());
                                art::shell(ui, r, &self.mouse, None);
                                if busy {
                                    ui.spinner();
                                    heading(ui, "Reading mouse settings…");
                                } else {
                                    heading(ui, "Connect your Pulsar 3 Pro");
                                    hint(ui, "Plug in the 2.4 GHz receiver and move the mouse.");
                                    ui.label(RichText::new(&self.status).color(ERR).size(13.));
                                    if btn(ui, "Try again", true) {
                                        self.start(ctx, Op::Read)
                                    }
                                    if btn(ui, "Try demo", false) {
                                        match Self::new(ctx, true) {
                                            Ok(demo) => *self = demo,
                                            Err(e) => self.problem(format!("{e:#}")),
                                        }
                                    }
                                }
                            });
                        }
                        ui.add_space(1.);
                    });
            });
        if self.dialog.is_some() {
            self.reviewing = false;
            self.tester = None;
        }
        if let Some(tester) = &mut self.tester
            && !tester.show(ctx)
        {
            self.tester = None;
        }
        if self.reviewing {
            self.review(ctx);
        }
        self.confirm(ctx);
    }
}

pub fn run(preview: bool) -> Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/hator-studio.png"))?;
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon)
            // Profiles use explicit file dialogs. No window needs an OLE drop target.
            .with_drag_and_drop(false)
            .with_app_id("hator-studio")
            .with_inner_size([1060., 735.])
            .with_min_inner_size([880., 595.]),
        ..Default::default()
    };
    eframe::run_native(
        "Hator Studio",
        options,
        Box::new(move |cc| Ok(Box::new(HatorStudio::new(&cc.egui_ctx, preview)?))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(size: [f32; 2]) -> RawInput {
        RawInput {
            focused: true,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::from(size))),
            ..Default::default()
        }
    }

    #[test]
    fn render_every_page_with_no_receiver() -> Result<()> {
        let ctx = Context::default();
        ctx.set_theme(eg::ThemePreference::Light);
        let mut app = HatorStudio::new(&ctx, true)?;
        assert!(ctx.style().visuals.dark_mode);
        assert_eq!(ctx.style().visuals.override_text_color, Some(TEXT));
        assert!(app.demo.is_some());
        for size in [[880., 595.], [1060., 735.]] {
            for (page, title) in PAGES.iter().enumerate() {
                app.page = page;
                let frame = ctx.run(input(size), |ctx| app.render(ctx));
                assert!(!frame.shapes.is_empty());
                assert!(!app.dirty(), "Changed the profile rendering {}", title);
                assert!(app.task.is_none());
            }
        }
        app.draft = Some(app.read_profile("Focus")?);
        app.reviewing = true;
        assert!(app.dirty());
        let _ = ctx.run(input([880., 595.]), |ctx| app.render(ctx));
        app.start(&ctx, Op::Apply);
        assert!(app.task.is_none() && !app.dirty());
        app.start(&ctx, Op::Read);
        assert_eq!(app.draft, Some(crate::portable::sample()?));
        Ok(())
    }

    #[test]
    fn record_clipboard_shortcuts_without_recording_content() -> Result<()> {
        for (event, key) in [
            (eg::Event::Cut, "X"),
            (eg::Event::Copy, "C"),
            (eg::Event::Paste("clipboard-placeholder".into()), "V"),
        ] {
            let ctx = Context::default();
            let mut app = HatorStudio::new(&ctx, true)?;
            let mut raw = input([1060., 735.]);
            raw.events.push(event);
            app.record = true;
            let _ = ctx.run(raw, |ctx| app.record_frame(ctx));
            app.stop_recording();
            let seq = app.macro_draft;
            seq.validate()?;
            let keys = seq
                .events
                .iter()
                .map(|e| match e {
                    crate::action::Event::Key { key, down, .. } => (key.as_str(), *down),
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>();
            assert_eq!(
                keys,
                [("Ctrl", true), (key, true), (key, false), ("Ctrl", false)]
            );
            assert!(!serde_json::to_string(&seq)?.contains("clipboard-placeholder"));
        }
        Ok(())
    }
}
