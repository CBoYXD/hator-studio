use super::*;

fn icon(p: &Painter, c: Pos2, i: usize, col: C) {
    let s = Stroke::new(1.55f32, col);
    let point = |x: f32, y: f32| c + vec2(x, y);
    let line = |a: f32, b: f32, d: f32, e: f32| {
        p.line_segment([point(a, b), point(d, e)], s);
    };
    let circle = |x, y, r| {
        p.circle_stroke(point(x, y), r, s);
    };
    let rect = |x, y, w, h, r| {
        p.rect_stroke(
            Rect::from_min_size(point(x, y), vec2(w, h)),
            r,
            s,
            StrokeKind::Middle,
        );
    };
    match i {
        0 => {
            rect(-6., -9., 12., 18., 6);
            line(0., -5., 0., -2.)
        }
        1 => {
            circle(0., 0., 7.);
            circle(0., 0., 2.);
            for x in [-1., 1.] {
                line(5. * x, 0., 9. * x, 0.);
                line(0., 5. * x, 0., 9. * x)
            }
        }
        2 => {
            for (y, x) in [(-6., -3.), (0., 4.), (6., -1.)] {
                line(-8., y, x - 2., y);
                circle(x, y, 2.);
                line(x + 2., y, 8., y)
            }
        }
        3 => {
            circle(0., 0., 4.);
            for j in 0..8 {
                let v = Vec2::angled(j as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([c + v * 6., c + v * 9.], s);
            }
        }
        4 => {
            for x in [-8., 2.] {
                for y in [-8., 2.] {
                    rect(x, y, 6., 6., 1)
                }
            }
        }
        5 => {
            for (j, h) in [3., 6., 9., 4., 6.].into_iter().enumerate() {
                let x = -8. + j as f32 * 4.;
                line(x, -h, x, h)
            }
        }
        6 => {
            rect(-8., -5., 16., 13., 2);
            line(-5., -8., 4., -8.)
        }
        7 => {
            circle(0., 0., 8.);
            line(0., -1., 0., 4.);
            p.circle_filled(point(0., -4.), 1., col);
        }
        _ => {}
    }
}
pub fn battery(p: &Painter, r: Rect, b: u8) {
    let r = r.shrink2(vec2(2., 1.));
    p.rect_stroke(r, 4, Stroke::new(1.4f32, DIM), StrokeKind::Inside);
    p.rect_filled(
        Rect::from_center_size(
            r.right_center() + vec2(1.8, 0.),
            vec2(2., r.height() * 0.44),
        ),
        1,
        DIM,
    );
    let mut fill = r.shrink(3.);
    fill.set_width(fill.width() * b.min(100) as f32 / 100.);
    p.rect_filled(fill, 2, if b <= 15 { ERR } else { GOOD });
}
pub fn shell(ui: &Ui, area: Rect, tex: &TextureHandle, preview: Option<&Profile>) -> Rect {
    let scale = (area.height() / 540.).min(area.width() / 320.);
    let r = Rect::from_center_size(area.center(), vec2(320., 540.) * scale);
    let pt = |x, y| r.min + vec2(x, y) * scale;
    let p = ui.painter_at(area);
    for k in 0..9 {
        let shift = k as f32;
        p.rect_filled(
            Rect::from_min_max(pt(33. - shift, 42.), pt(287. + shift, 519. + shift * 1.7)),
            125. * scale,
            C::from_black_alpha(13),
        );
    }
    p.image(
        tex.id(),
        r,
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        C::WHITE,
    );
    if let Some(profile) = preview {
        let t = ui.input(|i| i.time) as f32;
        let moving = profile.light_on && profile.light_mode != 3
            || profile.wheel_on && profile.wheel_mode == 2;
        if moving && ui.is_rect_visible(area) && ui.input(|i| i.focused) {
            ui.ctx().request_repaint_after(Duration::from_millis(45));
        }
        if profile.wheel_on {
            let alpha = if profile.wheel_mode == 2 {
                0.65 + 0.35 * (t * (0.8 + profile.wheel_speed as f32 * 0.55)).sin()
            } else {
                1.
            };
            let c = rgb(profile.current().color)
                .gamma_multiply(alpha * (0.26 + profile.wheel_brightness as f32 / 345.));
            for x in [146., 174.] {
                for (width, strength) in [(19., 0.11), (10., 0.22), (4., 1.)] {
                    p.line_segment(
                        [pt(x, 81.), pt(x, 144.)],
                        Stroke::new(width * scale, c.gamma_multiply(strength)),
                    );
                }
            }
        }
        if profile.light_on {
            let xy = |u: f32| pt(160. + 128. * u.sin(), 387. + 126. * u.cos());
            let phase = t * (profile.light_speed as f32 + 1.) * 0.022;
            for i in 0..90 {
                let q = i as f32 / 90.;
                let a = q * 2.65 - 1.325;
                let col = match profile.light_mode {
                    2 => rgb(profile.light_color).gamma_multiply(0.65 + 0.35 * (phase * 13.).sin()),
                    3 => rgb(profile.light_color),
                    4 => C::from(eg::ecolor::Hsva::new(phase.fract(), 0.8, 1., 1.)),
                    5 => C::from(eg::ecolor::Hsva::new((phase + q * 3.).fract(), 0.9, 1., 1.))
                        .gamma_multiply(0.6 + 0.4 * (q * 22. - phase * 22.).sin()),
                    _ => C::from(eg::ecolor::Hsva::new(
                        (q * 0.85 + phase).fract(),
                        0.86,
                        1.,
                        1.,
                    )),
                }
                .gamma_multiply((profile.light_brightness + 2) as f32 / 11.);
                for (w, alpha) in [(19., 0.08), (11., 0.17), (5., 1.)] {
                    p.line_segment(
                        [xy(a), xy(a + 0.032)],
                        Stroke::new(scale * w, col.gamma_multiply(alpha)),
                    );
                }
            }
        }
    }
    r
}
impl HatorStudio {
    pub(super) fn sidebar(&mut self, ctx: &Context) {
        SidePanel::left("nav")
            .frame(
                Frame::new()
                    .fill(SIDE)
                    .inner_margin(Margin::symmetric(13, 19)),
            )
            .resizable(false)
            .exact_width(192.)
            .show(ctx, |ui| {
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 36.), Sense::hover());
                let left = r.left_center() + vec2(3., 0.);
                ui.painter().image(
                    self.logo.id(),
                    Rect::from_center_size(left + vec2(17., 0.), vec2(34., 34.)),
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    C::WHITE,
                );
                ui.painter().text(
                    left + vec2(44., -8.),
                    Align2::LEFT_CENTER,
                    "Hator Studio",
                    bold(15.5),
                    TEXT,
                );
                ui.painter().text(
                    left + vec2(44., 10.),
                    Align2::LEFT_CENTER,
                    "Unofficial",
                    font(12.),
                    ACCENT,
                );
                ui.add_space(15.);
                ui.spacing_mut().item_spacing.y = 4.;
                for (i, name) in PAGES.iter().enumerate() {
                    if i == 1 || i == 6 {
                        ui.add_space(12.);
                        ui.horizontal(|ui| {
                            ui.add_space(10.);
                            ui.label(
                                RichText::new(if i == 1 { "Mouse" } else { "App" })
                                    .size(12.5)
                                    .color(DIM),
                            )
                        });
                        ui.add_space(2.);
                    }
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 39.), Sense::click());
                    if resp.clicked() {
                        self.page = i
                    }
                    let on = i == self.page;
                    let col = if on { ACCENT } else { TEXT };
                    if on || resp.hovered() {
                        ui.painter()
                            .rect_filled(rect, 9, if on { ACTIVE } else { FIELD });
                    }
                    icon(
                        ui.painter(),
                        rect.left_center() + vec2(22., 0.),
                        i,
                        if on { ACCENT } else { DIM },
                    );
                    ui.painter().text(
                        rect.left_center() + vec2(44., 0.),
                        Align2::LEFT_CENTER,
                        name,
                        if on { bold(14.) } else { font(14.5) },
                        col,
                    );
                    resp.widget_info(|| {
                        WidgetInfo::selected(WidgetType::SelectableLabel, true, on, *name)
                    });
                    resp.on_hover_cursor(CursorIcon::PointingHand);
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 65.), Sense::hover());
                    let p = ui.painter();
                    p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0f32, BORDER));
                    p.text(
                        r.min + vec2(7., 25.),
                        Align2::LEFT_CENTER,
                        "Pulsar 3 Pro",
                        bold(14.),
                        TEXT,
                    );
                    let label = if self.online {
                        self.baseline
                            .as_ref()
                            .map_or("Connecting", |s| &s.status.connection)
                    } else {
                        "Offline"
                    };
                    p.circle_filled(
                        r.min + vec2(11., 49.),
                        3.5,
                        if self.online { GOOD } else { DIM },
                    );
                    p.text(
                        r.min + vec2(22., 49.),
                        Align2::LEFT_CENTER,
                        label,
                        font(12.5),
                        DIM,
                    );
                    if let Some(s) = &self.baseline
                        && self.online
                    {
                        battery(
                            p,
                            Rect::from_center_size(r.right_top() + vec2(-26., 25.), vec2(34., 18.)),
                            s.status.battery,
                        );
                        p.text(
                            r.right_top() + vec2(-9., 49.),
                            Align2::RIGHT_CENTER,
                            format!("{}%", s.status.battery),
                            font(12.5),
                            DIM,
                        );
                    }
                });
            });
    }
    pub(super) fn footer(&mut self, ctx: &Context) {
        TopBottomPanel::bottom("footer")
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(26, 14)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let dirty = self.dirty();
                    let busy = self.task.as_ref().is_some_and(|t| t.kind != Op::Watch);
                    let text = if busy {
                        if matches!(
                            self.task.as_ref().map(|t| t.kind),
                            Some(Op::Apply | Op::Recover)
                        ) {
                            "Writing and verifying…"
                        } else {
                            "Reading mouse…"
                        }
                    } else if self.error {
                        &self.status
                    } else if dirty {
                        "Unsaved changes"
                    } else {
                        &self.status
                    };
                    if busy {
                        ui.spinner();
                    }
                    let label = Label::new(RichText::new(text).size(13.).color(if self.error {
                        ERR
                    } else if dirty {
                        ACCENT
                    } else {
                        DIM
                    }))
                    .truncate();
                    ui.allocate_ui_with_layout(
                        vec2(ui.available_width() - if dirty { 415. } else { 132. }, 31.),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(label).on_hover_text(text);
                        },
                    );
                    right(ui, |ui| {
                        if dirty {
                            ui.add_enabled_ui(
                                self.online
                                    && !self.conflict
                                    && !self.pending
                                    && self.task.is_none(),
                                |ui| {
                                    if btn(
                                        ui,
                                        if self.demo.is_some() {
                                            "Keep in demo"
                                        } else {
                                            "Apply changes"
                                        },
                                        true,
                                    ) {
                                        self.start(ctx, Op::Apply)
                                    }
                                },
                            );
                            ui.add_enabled_ui(!busy, |ui| {
                                if btn(ui, "Review", false) {
                                    self.reviewing = true;
                                }
                                if btn(ui, "Discard", false) {
                                    self.draft = self.baseline.as_ref().map(|s| s.profile.clone());
                                    self.message("Draft discarded");
                                    if self.conflict {
                                        self.start(ctx, Op::Read)
                                    }
                                }
                            });
                        }
                        ui.add_enabled_ui(self.task.is_none(), |ui| {
                            if btn(
                                ui,
                                if self.demo.is_some() {
                                    "Reset demo"
                                } else {
                                    "Refresh"
                                },
                                false,
                            ) {
                                self.refresh(ctx)
                            }
                        });
                    });
                });
            });
    }
}
