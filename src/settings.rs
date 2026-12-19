use super::*;

fn switch(ui: &mut Ui, r: Rect, label: &str, value: &mut bool) -> bool {
    let c = palette(ui);
    let response = hit(ui, r, label);
    if response.clicked() {
        *value = !*value
    }
    let amount = ease(ui, response.id.with("toggle"), *value, 0.12);
    let center = r.center().y;
    text(ui, r.left() + 16., center, label, 15., c.fg);
    let track = rect(r.right() - 58., center - 10., 40., 20.);
    fill(ui, track, 10, blend(c.sub, c.accent, amount));
    ui.painter()
        .circle_filled(pos2(track.left() + 10. + 20. * amount, center), 7., c.panel);
    response.clicked()
}
fn group(ui: &mut Ui, width: f32, title: &str, rows: usize) -> Rect {
    let (_, r) = ui.allocate_space(vec2(width, 48. + rows as f32 * 44.));
    let c = palette(ui);
    text(ui, r.left(), r.top() + 17., title, 12., c.sub);
    let card = rect(r.left(), r.top() + 34., width, rows as f32 * 44.);
    fill(ui, card, 9, c.panel);
    ui.painter()
        .rect_stroke(card, 9, Stroke::new(1.0f32, c.line), StrokeKind::Inside);
    for i in 1..rows {
        fill(
            ui,
            rect(
                card.left() + 16.,
                card.top() + i as f32 * 44.,
                width - 32.,
                1.,
            ),
            0,
            blend(c.panel, c.line, 0.6),
        )
    }
    card
}
fn row(card: Rect, i: usize) -> Rect {
    rect(card.left(), card.top() + i as f32 * 44., card.width(), 44.)
}

