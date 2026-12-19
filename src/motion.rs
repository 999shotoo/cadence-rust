use eframe::egui::*;
pub fn ease(ui: &Ui, id: Id, on: bool, seconds: f32) -> f32 {
    ui.ctx().animate_bool_with_time(
        id,
        on,
        if ui.style().animation_time == 0. {
            0.
        } else {
            seconds
        },
    )
}
pub fn highlight(ui: &Ui, h: &Response) -> f32 {
    let hover = ease(ui, h.id.with("hover"), h.hovered(), 0.14);
    let press = ease(ui, h.id.with("press"), h.is_pointer_button_down_on(), 0.085);
    (hover * 0.8 + press * 0.2).min(1.)
}
#[derive(Default)]
pub struct Transition {
    start: Option<f64>,
}
impl Transition {
    pub fn restart(&mut self, ctx: &Context) {
        self.start = Some(ctx.input(|i| i.time));
        ctx.request_repaint()
    }
    pub fn progress(&mut self, ctx: &Context, seconds: f32) -> f32 {
        let Some(start) = self.start else { return 1. };
        let t = ((ctx.input(|i| i.time) - start) as f32 / seconds).clamp(0., 1.);
        if t >= 1. || ctx.style().animation_time == 0. {
            self.start = None;
            return 1.;
        }
        ctx.request_repaint();
        1. - (1. - t).powi(3)
    }
}

#[derive(Default)]
pub struct Playhead {
    last: f32,
    shown: f32,
}
impl Playhead {
    pub fn sample(&mut self, ui: &Ui, actual: f32, playing: bool, changing: bool) -> f32 {
        let dt = ui.input(|i| i.stable_dt).min(0.05);
        if !playing
            || changing
            || (actual - self.shown).abs() > 0.2
            || actual < self.last
            || ui.style().animation_time == 0.
        {
            self.shown = actual;
        } else {
            self.shown = (self.shown + dt).min(actual + 0.04).max(actual);
        }
        self.last = actual;
        self.shown
    }
}

// Ease discrete wheel ticks on top of egui's scroll input. Keep precision
// trackpad events direct and discard the tail on direction changes.
#[derive(Default)]
pub struct Wheel {
    tail: f32,
    active: bool,
}
impl Wheel {
    pub fn update(&mut self, ctx: &Context, reduced: bool) {
        if reduced {
            *self = Self::default();
            return;
        }
        ctx.input_mut(|i| {
            for e in &i.events {
                if let Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                    ..
                } = e
                {
                    if modifiers.ctrl
                        || modifiers.command
                        || modifiers.shift
                        || *unit == MouseWheelUnit::Point
                    {
                        *self = Self::default();
                        return;
                    }
                    self.active = true;
                    if delta.y * self.tail < 0. {
                        self.tail = 0.;
                    }
                }
            }
            if !self.active {
                return;
            }
            self.tail += i.smooth_scroll_delta.y;
            let amount = self.tail * (1. - (-i.stable_dt * 32.).exp());
            self.tail -= amount;
            i.smooth_scroll_delta.y = amount;
            if self.tail.abs() < 0.12 {
                i.smooth_scroll_delta.y += self.tail;
                *self = Self::default();
            }
        });
        if self.active {
            ctx.request_repaint()
        }
    }
}

// Keep only the visible drawing commands. The outgoing page stays inert while
// the incoming page handles input, without running either view twice.
#[derive(Default)]
pub struct PageFade {
    screen: Option<Screen>,
    previous: Option<Screen>,
    full: bool,
    sidebar_len: usize,
    outgoing_skip: usize,
    last: Vec<epaint::ClippedShape>,
    outgoing: Vec<epaint::ClippedShape>,
    start: Option<f64>,
}
#[derive(PartialEq)]
pub enum Screen {
    Library(crate::Page),
    Lyrics,
}

pub fn paint_index(ui: &Ui) -> usize {
    ui.ctx()
        .graphics(|g| g.get(ui.layer_id()).map_or(0, |p| p.next_idx().0))
}

fn dim(shape: &mut Shape, alpha: f32) {
    if let Shape::Text(text) = shape {
        text.opacity_factor *= alpha;
    } else {
        epaint::shape_transform::adjust_colors(shape, move |c| *c = c.gamma_multiply(alpha));
    }
}
impl PageFade {
    pub fn active(&self) -> bool {
        self.start.is_some()
    }
    pub fn finish(&mut self, ui: &Ui, screen: Screen, first: usize, body: usize) {
        if ui.style().animation_time == 0. {
            *self = Self::default();
            return;
        }
        const DURATION: f64 = 0.16;
        let now = ui.input(|i| i.time);
        let layer = ui.layer_id();
        if self.screen.as_ref() != Some(&screen) {
            if self.screen.is_some() && !self.last.is_empty() {
                self.full =
                    matches!(self.screen, Some(Screen::Lyrics)) || matches!(screen, Screen::Lyrics);
                self.outgoing_skip = if self.full { 0 } else { self.sidebar_len };
                self.outgoing = std::mem::take(&mut self.last);
                // Quickly returning to the previous screen reverses the fade.
                let reverse = self.previous.as_ref() == Some(&screen);
                let elapsed = self
                    .start
                    .map_or(DURATION, |start| (now - start).clamp(0., DURATION));
                self.start = Some(if reverse {
                    now - (DURATION - elapsed)
                } else {
                    now
                });
                self.previous = self.screen.take();
            }
            self.screen = Some(screen);
        }
        let t = self
            .start
            .map_or(1., |start| ((now - start) / DURATION).clamp(0., 1.) as f32);
        let alpha = t * t * (3. - 2. * t);
        if t >= 1. {
            self.start = None;
            self.outgoing.clear();
            self.previous = None;
        }
        // Leave the sidebar steady between library pages. Include it when lyrics
        // replace the library, and when the library returns.
        self.sidebar_len = body - first;
        let from = if self.full { first } else { body };
        ui.ctx().graphics_mut(|g| {
            let list = g.entry(layer);
            self.last.clear();
            self.last.extend(list.all_entries().skip(first).cloned());
            if t < 1. {
                for i in from..list.next_idx().0 {
                    list.mutate_shape(layers::ShapeIdx(i), |s| dim(&mut s.shape, alpha));
                }
                for old in self.outgoing.iter().skip(self.outgoing_skip) {
                    let clip = old.clip_rect;
                    if clip.is_positive() {
                        let mut shape = old.shape.clone();
                        dim(&mut shape, 1. - alpha);
                        list.add(clip, shape);
                    }
                }
            }
        });
        if self.active() {
            ui.ctx().request_repaint();
        }
    }
}
