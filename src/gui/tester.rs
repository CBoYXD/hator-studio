//! Only consume events delivered to this focused window in the test area.
//! No raw input device access, global hooks or click history on disk.
use super::*;
use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct InputTest {
    buttons: [u32; 5],
    held: [bool; 5],
    scroll: [u32; 2],
    recent: VecDeque<f64>,
    last: Option<(usize, f64)>,
}

impl InputTest {
    fn update(&mut self, events: &[eg::Event], inside: Rect, hover: bool, focused: bool, now: f64) {
        self.recent.retain(|t| now - t < 1.);
        if !focused {
            self.held = [false; 5];
            return;
        }
        for e in events {
            match e {
                eg::Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    ..
                } => {
                    let i = *button as usize;
                    if !pressed {
                        self.held[i] = false;
                    } else if inside.contains(*pos) {
                        self.held[i] = true;
                        self.buttons[i] += 1;
                        self.last = Some((i, now));
                        self.recent.push_back(now);
                    }
                }
                eg::Event::MouseWheel { delta, .. } if hover && delta.y != 0. => {
                    let i = usize::from(delta.y < 0.);
                    self.scroll[i] += 1;
                    self.last = Some((5 + i, now));
                }
                eg::Event::PointerGone => self.held = [false; 5],
                _ => {}
            }
        }
    }

    pub fn show(&mut self, ctx: &Context) -> bool {
        let mut done = false;
        let modal = Modal::new(Id::new("test-buttons"))
            .frame(
                Frame::popup(&ctx.style())
                    .inner_margin(18)
                    .corner_radius(15),
            )
            .show(ctx, |ui| {
                ui.set_width(575.);
                heading(ui, "Input test");
                hint(
                    ui,
                    "Click or scroll inside the pad. Only events sent to this window count.",
                );
                let (area, r) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 156.), Sense::hover());
                let now = ui.input(|i| {
                    self.update(&i.events, area, r.hovered(), i.focused, i.time);
                    i.time
                });
                let p = ui.painter_at(area);
                p.rect_filled(area, 12, if r.hovered() { ACTIVE } else { CARD });
                let names = [
                    "Left",
                    "Right",
                    "Middle",
                    "Back",
                    "Forward",
                    "Wheel up",
                    "Wheel down",
                ];
                let value = self.last.map_or("Test here", |(n, _)| names[n]);
                p.text(
                    area.center() - vec2(0., 12.),
                    Align2::CENTER_CENTER,
                    value,
                    bold(23.),
                    TEXT,
                );
                p.text(
                    area.center() + vec2(0., 19.),
                    Align2::CENTER_CENTER,
                    format!("{} clicks in the last second", self.recent.len()),
                    font(13.),
                    DIM,
                );
                if !self.recent.is_empty() || self.last.is_some_and(|(_, t)| now - t < 0.28) {
                    ctx.request_repaint_after(Duration::from_millis(50));
                }
                ui.columns(5, |cols| {
                    for (n, col) in cols.iter_mut().enumerate() {
                        let active = self.held[n]
                            || self.last.is_some_and(|(i, t)| n == i && now - t < 0.28);
                        Frame::new()
                            .fill(if active { ACTIVE } else { CARD })
                            .corner_radius(8)
                            .inner_margin(9)
                            .show(col, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.vertical_centered(|ui| {
                                    hint(ui, names[n]);
                                    ui.label(
                                        RichText::new(self.buttons[n].to_string())
                                            .font(bold(18.))
                                            .color(if active { ACCENT } else { TEXT }),
                                    );
                                });
                            });
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "Scroll events    ↑  {}      ↓  {}",
                        self.scroll[0], self.scroll[1]
                    ));
                    right(ui, |ui| {
                        done = btn(ui, "Done", true);
                        if btn(ui, "Reset", false) {
                            *self = Self::default();
                        }
                    })
                });
                hint(
                    ui,
                    "The OS may remap or consume side buttons. The DPI switch stays on the mouse.",
                );
            });
        !done && !modal.should_close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_require_focus_and_a_hit_inside_the_pad() {
        let mut test = InputTest::default();
        let area = Rect::from_min_max(pos2(10., 10.), pos2(100., 100.));
        let press = |x| eg::Event::PointerButton {
            pos: pos2(x, 50.),
            button: PointerButton::Extra1,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        test.update(&[press(20.)], area, true, false, 1.);
        test.update(&[press(0.), press(20.)], area, true, true, 2.);
        assert_eq!(test.buttons, [0, 0, 0, 1, 0]);
        assert_eq!(test.recent.len(), 1);
        test.update(&[], area, false, false, 3.);
        assert!(test.recent.is_empty());
        assert!(!test.held[3]);
    }
}
