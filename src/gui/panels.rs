use super::*;
use std::process::Command;
const EXT: &str = "hator-studio@cboyxd.github.io";
pub(super) fn panel_present(only_enabled: bool) -> bool {
    cfg!(target_os = "linux")
        && std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .contains("GNOME")
        && Command::new("gnome-extensions")
            .arg("list")
            .args(only_enabled.then_some("--enabled"))
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).lines().any(|s| s == EXT))
}
fn panel_switch(enabled: bool) -> Result<()> {
    let o = Command::new("gnome-extensions")
        .args([if enabled { "enable" } else { "disable" }, EXT])
        .output()?;
    anyhow::ensure!(
        o.status.success() && panel_present(true) == enabled,
        "GNOME needs a new sign-in to discover the extension"
    );
    Ok(())
}
fn tile(ui: &mut Ui, area: Rect, title: &str, value: &str, unit: &str, tag: &str) -> bool {
    let resp = ui
        .interact(area, ui.id().with(title), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(area, 12, if resp.hovered() { FIELD } else { CARD });
    p.rect_stroke(
        area,
        12,
        Stroke::new(1.0f32, if resp.hovered() { ACCENT } else { BORDER }),
        StrokeKind::Inside,
    );
    let start = area.min + vec2(18., 15.);
    p.text(start, Align2::LEFT_TOP, title, font(13.5), DIM);
    let center = area.left_center() + vec2(17., 0.);
    let number = p.text(center, Align2::LEFT_CENTER, value, bold(28.), TEXT);
    p.text(
        number.right_center() + vec2(7., 3.),
        Align2::LEFT_CENTER,
        unit,
        font(14.),
        DIM,
    );
    p.text(
        area.left_bottom() + vec2(18., -16.),
        Align2::LEFT_BOTTOM,
        tag,
        font(12.5),
        DIM,
    );
    let tip = area.right_top() + vec2(-19., 23.);
    p.add(Shape::line(
        vec![
            tip + vec2(-2., -4.),
            tip + vec2(2., 0.),
            tip + vec2(-2., 4.),
        ],
        Stroke::new(1.5f32, DIM),
    ));
    resp.clicked()
}
fn option(ui: &mut Ui, label: &str, info: &str, b: &mut bool) {
    if compact(ui) && ui.ctx().screen_rect().height() < 645. {
        ui.horizontal(|ui| {
            ui.set_min_height(25.);
            ui.label(label).on_hover_text(info);
            right(ui, |ui| toggle(ui, b));
        });
        return;
    }
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = if compact(ui) { 1. } else { 3. };
            ui.label(label);
            hint(ui, info);
        });
        right(ui, |ui| toggle(ui, b));
    });
}
fn brightness(ui: &mut Ui, label: &str, n: &mut u8, max: u8) {
    row(ui, label, |ui| {
        ui.label(format!("{:>3}%", (*n as u16 + 1) * 100 / (max as u16 + 1)));
        ui.add(Slider::new(n, 0..=max).show_value(false));
    });
}

