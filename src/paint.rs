use super::{motion::*, theme::*};
use eframe::egui::*;
pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let mut heading = fonts.families[&FontFamily::Proportional].clone();
    #[cfg(windows)]
    if let Some(folder) = std::env::var_os("WINDIR") {
        let dir = std::path::PathBuf::from(folder).join("Fonts");
        for (name, bold) in [("segoeui.ttf", false), ("segoeuib.ttf", true)] {
            if let Ok(bytes) = std::fs::read(dir.join(name)) {
                fonts
                    .font_data
                    .insert(name.into(), FontData::from_owned(bytes).into());
                let list = if bold {
                    &mut heading
                } else {
                    fonts.families.get_mut(&FontFamily::Proportional).unwrap()
                };
                list.insert(0, name.into());
            }
        }
    }
    fonts
        .families
        .insert(FontFamily::Name("heading".into()), heading);
    ctx.set_fonts(fonts);
}
fn font(size: f32) -> FontId {
    if size >= 22. || size == 12. {
        FontId::new(size, FontFamily::Name("heading".into()))
    } else {
        FontId::proportional(size)
    }
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w.max(0.), h.max(0.)))
}
pub fn fill(ui: &Ui, r: Rect, radius: u8, c: Color32) {
    ui.painter().rect_filled(r, radius, c);
}
pub fn text(ui: &Ui, x: f32, y: f32, s: impl ToString, size: f32, c: Color32) {
    ui.painter().text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        s.to_string(),
        font(size),
        c,
    );
}
pub fn clip(ui: &Ui, x: f32, y: f32, w: f32, s: &str, size: f32, c: Color32) {
    let p = ui.painter().with_clip_rect(rect(x, y - size, w, size * 2.));
    p.text(pos2(x, y), Align2::LEFT_CENTER, s, font(size), c);
}
pub fn area(ui: &mut Ui, r: Rect, id: &str) -> Ui {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(r));
    child.spacing_mut().item_spacing = Vec2::ZERO;
    child
}
pub fn hit(ui: &mut Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn glyph(ui: &Ui, at: Pos2, kind: &str, c: Color32, size: f32) {
    let p = ui.painter();
    let q = |x: f32, y: f32| at + vec2(x, y) * size / 24.;
    let stroke = Stroke::new((size / 13.).max(1.3), c);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| q(x, y)).collect(),
            stroke,
        ));
    };
    let tri = |s: f32| {
        p.add(Shape::convex_polygon(
            vec![q(-6. * s, -8.), q(-6. * s, 8.), q(7. * s, 0.)],
            c,
            Stroke::NONE,
        ));
    };
    match kind {
        "settings" => {
            for (y, x) in [(-6., 3.), (0., -4.), (6., 2.)] {
                line(&[(-10., y), (x - 2., y)]);
                line(&[(x + 2., y), (10., y)]);
                p.circle_stroke(q(x, y), size * 0.093, stroke);
            }
        }
        "theme" => {
            let radius = size * 0.42;
            p.circle_stroke(at, radius, stroke);
            let start = if ui.visuals().dark_mode {
                std::f32::consts::FRAC_PI_2
            } else {
                -std::f32::consts::FRAC_PI_2
            };
            let half = (0..=32)
                .map(|i| at + Vec2::angled(start + std::f32::consts::PI * i as f32 / 32.) * radius)
                .collect();
            p.add(Shape::convex_polygon(half, c, Stroke::NONE));
        }
        "motion" => {
            line(&[
                (-10., 0.),
                (-6., 0.),
                (-3., -7.),
                (1., 7.),
                (5., -2.),
                (7., 0.),
                (10., 0.),
            ]);
        }
        "logo" => {
            for (i, h) in [3., 7., 11., 5., 8., 3.].iter().enumerate() {
                let x = i as f32 * 4. - 10.;
                p.line_segment([q(x, -h), q(x, *h)], Stroke::new(size / 9., c));
            }
        }
        "search" => {
            p.circle_stroke(q(-2., -2.), size * 0.29, stroke);
            line(&[(3., 3.), (9., 9.)]);
        }
        "songs" => {
            line(&[(-5., 5.), (-5., -6.), (7., -9.), (7., 3.)]);
            p.circle_filled(q(-7., 6.), size / 7., c);
            p.circle_filled(q(5., 4.), size / 7., c);
        }
        "albums" => {
            p.circle_stroke(at, size * 0.39, stroke);
            p.circle_stroke(at, size * 0.12, stroke);
            line(&[(-6., 0.), (-5., -3.), (-3., -5.)]);
        }
        "artists" => {
            p.circle_stroke(q(0., -5.), size / 6., stroke);
            line(&[
                (-8., 9.),
                (-7., 5.),
                (-4., 3.),
                (4., 3.),
                (7., 5.),
                (8., 9.),
            ]);
        }
        "folders" => line(&[
            (-10., -7.),
            (-3., -7.),
            (0., -4.),
            (10., -4.),
            (10., 8.),
            (-10., 8.),
            (-10., -7.),
        ]),
        "heart" | "liked" => {
            let pts: Vec<_> = (0..=36)
                .map(|i| {
                    let t = i as f32 * std::f32::consts::TAU / 36.;
                    q(
                        10. * t.sin().powi(3),
                        -0.56
                            * (13. * t.cos()
                                - 5. * (2. * t).cos()
                                - 2. * (3. * t).cos()
                                - (4. * t).cos()),
                    )
                })
                .collect();
            if kind == "liked" {
                for pair in pts.windows(2) {
                    p.add(Shape::convex_polygon(
                        vec![at, pair[0], pair[1]],
                        c,
                        Stroke::NONE,
                    ));
                }
            }
            p.add(Shape::line(pts, stroke));
        }
        "queue" => {
            for y in [-7., 0., 7.] {
                line(&[(-10., y), (if y < 0. { 9. } else { 0. }, y)]);
            }
            line(&[(4., 4.), (11., 4.)]);
            line(&[(7.5, 0.5), (7.5, 7.5)]);
        }
        "up" => line(&[(-7., 3.), (0., -4.), (7., 3.)]),
        "down" => line(&[(-7., -3.), (0., 4.), (7., -3.)]),
        "list" => {
            for y in [-6., 0., 6.] {
                line(&[(-9., y), (9., y)]);
            }
        }
        "check" => line(&[(-7., 0.), (-2., 5.), (7., -5.)]),
        "edit" => line(&[
            (-7., 7.),
            (-6., 3.),
            (4., -7.),
            (7., -4.),
            (-3., 6.),
            (-7., 7.),
        ]),
        "plus" => {
            line(&[(0., -7.), (0., 7.)]);
            line(&[(-7., 0.), (7., 0.)]);
        }
        "minus" => line(&[(-7., 0.), (7., 0.)]),
        "close" => {
            line(&[(-7., -7.), (7., 7.)]);
            line(&[(-7., 7.), (7., -7.)]);
        }
        "max" => line(&[(-7., -7.), (7., -7.), (7., 7.), (-7., 7.), (-7., -7.)]),
        "back" => line(&[(3., -7.), (-4., 0.), (3., 7.)]),
        "play" => tri(1.),
        "pause" => {
            for x in [-4., 4.] {
                p.line_segment([q(x, -7.), q(x, 7.)], Stroke::new(size / 6., c));
            }
        }
        "next" | "prev" => {
            let s = if kind == "next" { 1. } else { -1. };
            tri(s);
            line(&[(8. * s, -8.), (8. * s, 8.)]);
        }
        "repeat" => {
            line(&[(-9., 0.), (-9., -6.), (8., -6.), (5., -9.)]);
            line(&[(8., -6.), (5., -3.)]);
            line(&[(9., 0.), (9., 6.), (-8., 6.), (-5., 9.)]);
            line(&[(-8., 6.), (-5., 3.)]);
        }
        "shuffle" => {
            for s in [-1., 1.] {
                line(&[(-10., -6. * s), (-5., -6. * s), (5., 6. * s), (10., 6. * s)]);
                line(&[(7., 3. * s), (10., 6. * s), (7., 9. * s)]);
            }
        }
        "volume" | "mute" => {
            line(&[
                (-10., -3.),
                (-6., -3.),
                (-1., -8.),
                (-1., 8.),
                (-6., 3.),
                (-10., 3.),
                (-10., -3.),
            ]);
            if kind == "mute" {
                line(&[(4., -3.), (10., 3.)]);
                line(&[(10., -3.), (4., 3.)]);
            } else {
                line(&[(3., -4.), (5., 0.), (3., 4.)]);
                line(&[(7., -7.), (10., 0.), (7., 7.)]);
            }
        }
        _ => {
            for x in [-6., 0., 6.] {
                p.circle_filled(q(x, 0.), size / 12., c);
            }
        }
    }
}

