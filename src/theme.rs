use eframe::egui::*;

pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let channel = |x: u8, y: u8| lerp(x as f32..=y as f32, t).round() as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}
pub fn apply(ctx: &Context, dark: bool, reduced: bool) {
    let t = ctx.animate_bool_with_time(Id::new("espresso"), dark, if reduced { 0. } else { 0.35 });
    let rgb = |n: u32| Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
    let pair = |a, b| blend(rgb(a), rgb(b), t);
    let bg = pair(0xf8f4eb, 0x191715);
    let side = pair(0xefe9dd, 0x211e1b);
    let panel = pair(0xfffcf5, 0x2b2723);
    let line = pair(0xd9d0c1, 0x463f38);
    let fg = pair(0x302a24, 0xf5ede1);
    let sub = pair(0x71685e, 0xb8aea2);
    let accent = pair(0xb45638, 0xf09572);
    ctx.style_mut(|s| {
        s.animation_time = if reduced { 0. } else { 0.16 };
        s.spacing.menu_margin = 5.into();
        let v = &mut s.visuals;
        v.menu_corner_radius = 9.into();
        v.popup_shadow = epaint::Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(if dark { 76 } else { 32 }),
        };
        v.dark_mode = dark;
        v.panel_fill = bg;
        v.faint_bg_color = side;
        v.window_fill = panel;
        v.extreme_bg_color = bg;
        v.window_stroke = Stroke::new(1.0f32, line);
        v.window_corner_radius = 12.into();
        v.override_text_color = Some(fg);
        v.hyperlink_color = accent;
        v.text_cursor.stroke.color = accent;
        v.selection.bg_fill = blend(bg, accent, 0.3);
        v.selection.stroke = Stroke::new(1.0f32, accent);
        v.widgets.noninteractive.fg_stroke.color = sub;
        v.widgets.noninteractive.bg_stroke.color = line;
        for (widget, color) in [
            (&mut v.widgets.inactive, side),
            (&mut v.widgets.hovered, blend(side, accent, 0.12)),
            (&mut v.widgets.active, blend(side, accent, 0.22)),
            (&mut v.widgets.open, side),
        ] {
            widget.bg_fill = color;
            widget.weak_bg_fill = color;
            widget.fg_stroke.color = fg;
            widget.bg_stroke = Stroke::new(1.0f32, line);
            widget.corner_radius = 7.into();
        }
    });
}
pub struct Palette {
    pub bg: Color32,
    pub side: Color32,
    pub panel: Color32,
    pub line: Color32,
    pub fg: Color32,
    pub sub: Color32,
    pub accent: Color32,
}
pub fn palette(ui: &Ui) -> Palette {
    let v = ui.visuals();
    Palette {
        bg: v.panel_fill,
        side: v.faint_bg_color,
        panel: v.window_fill,
        line: v.window_stroke.color,
        fg: v.text_color(),
        sub: v.widgets.noninteractive.fg_stroke.color,
        accent: v.hyperlink_color,
    }
}