impl App {
    pub(super) fn settings_page(&mut self, ui: &mut Ui, w: f32, h: f32, reset: bool) {
        let c = palette(ui);
        let x = 227.;
        let width = w - x - 26.;
        text(ui, x, 183., "Settings", 28., c.fg);
        let mut child = area(ui, rect(x, 207., width, h - 220.), "settings");
        let mut scroll = ScrollArea::vertical().id_salt("settings-pane");
        if reset {
            scroll = scroll.vertical_scroll_offset(0.)
        }
        scroll.show(&mut child, |ui| {
            let width = width - 13.;
            let mut save = false;
            let mixer = &mut self.lib.mixer;
            let card = group(ui, width, "PLAYBACK", if mixer.enabled { 5 } else { 2 });
            let expanded = mixer.enabled;
            save |= switch(ui, row(card, 0), "Crossfade tracks", &mut mixer.enabled);
            if expanded {
                let y = row(card, 1).center().y;
                text(ui, x + 16., y, "Overlap", 15., c.fg);
                let seconds = mixer.seconds.clamp(1, 12);
                let (v, end) = panels::slider(
                    ui,
                    rect(card.right() - 285., y - 15., 209., 30.),
                    "fade-duration",
                    (seconds - 1) as f32 / 11.,
                );
                if let Some(v) = v {
                    mixer.seconds = 1 + (v * 11.).round() as u8;
                }
                save |= end;
                text(
                    ui,
                    card.right() - 56.,
                    y,
                    format!("{} s", mixer.seconds),
                    15.,
                    c.accent,
                );
                let y = row(card, 2).center().y;
                text(ui, x + 16., y, "Fade curve", 15., c.fg);
                for (offset, label, power) in [(225., "Equal power", true), (102., "Linear", false)]
                {
                    let r = rect(
                        card.right() - offset,
                        y - 15.,
                        if power { 115. } else { 86. },
                        30.,
                    );
                    if pill(ui, r, label, "", power == mixer.equal_power) {
                        mixer.equal_power = power;
                        save = true;
                    }
                }
                save |= switch(
                    ui,
                    row(card, 3),
                    "Short fade when skipping tracks",
                    &mut mixer.smooth_skips,
                );
            }
            self.deck.configure(*mixer);
            save |= switch(
                ui,
                row(card, if expanded { 4 } else { 1 }),
                "Automatically queue similar songs",
                &mut self.lib.automatic_mix,
            );
            let card = group(ui, width, "APPEARANCE", 2);
            save |= switch(ui, row(card, 0), "Dark mode", &mut self.lib.dark);
            save |= switch(
                ui,
                row(card, 1),
                "Reduce motion",
                &mut self.lib.reduced_motion,
            );
            #[cfg(windows)]
            {
                let expanded = self.lib.discord;
                let card = group(ui, width, "WINDOWS & DISCORD", if expanded { 3 } else { 2 });
                save |= switch(
                    ui,
                    row(card, 0),
                    "Close to tray while music is playing",
                    &mut self.lib.close_to_tray,
                );
                save |= switch(
                    ui,
                    row(card, 1),
                    "Share the current song on Discord",
                    &mut self.lib.discord,
                );
                if expanded {
                    let r = row(card, 2);
                    text(ui, x + 16., r.center().y, self.presence.message, 14., c.sub);
                }
            }
            #[cfg(windows)]
            {
                let card = group(
                    ui,
                    width,
                    "UPDATES",
                    if self.updates.enabled() { 2 } else { 1 },
                );
                if self.updates.enabled() {
                    save |= switch(
                        ui,
                        row(card, 0),
                        "Automatically download updates",
                        &mut self.lib.auto_update,
                    );
                }
                let r = row(card, usize::from(self.updates.enabled()));
                let y = r.center().y;
                let label = format!(
                    "Cadence {}   ·   {}",
                    env!("CARGO_PKG_VERSION"),
                    self.updates.status()
                );
                clip(ui, x + 16., y, width - 200., &label, 14., c.fg);
                if let Some(action) = self.updates.action() {
                    if pill(
                        ui,
                        rect(r.right() - 166., y - 15., 150., 30.),
                        action,
                        "",
                        self.updates.ready(),
                    ) {
                        self.updates.activate(ui.ctx());
                    }
                }
            }
            if save {
                self.save_preferences()
            }
            let roots = self.lib.roots();
            let card = group(ui, width, "MUSIC FOLDERS", roots.len() + 1);
            let y = row(card, 0).center().y;
            text(
                ui,
                x + 16.,
                y,
                if self.scan.is_some() {
                    format!("Scanning… {}", self.scanned.len())
                } else {
                    format!("{} local tracks", self.view.songs.len())
                },
                14.,
                c.sub,
            );
            if pill(
                ui,
                rect(card.right() - 253., y - 15., 105., 30.),
                "Rescan",
                "repeat",
                false,
            ) && self.scan.is_none()
            {
                self.rescan()
            }
            if pill(
                ui,
                rect(card.right() - 138., y - 15., 122., 30.),
                "Add folder",
                "plus",
                true,
            ) {
                self.add(ui.ctx())
            }
            for (i, path) in roots.into_iter().enumerate() {
                let r = row(card, i + 1);
                let y = r.center().y;
                glyph(ui, pos2(x + 26., y), "folders", c.accent, 19.);
                let label = path.to_string_lossy();
                clip(ui, x + 46., y, width - 200., &label, 14., c.fg);
                ui.interact(
                    rect(x + 44., y - 16., width - 200., 32.),
                    ui.id().with(("folder", i)),
                    Sense::hover(),
                )
                .on_hover_text(label.as_ref());
                ui.push_id(i, |ui| {
                    if pill(
                        ui,
                        rect(card.right() - 136., y - 15., 76., 30.),
                        "View",
                        "",
                        false,
                    ) {
                        self.view.go(Page::Folder(path.clone()))
                    }
                    if i > 0 && icon(ui, card.right() - 32., y, "minus", "Remove folder", false) {
                        self.dialog = Some(Dialog::Remove(path))
                    }
                });
            }
        });
    }
}
