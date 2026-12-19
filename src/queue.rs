use super::*;

enum Edit {
    Play(usize),
    Move(usize, usize),
    Remove(usize),
}

impl App {
    pub(super) fn queue_page(&mut self, ui: &mut Ui, w: f32, h: f32, reset: bool) {
        let c = palette(ui);
        let left = 227.;
        let right = w - 26.;
        let width = right - left;
        let first = self.deck.upcoming_start();
        let count = self.deck.upcoming().len();
        text(ui, left, 184., "Queue", 28., c.fg);
        text(ui, left, 213., format!("{count} up next"), 14., c.sub);
        if count > 0
            && pill(
                ui,
                rect(right - 126., 181., 126., 35.),
                "Clear queue",
                "",
                false,
            )
        {
            self.deck.clear_upcoming();
            return;
        }
        let mut top = 244.;
        if let Some(song) = &self.deck.song {
            let card = rect(left, 237., width, 70.);
            fill(ui, card, 9, blend(c.bg, c.accent, 0.10));
            self.covers.draw(ui, rect(left + 10., 247., 50., 50.), song);
            text(
                ui,
                left + 74.,
                259.,
                if self.deck.playing() {
                    "NOW PLAYING"
                } else {
                    "CURRENT TRACK"
                },
                12.,
                c.accent,
            );
            clip(
                ui,
                left + 74.,
                282.,
                width - 145.,
                &format!("{}   ·   {}", song.title, song.artist),
                16.,
                c.fg,
            );
            if hit(ui, rect(left, 237., width - 65., 70.), "queue-lyrics")
                .on_hover_text("Show lyrics")
                .clicked()
            {
                self.lyrics.open = true
            }
            let playing = self.deck.playing();
            if icon(
                ui,
                right - 33.,
                272.,
                if playing { "pause" } else { "play" },
                "Play / pause",
                false,
            ) {
                self.deck.toggle(&[])
            }
            top = 331.;
        }
        text(
            ui,
            left,
            top,
            if self.deck.mix {
                "UP NEXT   /   AUTOMATIC MIX"
            } else {
                "UP NEXT"
            },
            12.,
            c.sub,
        );
        fill(ui, rect(left, top + 17., width, 1.), 0, c.line);
        if count == 0 {
            text(
                ui,
                left,
                top + 53.,
                "Use the queue icon beside a track, or right-click it to play next.",
                15.,
                c.sub,
            );
            return;
        }
        let mut list = area(ui, rect(left, top + 19., width, h - top - 31.), "queue");
        let mut scroll = ScrollArea::vertical().id_salt("queue-scroll");
        if reset {
            scroll = scroll.vertical_scroll_offset(0.)
        }
        let mut edit = None;
        scroll.show_rows(&mut list, 55., count, |ui, range| {
            for i in range {
                let index = first + i;
                let entry = &self.deck.queue[index];
                let track = &entry.song;
                let (_, r) = ui.allocate_space(vec2(width - 12., 55.));
                let y = r.center().y;
                let row = hit(
                    ui,
                    rect(left, r.top(), width - 131., 55.),
                    ("queue-item", index),
                )
                .on_hover_text("Play now");
                let hover = highlight(ui, &row);
                fill(ui, r, 7, c.panel.gamma_multiply(hover));
                if row.clicked() {
                    edit = Some(Edit::Play(index))
                }
                if row.hovered() {
                    glyph(ui, pos2(left + 18., y), "play", c.accent, 18.)
                } else {
                    text(ui, left + 6., y, i + 1, 13., c.sub)
                }
                self.covers
                    .draw(ui, rect(left + 46., y - 20., 40., 40.), track);
                clip(
                    ui,
                    left + 100.,
                    y - 10.,
                    width - 362.,
                    &track.title,
                    15.,
                    c.fg,
                );
                clip(
                    ui,
                    left + 100.,
                    y + 11.,
                    width - 362.,
                    &track.artist,
                    13.,
                    c.sub,
                );
                if entry.requested() {
                    text(ui, right - 250., y, "Queued", 13., c.accent)
                }
                text(ui, right - 182., y, clock(track.seconds), 13., c.sub);
                ui.push_id(index, |ui| {
                    if i > 0 && icon(ui, right - 108., y, "up", "Move up", false) {
                        edit = Some(Edit::Move(index, index - 1))
                    }
                    if i + 1 < count && icon(ui, right - 72., y, "down", "Move down", false) {
                        edit = Some(Edit::Move(index, index + 1))
                    }
                    if icon(ui, right - 36., y, "close", "Remove from queue", false) {
                        edit = Some(Edit::Remove(index))
                    }
                });
            }
        });
        match edit {
            Some(Edit::Play(index)) => self.deck.start(index),
            Some(Edit::Move(a, b)) => self.deck.queue.swap(a, b),
            Some(Edit::Remove(index)) => {
                self.deck.queue.remove(index);
            }
            None => {}
        }
    }
}