pub fn icon(ui: &mut Ui, x: f32, y: f32, kind: &str, tip: &str, active: bool) -> bool {
    let c = palette(ui);
    let r = rect(x - 15., y - 15., 30., 30.);
    let h = hit(ui, r, tip).on_hover_text(tip);
    let hover = highlight(ui, &h);
    let t = ease(ui, h.id.with("active"), active, 0.21);
    let color = if kind == "close" { c.accent } else { c.line };
    fill(ui, r, 7, color.gamma_multiply(hover * 0.65));
    glyph(
        ui,
        r.center(),
        kind,
        blend(blend(c.sub, c.fg, hover), c.accent, t),
        19.,
    );
    h.clicked()
}
pub fn pill(ui: &mut Ui, r: Rect, label: &str, kind: &str, primary: bool) -> bool {
    let c = palette(ui);
    let h = hit(ui, r, label);
    let hover = highlight(ui, &h);
    let fg = if primary { c.panel } else { c.fg };
    let base = if primary {
        blend(c.accent, c.fg, hover * 0.14)
    } else {
        blend(c.panel, c.side, hover)
    };

    fill(ui, r.translate(vec2(0., 1.5)), 8, c.line);
    fill(ui, r, 8, base);
    ui.painter().rect_stroke(
        r,
        8,
        Stroke::new(1.0f32, if primary { c.accent } else { c.line }),
        StrokeKind::Inside,
    );
    let offset = if kind.is_empty() { 0. } else { 10. };
    if !kind.is_empty() {
        glyph(ui, pos2(r.left() + 19., r.center().y), kind, fg, 17.)
    }
    ui.painter().text(
        r.center() + vec2(offset, 0.),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(14.),
        fg,
    );
    h.clicked()
}
pub fn sleeve(ui: &Ui, r: Rect, key: &str) {
    let hash = key
        .bytes()
        .fold(71usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
    let colors = [
        (0x4d375e, 0xe4af83),
        (0x813f31, 0xf4c094),
        (0x344c55, 0xb1cdc0),
        (0x524c3e, 0xe6d7aa),
        (0x73423f, 0xffca6f),
        (0x245452, 0xb9c799),
    ];
    let (a, b) = colors[hash % colors.len()];
    let col = |v: i32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
    fill(ui, r, 6, col(a));
    let p = ui.painter().with_clip_rect(r.shrink(2.));
    let w = r.width();
    let o = r.center() + vec2(if hash % 2 == 0 { -0.14 } else { 0.14 }, -0.08) * w;
    if hash % 5 == 2 {
        for i in 0..6 {
            let offset = w * (0.12 + i as f32 * 0.15);
            p.rect_filled(
                rect(r.left() + offset, r.top() + w * 0.15, w * 0.078, w * 0.7),
                4,
                col(b),
            );
        }
        p.circle_filled(r.center(), w * 0.27, col(a));
        p.circle_stroke(r.center(), w * 0.17, Stroke::new(w * 0.046, col(b)));
        return;
    }
    if hash % 5 == 3 {
        p.circle_filled(r.center() - vec2(0., w * 0.06), w * 0.31, col(b));
        for i in 0..6 {
            let y = r.center().y + i as f32 * w * 0.066;
            p.line_segment(
                [pos2(r.left(), y), pos2(r.right(), y)],
                Stroke::new(w * 0.032, col(a)),
            );
        }
        return;
    }
    if hash % 5 == 1 {
        for i in 0..7 {
            let pt = r.left_bottom() - vec2(0., w * (i as f32 * 0.12 - 0.25));
            p.line_segment([pt, pt + vec2(w, -w * 0.7)], Stroke::new(w * 0.052, col(b)));
        }
        p.circle_filled(r.center(), w * 0.22, col(a));
        p.circle_filled(r.center(), w * 0.155, col(b));
        return;
    }
    for i in 1..=5 {
        p.circle_stroke(o, w * i as f32 * 0.092, Stroke::new(w * 0.026, col(b)));
    }
    p.circle_filled(o, w * 0.105, col(b));
}

pub fn option_row(ui: &mut Ui, key: &str, label: &str, selected: bool) -> bool {
    let c = palette(ui);
    let (id, r) = ui.allocate_space(vec2(ui.available_width(), 29.));
    let h = ui
        .interact(r, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let t = highlight(ui, &h);
    fill(
        ui,
        r,
        5,
        blend(
            c.panel,
            c.accent,
            0.16 * t + if selected { 0.06 } else { 0. },
        ),
    );
    glyph(
        ui,
        pos2(r.left() + 16., r.center().y),
        key,
        if selected || key == "liked" {
            c.accent
        } else {
            blend(c.sub, c.accent, t)
        },
        16.,
    );
    clip(
        ui,
        r.left() + 33.,
        r.center().y,
        r.width() - 39.,
        label,
        13.5,
        c.fg,
    );
    h.clicked()
}
pub fn menu_item(ui: &mut Ui, key: &str, label: &str) -> bool {
    ui.set_width(191.);
    ui.spacing_mut().item_spacing = vec2(0., 1.);
    if option_row(ui, key, label, false) {
        ui.close_menu();
        true
    } else {
        false
    }
}
pub fn menu_rule(ui: &mut Ui) {
    let (_, r) = ui.allocate_space(vec2(ui.available_width(), 7.));
    fill(
        ui,
        rect(r.left() + 7., r.center().y, r.width() - 14., 1.),
        0,
        palette(ui).line,
    );
}
