use super::*;
use crate::action::Event as Step;

fn pick(ui: &mut Ui, id: &str, value: &mut String, mouse: bool) {
    ComboBox::from_id_salt(id)
        .selected_text(value.as_str())
        .width(100.)
        .height(235.)
        .show_ui(ui, |ui| {
            for key in keys(mouse) {
                ui.selectable_value(value, key.into(), key);
            }
        });
}

impl HatorStudio {
    pub(super) fn select_button(&mut self, p: &Profile, i: usize) {
        self.button = i;
        if let Binding::Shortcut(v) = &p.buttons[i] {
            self.shortcut = v.clone()
        } else {
            self.shortcut.clear()
        }
    }
    fn select_macro(&mut self, p: &Profile, i: usize) {
        self.macro_slot = i;
        if let Binding::Macro(seq) = &p.buttons[i] {
            self.macro_draft = seq.clone()
        }
    }
    pub(super) fn mapping(&mut self, ui: &mut Ui, p: &mut Profile) {
        let h = (ui.ctx().screen_rect().height() - 365.).clamp(307., 374.);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        let left = Rect::from_min_size(r.min, vec2(r.width() * 0.41, h));
        let paint = ui.painter().clone();
        paint.rect_filled(left, 13, CARD);
        paint.rect_stroke(left, 13, Stroke::new(1.0f32, BORDER), StrokeKind::Inside);
        let body = art::shell(ui, left.shrink(10.), &self.mouse, Some(p));
        let pt = |x, y| body.min + vec2(x, y) * (body.height() / 540.);
        let br = Rect::from_min_max(left.right_top() + vec2(14., 0.), r.max);
        let line = (h - 35.) / 6.;
        for (i, label) in BUTTONS.iter().enumerate() {
            let spot = match i {
                0 => pt(99., 148.),
                1 => pt(221., 148.),
                2 => pt(160., 102.),
                3 => pt(3., 296.),
                4 => pt(-3., 218.),
                _ => pt(110., 381.),
            };
            let rect = Rect::from_min_size(
                br.min + vec2(0., (line + 7.) * i as f32),
                vec2(br.width(), line),
            );
            let name = if i == 5 { "DPI · underside" } else { label };
            let item = ui
                .interact(rect, ui.id().with(("row", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let hit = ui
                .interact(
                    Rect::from_center_size(spot, vec2(33., 33.)),
                    ui.id().with(("dot", i)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(name);
            if item.clicked() || hit.clicked() {
                self.select_button(p, i)
            }
            let chosen = i == self.button;
            let bg = if chosen {
                ACTIVE
            } else if item.hovered() || hit.hovered() {
                FIELD
            } else {
                CARD
            };
            let col = if chosen { ACCENT } else { TEXT };
            paint.rect_filled(rect, 10, bg);
            paint.rect_stroke(
                rect,
                10,
                Stroke::new(
                    1.0f32,
                    if chosen {
                        ACCENT.gamma_multiply(0.65)
                    } else {
                        BORDER
                    },
                ),
                StrokeKind::Inside,
            );
            if i == 3 || i == 4 {
                paint.line_segment([spot, spot + vec2(30., 0.)], Stroke::new(1.0f32, col));
            }
            for center in [spot, rect.left_center() + vec2(24., 0.)] {
                paint.circle_filled(center, 12., if chosen { ACCENT } else { FIELD });
                paint.circle_stroke(
                    center,
                    12.,
                    Stroke::new(1.0f32, if chosen { ACCENT } else { DIM }),
                );
                paint.text(
                    center,
                    Align2::CENTER_CENTER,
                    (i + 1).to_string(),
                    bold(12.),
                    if chosen { BG } else { TEXT },
                );
            }
            paint.text(
                rect.left_center() + vec2(46., 0.),
                Align2::LEFT_CENTER,
                name,
                font(14.),
                col,
            );
            let caption = p.buttons[i].label();
            let short = if caption.chars().count() > 22 {
                format!("{}…", caption.chars().take(20).collect::<String>())
            } else {
                caption.clone()
            };
            paint
                .with_clip_rect(Rect::from_min_max(rect.min + vec2(154., 0.), rect.max))
                .text(
                    rect.right_center() - vec2(15., 0.),
                    Align2::RIGHT_CENTER,
                    short,
                    font(13.5),
                    if chosen { ACCENT } else { DIM },
                );
            item.on_hover_text(caption);
        }
        section(ui, "Assignment");
        let i = self.button;
        card(ui, |ui| {
            ui.horizontal(|ui| {
                heading(ui, BUTTONS[i]);
                let selected = p.buttons[i].label();
                ComboBox::from_id_salt("action")
                    .selected_text(if selected.chars().count() > 23 {
                        format!("{}…", selected.chars().take(22).collect::<String>())
                    } else {
                        selected
                    })
                    .width(209.)
                    .height(316.)
                    .show_ui(ui, |ui| {
                        ui.set_min_width(196.);
                        hint(ui, "Mouse");
                        for (name, _) in ACTIONS {
                            ui.selectable_value(
                                &mut p.buttons[i],
                                Binding::Action((*name).into()),
                                *name,
                            );
                        }
                        hint(ui, "Custom");
                        if ui
                            .selectable_label(
                                matches!(p.buttons[i], Binding::Shortcut(_)),
                                "Keyboard shortcut",
                            )
                            .clicked()
                        {
                            if self.shortcut.is_empty() {
                                self.shortcut = vec!["Ctrl".into(), "C".into()]
                            }
                            p.buttons[i] = Binding::Shortcut(self.shortcut.clone());
                        }
                        if ui
                            .selectable_label(
                                matches!(p.buttons[i], Binding::DpiLock(_)),
                                "Hold DPI",
                            )
                            .clicked()
                        {
                            p.buttons[i] = Binding::DpiLock(400)
                        }
                        if ui
                            .selectable_label(
                                matches!(p.buttons[i], Binding::Burst(_)),
                                "Rapid click",
                            )
                            .clicked()
                        {
                            p.buttons[i] = Binding::Burst(3)
                        }
                        if ui
                            .selectable_label(
                                matches!(p.buttons[i], Binding::Macro(_)),
                                "Edit macro…",
                            )
                            .clicked()
                        {
                            self.select_macro(p, i);
                            self.page = 5;
                        }
                        hint(ui, "Media and system");
                        for (name, _) in MEDIA {
                            ui.selectable_value(
                                &mut p.buttons[i],
                                Binding::Media((*name).into()),
                                *name,
                            );
                        }
                    });
                right(ui, |ui| {
                    if btn(ui, "Restore button", false) {
                        p.buttons[i] = default_binding(i);
                        self.shortcut.clear();
                    }
                });
            });
            match &mut p.buttons[i] {
                Binding::DpiLock(n) => row(ui, "While held", |ui| {
                    ui.add(Slider::new(n, 50..=12000).step_by(50.).suffix(" DPI"));
                }),
                Binding::Burst(n) => row(ui, "Click count", |ui| {
                    dropdown(
                        ui,
                        "burst",
                        n,
                        &[(0, "Continuous"), (1, "1"), (2, "2"), (3, "3")],
                    )
                }),
                Binding::Shortcut(list) => {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        pick(ui, "shortcut", &mut self.shortcut_key, false);
                        ui.add_enabled_ui(
                            list.len() < 5 && !list.contains(&self.shortcut_key),
                            |ui| {
                                if btn(ui, "Add key", false) {
                                    list.push(self.shortcut_key.clone())
                                }
                            },
                        );
                        if btn(ui, "Clear", false) {
                            list.clear()
                        }
                        let mut remove = None;
                        for (i, k) in list.iter().enumerate() {
                            if btn(ui, &format!("{k} ×"), true) {
                                remove = Some(i)
                            }
                        }
                        if let Some(index) = remove {
                            list.remove(index);
                        }
                    });
                    self.shortcut = list.clone();
                    hint(ui, "Add modifiers first. Click a key to remove it.");
                }
                Binding::Macro(_) if btn(ui, "Edit macro", false) => {
                    self.select_macro(p, i);
                    self.page = 5;
                }
                _ => {}
            }
        });
        if !p.buttons.contains(&default_binding(0)) {
            ui.colored_label(ERR, "Keep at least one left click assignment.");
        }
    }
    fn push_step(&mut self, key: String, down: bool) {
        let events = &mut self.macro_draft.events;
        if down {
            if self.held.contains(&key) || events.len() + self.held.len() + 2 > 70 {
                return;
            }
            self.held.push(key.clone())
        } else if let Some(i) = self.held.iter().position(|k| k == &key) {
            self.held.remove(i);
        } else {
            return;
        }
        let now = Instant::now();
        if let Some(prev) = self.last_event
            && let Some(last) = events.last_mut()
        {
            *last.delay_mut() = now.duration_since(prev).as_millis().clamp(1, 65535) as u16;
        }
        events.push(Step::Key {
            key,
            down,
            delay_ms: self.macro_delay,
        });
        self.last_event = Some(now);
    }
    pub(super) fn stop_recording(&mut self) {
        self.record = false;
        for key in self.held.clone().into_iter().rev() {
            self.push_step(key, false)
        }
        self.last_event = None;
    }
    pub(super) fn record_frame(&mut self, ctx: &Context) {
        if !ctx.input(|i| i.focused) || self.dialog.is_some() {
            self.stop_recording();
            return;
        }
        // egui-winit translates copy, cut and paste into commands. Read
        // their kind by reference and never copy the clipboard payload.
        let events = ctx.input(|input| {
            input
                .events
                .iter()
                .filter_map(|e| match e {
                    eg::Event::Copy => Some(eg::Event::Copy),
                    eg::Event::Cut => Some(eg::Event::Cut),
                    eg::Event::Paste(_) => Some(eg::Event::Paste(String::new())),
                    eg::Event::Key { repeat: false, .. } => Some(e.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        });
        for event in events {
            let chord = match event {
                eg::Event::Copy => Some("C"),
                eg::Event::Cut => Some("X"),
                eg::Event::Paste(_) => Some("V"),
                _ => None,
            };
            if let Some(key) = chord {
                let already_held = self.held.iter().any(|k| k == "Ctrl");
                let room = 70 - self.macro_draft.events.len() - self.held.len();
                if room >= if already_held { 2 } else { 4 } {
                    self.push_step("Ctrl".into(), true);
                    self.push_step(key.into(), true);
                    self.push_step(key.into(), false);
                }
                continue;
            }
            if let eg::Event::Key {
                key,
                physical_key,
                pressed,
                repeat: false,
                modifiers,
                ..
            } = event
            {
                if key == Key::Escape {
                    self.stop_recording();
                    return;
                }
                let k = physical_key.unwrap_or(key);
                let name = match k {
                    Key::ArrowLeft => "Left",
                    Key::ArrowRight => "Right",
                    Key::ArrowUp => "Up",
                    Key::ArrowDown => "Down",
                    Key::Minus => "-",
                    Key::Equals => "=",
                    Key::Comma => ",",
                    Key::Period => ".",
                    Key::Slash => "/",
                    Key::Semicolon => ";",
                    Key::Quote => "'",
                    Key::Backslash => "\\",
                    Key::OpenBracket => "[",
                    Key::CloseBracket => "]",
                    Key::Backtick => "`",
                    _ => k.name(),
                };
                if let Ok(name) = parse_key(name) {
                    for (modifier, on) in [
                        ("Ctrl", modifiers.ctrl),
                        ("Shift", modifiers.shift),
                        ("Alt", modifiers.alt),
                    ] {
                        self.push_step(modifier.into(), on);
                    }
                    self.push_step(name, pressed);
                }
            }
        }
        let mods = ctx.input(|i| i.modifiers);
        for (modifier, on) in [
            ("Alt", mods.alt),
            ("Shift", mods.shift),
            ("Ctrl", mods.ctrl),
        ] {
            if !on {
                self.push_step(modifier.into(), false);
            }
        }
        if self.macro_draft.events.len() >= 70 {
            self.stop_recording()
        }
    }
    pub(super) fn macros(&mut self, ui: &mut Ui, p: &mut Profile) {
        if self.record {
            self.record_frame(ui.ctx())
        }
        card(ui, |ui| {
            ui.add_enabled_ui(!self.record, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Button");
                    ComboBox::from_id_salt("macro-slot")
                        .width(116.)
                        .selected_text(BUTTONS[self.macro_slot])
                        .show_ui(ui, |ui| {
                            for (i, name) in BUTTONS.iter().enumerate() {
                                if ui.selectable_label(self.macro_slot == i, *name).clicked() {
                                    self.select_macro(p, i);
                                }
                            }
                        });
                    ui.add(
                        TextEdit::singleline(&mut self.macro_draft.name)
                            .desired_width((ui.available_width() - 204.).max(92.))
                            .hint_text("Macro name")
                            .char_limit(30),
                    );
                    right(ui, |ui| {
                        ui.add(
                            DragValue::new(&mut self.macro_draft.repeat)
                                .range(1..=255)
                                .speed(0.1),
                        );
                        ui.label("Repeat");
                    });
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let n = self.macro_draft.events.len();
                if self.record {
                    if btn(ui, "Stop recording", true) {
                        self.stop_recording()
                    }
                    ui.colored_label(ERR, "Recording keys here · Esc stops");
                } else {
                    ui.add_enabled_ui(n <= 68, |ui| {
                        if btn(ui, "Record keys", false) {
                            ui.memory_mut(|mem| mem.stop_text_input());
                            self.record = true;
                            self.last_event = None;
                        }
                    });
                    pick(ui, "macro-key", &mut self.macro_key, true);
                    ui.add(
                        DragValue::new(&mut self.macro_delay)
                            .range(0..=65535)
                            .suffix(" ms"),
                    );
                    ui.add_enabled_ui(n < 70, |ui| {
                        if btn(ui, "Down", false) {
                            self.macro_draft.events.push(Step::Key {
                                key: self.macro_key.clone(),
                                down: true,
                                delay_ms: self.macro_delay,
                            });
                        }
                        if btn(ui, "Up", false) {
                            self.macro_draft.events.push(Step::Key {
                                key: self.macro_key.clone(),
                                down: false,
                                delay_ms: self.macro_delay,
                            });
                        }
                        if btn(ui, "Move", false) {
                            self.macro_draft.events.push(Step::Move {
                                dx: 10,
                                dy: 0,
                                delay_ms: self.macro_delay,
                            });
                        }
                        if n <= 68 && btn(ui, "Tap", false) {
                            self.macro_draft.tap(&self.macro_key, self.macro_delay);
                        }
                    });
                }
            });
        });
        ui.horizontal(|ui| {
            heading(ui, "Sequence");
            hint(
                ui,
                format!(
                    "{} / 70 events   ·   {} ms total",
                    self.macro_draft.events.len(),
                    self.macro_draft.duration_ms()
                ),
            );
            right(ui, |ui| {
                self.macro_files(ui);
                if !self.record && btn(ui, "Clear", false) {
                    self.macro_draft.events.clear();
                }
            });
        });
        card(ui, |ui| {
            let h = (ui.ctx().screen_rect().height() - 463.).clamp(155., 395.);
            if self.macro_draft.events.is_empty() {
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), h),
                    Layout::centered_and_justified(Direction::TopDown),
                    |ui| {
                        hint(ui, "Choose a key and click Tap, or start recording.");
                    },
                );
            } else {
                ui.add_enabled_ui(!self.record, |ui| {
                    ScrollArea::vertical()
                        .id_salt("events")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            let mut remove = None;
                            let mut swap = None;
                            let len = self.macro_draft.events.len();
                            for (i, e) in self.macro_draft.events.iter_mut().enumerate() {
                                ui.push_id(i, |ui| {
                                    ui.horizontal(|ui| {
                                        hint(ui, format!("{:02}", i + 1));
                                        match e {
                                            Step::Key { key, down, .. } => {
                                                pick(ui, "event", key, true);
                                                if btn(
                                                    ui,
                                                    if *down { "Press" } else { "Release" },
                                                    false,
                                                ) {
                                                    *down = !*down;
                                                }
                                            }
                                            Step::Move { dx, dy, .. } => {
                                                ui.label("Move");
                                                ui.add(DragValue::new(dx).prefix("X "));
                                                ui.add(DragValue::new(dy).prefix("Y "));
                                            }
                                        }
                                        ui.add(
                                            DragValue::new(e.delay_mut())
                                                .range(0..=65535)
                                                .suffix(" ms"),
                                        );
                                        right(ui, |ui| {
                                            if btn(ui, "Remove", false) {
                                                remove = Some(i)
                                            }
                                            if i + 1 < len && btn(ui, "↓", false) {
                                                swap = Some((i, i + 1))
                                            }
                                            if i > 0 && btn(ui, "↑", false) {
                                                swap = Some((i, i - 1))
                                            }
                                        });
                                    })
                                });
                            }
                            if let Some(i) = remove {
                                self.macro_draft.events.remove(i);
                            }
                            if let Some((a, b)) = swap {
                                self.macro_draft.events.swap(a, b);
                            }
                        });
                });
            }
        });
        let valid = self.macro_draft.validate();
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!self.record && valid.is_ok(), |ui| {
                if btn(ui, "Assign to button", true) {
                    p.buttons[self.macro_slot] = Binding::Macro(self.macro_draft.clone());
                    self.select_button(p, self.macro_slot);
                    self.page = 4;
                }
            });
            if let Err(e) = valid {
                hint(ui, e.to_string())
            } else {
                hint(ui, "Review the assignment in Buttons before applying.")
            }
        });
        hint(
            ui,
            "Each delay follows the event. Recording stops when the window loses focus.",
        );
    }
}