impl HatorStudio {
    pub(super) fn overview(&mut self, ui: &mut Ui, p: &mut Profile) {
        let height = if compact(ui) {
            (ui.ctx().screen_rect().height() - 353.).clamp(231., 310.)
        } else {
            (ui.ctx().screen_rect().height() - 402.).clamp(279., 365.)
        };
        let (full, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let left = Rect::from_min_size(full.min, vec2((full.width() * 0.44).min(383.), height));
        let scene = ui.painter_at(left);
        scene.rect_filled(left, 14, CARD);
        scene.rect_stroke(left, 14, Stroke::new(1.0f32, BORDER), StrokeKind::Inside);
        for i in 0..4 {
            scene.circle_stroke(
                left.center(),
                left.width() * (0.21 + 0.085 * i as f32),
                Stroke::new(1.0f32, C::from_white_alpha(6)),
            );
        }
        for i in -9i32..=9 {
            for j in -9i32..=9 {
                let q = left.center() + vec2(i as f32, j as f32) * 19.;
                if left.shrink(12.).contains(q) {
                    scene.circle_filled(q, 1., C::from_white_alpha(10));
                }
            }
        }
        let mouse = art::shell(ui, left.shrink(8.), &self.mouse, Some(p));
        if ui
            .interact(mouse, ui.id().with("buttons"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Configure buttons")
            .clicked()
        {
            self.page = 4
        }
        let start = left.right_top() + vec2(14., 0.);
        let top = Rect::from_min_max(start, full.right_center() + vec2(0., -7.));
        let paint = ui.painter();
        paint.rect_filled(top, 13, CARD);
        paint.rect_stroke(top, 13, Stroke::new(1.0f32, BORDER), StrokeKind::Inside);
        paint.text(
            top.min + vec2(18., 15.),
            Align2::LEFT_TOP,
            "Battery",
            font(13.5),
            DIM,
        );
        if let Some(b) = &self.baseline
            && self.online
        {
            let s = &b.status;
            let v = s.battery;
            let meter = Rect::from_center_size(top.right_center() + vec2(-60., 0.), vec2(75., 38.));
            art::battery(paint, meter, v);
            paint.text(
                top.left_center() + vec2(16., 0.),
                Align2::LEFT_CENTER,
                format!("{v}%"),
                bold(32.),
                TEXT,
            );
            let line = if s.charging {
                "Charging".to_string()
            } else {
                format!("{}  ·  {:.2} V", s.connection, s.millivolts as f32 / 1000.)
            };
            paint.text(
                top.left_bottom() + vec2(18., -15.),
                Align2::LEFT_BOTTOM,
                line,
                font(13.),
                DIM,
            );
        } else {
            paint.text(
                top.left_center() + vec2(18., 0.),
                Align2::LEFT_CENTER,
                "Offline",
                bold(23.),
                DIM,
            );
            paint.text(
                top.left_bottom() + vec2(18., -15.),
                Align2::LEFT_BOTTOM,
                "Move the mouse to wake it",
                font(13.),
                DIM,
            );
        }
        let lower = Rect::from_min_max(top.left_bottom() + vec2(0., 14.), full.max);
        let first = Rect::from_min_max(lower.min, lower.center_bottom() - vec2(6., 0.));
        let second = Rect::from_min_max(lower.center_top() + vec2(6., 0.), lower.max);
        if tile(
            ui,
            first,
            "Sensitivity",
            &p.current().dpi.to_string(),
            "DPI",
            &format!("Stage {} of {}", p.active, p.count),
        ) {
            self.page = 1
        }
        if tile(
            ui,
            second,
            "Polling rate",
            &p.rate.to_string(),
            "Hz",
            &format!("{} ms interval", 1000 / p.rate),
        ) {
            self.page = 2
        }
        section(ui, "Power");
        card(ui, |ui| {
            row(ui, "Sleep after inactivity", |ui| {
                dropdown(ui, "sleep", &mut p.sleep, &SLEEP)
            });
            ui.separator();
            option(
                ui,
                "Turn off tail light while moving",
                "Keep the DPI indicator visible.",
                &mut p.motion_dark,
            );
            if let Some(on) = &mut p.boost {
                ui.separator();
                option(
                    ui,
                    "Wireless boost",
                    "Extend wireless range at the cost of battery life.",
                    on,
                );
            }
        });
    }

    pub(super) fn dpi(&mut self, ui: &mut Ui, p: &mut Profile) {
        card(ui, |ui| {
            row(ui, "Enabled stages", |ui| {
                ui.label(format!("of {}", p.stages.len()));
                ui.add(
                    DragValue::new(&mut p.count)
                        .range(1..=p.stages.len())
                        .speed(0.1),
                );
                p.active = p.active.min(p.count);
            });
        });
        section(ui, "DPI stages");
        card(ui, |ui| {
            for i in 0..p.count as usize {
                ui.push_id(i, |ui| {
                    if i > 0 {
                        ui.separator();
                    }
                    let s = &mut p.stages[i];
                    let selected = p.active == i as u8 + 1;
                    ui.horizontal(|ui| {
                        ui.set_min_height(if compact(ui) { 31. } else { 40. });
                        if ui.radio(selected, format!("Stage {}", i + 1)).clicked() {
                            p.active = i as u8 + 1;
                        }
                        ui.add_space(8.);
                        ui.color_edit_button_srgb(&mut s.color);
                        ui.add_space(4.);
                        ui.spacing_mut().slider_width = (ui.available_width() - 152.).max(120.);
                        let mut value = s.dpi;
                        if ui
                            .add(
                                Slider::new(&mut value, 50..=12000)
                                    .show_value(false)
                                    .logarithmic(true),
                            )
                            .changed()
                        {
                            s.dpi = nearest(value)
                        }
                        right(ui, |ui| {
                            ui.label("DPI");
                            let mut n = s.dpi;
                            if ui
                                .add_sized(
                                    [72., 30.],
                                    DragValue::new(&mut n).speed(50.).range(50..=12000),
                                )
                                .changed()
                            {
                                s.dpi = nearest(n);
                            }
                        });
                    });
                });
            }
        });
        if !compact(ui) {
            hint(
                ui,
                "Select a stage to make it active. Click a color to change the wheel indicator.",
            );
        }
        hint(
            ui,
            "Drag a value or click to type. Steps are 50 DPI up to 10,000 and 100 DPI above it.",
        );
    }
    pub(super) fn sensor(&mut self, ui: &mut Ui, p: &mut Profile) {
        card(ui, |ui| {
            row(ui, "Polling rate", |ui| {
                for hz in RATES.into_iter().rev() {
                    choice(ui, &mut p.rate, hz, &format!("{hz} Hz"))
                }
            });
            ui.separator();
            row(ui, "Click debounce", |ui| {
                ui.label(format!("{} ms", p.debounce_ms));
                ui.add(Slider::new(&mut p.debounce_ms, 0..=20).show_value(false));
            });
            ui.separator();
            row(ui, "Lift-off distance", |ui| {
                choice(ui, &mut p.lod, 2, "2 mm");
                choice(ui, &mut p.lod, 1, "1 mm");
                if p.model == 4 {
                    choice(ui, &mut p.lod, 3, "0.7 mm")
                }
            });
        });
        section(ui, "Tracking");
        card(ui, |ui| {
            option(
                ui,
                "Motion Sync",
                "Align motion samples with USB reports.",
                &mut p.motion_sync,
            );
            ui.separator();
            option(
                ui,
                "Angle snapping",
                "Straighten small deviations in horizontal or vertical movement.",
                &mut p.angle_snap,
            );
            ui.separator();
            option(
                ui,
                "Ripple control",
                "Smooth fine sensor jitter at high DPI.",
                &mut p.ripple,
            );
        });
        section(ui, "Performance");
        card(ui, |ui| {
            if p.boost.is_some() {
                row(ui, "Sensor mode", |ui| {
                    choice(ui, &mut p.sensor_hp, true, "High performance");
                    choice(ui, &mut p.sensor_hp, false, "Low power");
                });
                ui.separator();
            }
            row(ui, "Peak performance", |ui| {
                toggle(ui, &mut p.peak_on);
                ui.add_enabled_ui(p.peak_on, |ui| {
                    dropdown(ui, "peak", &mut p.peak_time, &PEAK)
                });
            });
        });
    }

    pub(super) fn lighting(&mut self, ui: &mut Ui, p: &mut Profile) {
        ui.horizontal_top(|ui| {
            let w = ui.available_width();
            let preview = (w * 0.34).clamp(177., 300.);
            ui.allocate_ui_with_layout(
                vec2(preview, if compact(ui) { 390. } else { 460. }),
                Layout::top_down(Align::Center),
                |ui| {
                    card(ui, |ui| {
                        let (r, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), if compact(ui) { 325. } else { 375. }),
                            Sense::hover(),
                        );
                        art::shell(ui, r, &self.mouse, Some(p));
                        ui.vertical_centered(|ui| hint(ui, "Lighting preview"));
                    });
                },
            );
            ui.add_space(6.);
            ui.vertical(|ui| {
                ui.set_width(w - preview - 25.);
                ui.spacing_mut().slider_width = (ui.available_width() - 221.).clamp(105., 232.);
                heading(ui, "Tail light");
                card(ui, |ui| {
                    let mut mode = if p.light_on { p.light_mode } else { 0 };
                    row(ui, "Effect", |ui| {
                        dropdown(
                            ui,
                            "tail",
                            &mut mode,
                            &[
                                (0, "Off"),
                                (1, "Rainbow wave"),
                                (2, "Breathing"),
                                (3, "Static"),
                                (4, "Spectrum"),
                                (5, "Color flares"),
                            ],
                        )
                    });
                    p.light_on = mode != 0;
                    if p.light_on {
                        p.light_mode = mode
                    }
                    if matches!(mode, 2 | 3) {
                        row(ui, "Color", |ui| {
                            ui.color_edit_button_srgb(&mut p.light_color);
                        });
                    }
                    ui.add_enabled_ui(p.light_on, |ui| {
                        brightness(ui, "Brightness", &mut p.light_brightness, 9);
                        if mode != 3 {
                            row(ui, "Speed", |ui| {
                                ui.add(Slider::new(&mut p.light_speed, 0..=9));
                            });
                        }
                        row(ui, "Off during movement", |ui| {
                            toggle(ui, &mut p.motion_dark)
                        });
                    });
                });
                section(ui, "DPI indicator");
                card(ui, |ui| {
                    let mut mode = if p.wheel_on { p.wheel_mode } else { 0 };
                    row(ui, "Effect", |ui| {
                        dropdown(
                            ui,
                            "wheel",
                            &mut mode,
                            &[(0, "Off"), (1, "Static"), (2, "Breathing")],
                        )
                    });
                    p.wheel_on = mode != 0;
                    if p.wheel_on {
                        p.wheel_mode = mode;
                    }
                    ui.add_enabled_ui(p.wheel_on, |ui| {
                        row(ui, "Stage color", |ui| {
                            ui.color_edit_button_srgb(&mut p.stages[p.active as usize - 1].color);
                            hint(ui, format!("{} DPI", p.current().dpi));
                        });
                        let mut index = BRIGHTNESS
                            .iter()
                            .position(|b| *b == p.wheel_brightness)
                            .unwrap_or(4) as u8;
                        brightness(ui, "Brightness", &mut index, 9);
                        p.wheel_brightness = BRIGHTNESS[index as usize];
                        if mode == 2 {
                            row(ui, "Speed", |ui| {
                                ui.add(Slider::new(
                                    &mut p.wheel_speed,
                                    0..=if p.model == 4 { 4 } else { 9 },
                                ));
                            });
                        }
                    });
                });
            });
        });
    }

    pub(super) fn save(&mut self, name: &str, p: &Profile) {
        match self.store_profile(name, p) {
            Ok(()) => {
                self.message(format!("Saved “{name}”"));
                self.name.clear()
            }
            Err(e) => self.problem(format!("{e:#}")),
        }
    }

    pub(super) fn profiles(&mut self, ui: &mut Ui, p: &mut Profile) {
        ui.horizontal(|ui| {
            heading(ui, "Current setup");
            right(ui, |ui| self.profile_files(ui, p));
        });
        card(ui, |ui| {
            ui.horizontal(|ui| {
                let entry = ui.add_sized(
                    [ui.available_width() - 129., 32.],
                    TextEdit::singleline(&mut self.name)
                        .hint_text("Profile name")
                        .char_limit(55),
                );
                let submit = entry.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if btn(ui, "Save profile", true) || submit {
                    let name = self.name.trim().to_string();
                    if let Err(e) = storage::user_name(&name) {
                        self.problem(e.to_string());
                    } else if self.profiles.contains(&name) {
                        self.dialog = Some(Confirm::Replace(name))
                    } else {
                        self.save(&name, p)
                    }
                }
            });
        });
        hint(
            ui,
            if self.demo.is_some() {
                "Demo profiles are temporary. Export a file to keep a copy."
            } else {
                "Profiles live on this computer. Load a profile to review it before applying."
            },
        );
        section(ui, "Saved profiles");
        for name in self.profiles.clone() {
            ui.push_id(&name, |ui| {
                card(ui, |ui| {
                    let profile = self.read_profile(&name);
                    let system = matches!(name.as_str(), storage::ORIGINAL | storage::PREVIOUS);
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width() - 192., 46.),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.spacing_mut().item_spacing.y = 3.;
                                ui.add(Label::new(RichText::new(&name).font(bold(14.))).truncate());
                                match &profile {
                                    Ok(x) => {
                                        let prefix = match name.as_str() {
                                            storage::ORIGINAL => "First read   ·   ",
                                            storage::PREVIOUS => "Before last write   ·   ",
                                            _ => "",
                                        };
                                        hint(
                                            ui,
                                            format!(
                                                "{prefix}{} DPI   ·   {} Hz   ·   {} stages",
                                                x.current().dpi,
                                                x.rate,
                                                x.count
                                            ),
                                        );
                                    }
                                    Err(e) => hint(ui, e.to_string()),
                                }
                            },
                        );
                        right(ui, |ui| {
                            if let Ok(x) = profile
                                && btn(ui, "Load", false)
                            {
                                self.load_draft(p, &name, x);
                            }
                            if !system && btn(ui, "Delete", false) {
                                self.dialog = Some(Confirm::Delete(name.clone()));
                            }
                        });
                    });
                })
            });
        }
    }

    pub(super) fn details(&mut self, ui: &mut Ui, p: &Profile) {
        card(ui, |ui| {
            let status = self.baseline.as_ref().map(|s| &s.status);
            let info = [
                ("Model", "HATOR Pulsar 3 Pro Wireless · HTM640"),
                ("Sensor", "PixArt PAW3950"),
                (
                    "Connection",
                    status.map_or("Offline", |s| s.connection.as_str()),
                ),
                ("USB ID", status.map_or("—", |s| &s.product_id)),
                ("HID interface", status.map_or("—", |s| &s.path)),
                ("Firmware", status.map_or("—", |s| &s.firmware)),
                ("Hator Studio", env!("CARGO_PKG_VERSION")),
            ];
            for (k, v) in info {
                row(ui, k, |ui| hint(ui, v))
            }
        });
        hint(
            ui,
            "Independent community software. No affiliation with or endorsement by HATOR.",
        );
        if self.demo.is_some() {
            hint(
                ui,
                "Sample values only. Restart Hator Studio without demo mode to connect a mouse.",
            );
            return;
        }
        section(ui, "Desktop");
        card(ui, |ui| {
            if cfg!(target_os = "linux")
                && std::env::var("XDG_CURRENT_DESKTOP")
                    .unwrap_or_default()
                    .contains("GNOME")
            {
                let mut enabled = self.panel_enabled;
                if self.panel_available {
                    option(
                        ui,
                        "GNOME panel indicator",
                        "Show battery and DPI in the top bar.",
                        &mut enabled,
                    );
                } else {
                    row(ui, "GNOME panel indicator", |ui| {
                        hint(ui, "Available after signing in again")
                    });
                }
                if enabled != self.panel_enabled {
                    match panel_switch(enabled) {
                        Ok(()) => {
                            self.panel_enabled = enabled;
                            self.message("Indicator setting saved")
                        }
                        Err(e) => self.problem(e.to_string()),
                    }
                }
            } else {
                row(ui, "Tray indicator", |ui| {
                    if btn(ui, "Start indicator", false)
                        && let Ok(exe) = std::env::current_exe()
                    {
                        std::thread::spawn(move || {
                            let _ = Command::new(exe).arg("tray").status();
                        });
                        self.message("Starting tray indicator");
                    }
                });
            }
            ui.separator();
            row(ui, "Profile folder", |ui| {
                if btn(ui, "Open folder", false)
                    && let Ok(folder) = storage::dir()
                {
                    std::thread::spawn(move || {
                        let _ = Command::new(if cfg!(windows) {
                            "explorer.exe"
                        } else {
                            "xdg-open"
                        })
                        .arg(folder)
                        .status();
                    });
                }
            });
            ui.separator();
            row(ui, "Copy settings as JSON", |ui| {
                if btn(ui, "Copy", false)
                    && let Ok(text) = serde_json::to_string_pretty(p)
                {
                    ui.ctx().copy_text(text);
                    self.message("Copied profile")
                }
            });
        });
        if !compact(ui) {
            hint(
                ui,
                "Ctrl + R refreshes the mouse. Ctrl + S applies pending settings.",
            );
        }
    }
}
