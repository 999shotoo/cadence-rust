use super::*;
fn track_count(n: usize) -> String {
    if n == 1 {
        "1 track".into()
    } else {
        format!("{n} tracks")
    }
}
fn nav(ui: &mut Ui, y: f32, title: &str, key: &str, on: bool) -> Response {
    let colors = palette(ui);
    let r = rect(12., y, 177., 36.);
    let res = hit(ui, r, ("nav", title, key));
    let t = ease(ui, res.id, on, 0.18);
    let hover = ease(ui, res.id.with("hover"), res.hovered(), 0.14);
    fill(ui, r, 7, colors.panel.gamma_multiply(hover * 0.8));
    fill(ui, r, 7, colors.accent.gamma_multiply(t * 0.14));
    fill(
        ui,
        rect(12., y + 8., 3., 20.),
        2,
        colors.accent.gamma_multiply(t),
    );
    let c = blend(colors.sub, colors.accent, t);
    glyph(ui, pos2(35., y + 19.), key, c, 20.);
    clip(ui, 56., y + 19., 126., title, 15., c);
    res
}
pub(super) fn slider(ui: &mut Ui, r: Rect, id: &str, v: f32) -> (Option<f32>, bool) {
    let colors = palette(ui);
    let res = ui.interact(r, Id::new(id), Sense::click_and_drag());
    let value = res
        .interact_pointer_pos()
        .filter(|_| res.dragged() || res.clicked())
        .map(|p| ((p.x - r.left()) / r.width()).clamp(0., 1.));
    let hover = ease(
        ui,
        res.id.with("hover"),
        res.hovered() || res.dragged(),
        0.14,
    );
    let y = r.center().y;
    let len = r.width() * value.unwrap_or(v).clamp(0., 1.);
    fill(ui, rect(r.left(), y - 2., r.width(), 4.), 2, colors.line);
    fill(ui, rect(r.left(), y - 2., len, 4.), 2, colors.accent);
    ui.painter().circle_filled(
        pos2(r.left() + len, y),
        5.,
        blend(colors.accent, colors.fg, hover * 0.22),
    );
    (value, res.drag_stopped() || res.clicked())
}
impl App {
    pub(super) fn top(&mut self, ui: &mut Ui, w: f32) {
        use ViewportCommand::*;
        let colors = palette(ui);
        let h = ui.max_rect().height();
        fill(ui, rect(0., 0., w, 63.), 0, colors.side);
        let max = !ui.input(|i| i.viewport().maximized.unwrap_or(false));
        let drag = ui.interact(
            rect(4., 4., w - 230., 54.),
            Id::new("title"),
            Sense::click_and_drag(),
        );
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(StartDrag)
        }
        if drag.double_clicked() {
            ui.ctx().send_viewport_cmd(Maximized(max))
        }
        glyph(ui, pos2(34., 31.), "logo", colors.accent, 27.);
        text(ui, 56., 30., "Cadence", 23., colors.fg);
        if icon(ui, 224., 31., "back", "Back", false) {
            if self.lyrics.open {
                self.lyrics.open = false
            } else {
                self.view.back()
            }
        }
        let focused = ui.memory(|m| m.has_focus(Id::new("search")));
        let focus = ease(ui, Id::new("focus"), focused, 0.18);
        let sw = (w - 548.).min(440.);
        fill(ui, rect(253., 12., sw, 38.), 9, colors.panel);
        ui.painter().rect_stroke(
            rect(253., 12., sw, 38.),
            9,
            Stroke::new(1. + focus, blend(colors.line, colors.accent, focus)),
            StrokeKind::Inside,
        );
        glyph(ui, pos2(275., 31.), "search", colors.sub, 18.);
        let input = ui.put(
            rect(293., 18., sw - 76., 26.),
            TextEdit::singleline(&mut self.view.search)
                .id(Id::new("search"))
                .font(FontId::proportional(15.))
                .frame(false)
                .hint_text(
                    RichText::new(if w < 960. {
                        "Search music"
                    } else {
                        "Search tracks, artists or albums"
                    })
                    .color(colors.sub),
                )
                .text_color(colors.fg)
                .desired_width(sw - 76.),
        );
        if ui.input(|i| i.modifiers.command && i.key_pressed(Key::F)) {
            input.request_focus()
        }
        if input.changed() {
            self.lyrics.open = false;
            self.view.invalidate()
        }
        if self.lyrics.open && self.dialog.is_none() && ui.input(|i| i.key_pressed(Key::Escape)) {
            self.lyrics.open = false;
        } else if self.dialog.is_none()
            && !self.view.search.is_empty()
            && (icon(ui, sw + 232., 31., "close", "Clear", false)
                || ui.input(|i| i.key_pressed(Key::Escape)))
        {
            self.view.search.clear();
            self.view.invalidate()
        }
        if icon(
            ui,
            w - 204.,
            31.,
            "motion",
            if self.lib.reduced_motion {
                "Enable motion"
            } else {
                "Reduce motion"
            },
            self.lib.reduced_motion,
        ) {
            self.lib.reduced_motion = !self.lib.reduced_motion;
            self.save_preferences();
        }
        if icon(
            ui,
            w - 165.,
            31.,
            "theme",
            if self.lib.dark {
                "Switch to light mode"
            } else {
                "Switch to dark mode"
            },
            false,
        ) {
            self.lib.dark = !self.lib.dark;
            self.save_preferences();
        }
        fill(ui, rect(w - 135., 20., 1., 22.), 0, colors.line);
        for (offset, key, label, cmd) in [
            (104., "minus", "Minimize", Minimized(true)),
            (65., "max", "Maximize / restore", Maximized(max)),
            (26., "close", "Close", Close),
        ] {
            if icon(ui, w - offset, 31., key, label, false) {
                ui.ctx().send_viewport_cmd(cmd)
            }
        }
        if max {
            use CursorIcon::*;
            use ResizeDirection::*;
            for (r, d, c) in [
                (rect(0., 0., w, 4.), North, ResizeVertical),
                (rect(0., h - 4., w, 4.), South, ResizeVertical),
                (rect(0., 0., 4., h), West, ResizeHorizontal),
                (rect(w - 4., 0., 4., h), East, ResizeHorizontal),
                (rect(0., 0., 9., 9.), NorthWest, ResizeNwSe),
                (rect(w - 9., 0., 9., 9.), NorthEast, ResizeNeSw),
                (rect(0., h - 9., 9., 9.), SouthWest, ResizeNeSw),
                (rect(w - 9., h - 9., 9., 9.), SouthEast, ResizeNwSe),
            ] {
                if ui
                    .interact(r, Id::new(format!("resize{d:?}")), Sense::drag())
                    .on_hover_cursor(c)
                    .drag_started()
                {
                    ui.ctx().send_viewport_cmd(BeginResize(d))
                }
            }
        }
    }
    pub(super) fn sidebar(&mut self, ui: &mut Ui, h: f32) {
        let colors = palette(ui);
        fill(ui, rect(0., 148., 201., h - 148.), 0, colors.side);
        fill(ui, rect(200., 148., 1., h - 148.), 0, colors.line);
        let target = match self.view.page {
            Page::All => 0,
            Page::Albums | Page::Album(_) => 1,
            Page::Artists | Page::Artist(_) => 2,
            Page::Favorites => 3,

            _ => -1,
        };
        text(ui, 25., 174., "LIBRARY", 12., colors.sub);
        for (i, (page, key)) in [
            (Page::All, "songs"),
            (Page::Albums, "albums"),
            (Page::Artists, "artists"),
            (Page::Favorites, "heart"),
        ]
        .into_iter()
        .enumerate()
        {
            if nav(
                ui,
                191. + 36. * i as f32,
                &page.title(&self.lib),
                key,
                target == i as i32 && self.view.search.is_empty(),
            )
            .clicked()
            {
                self.view.go(page)
            }
        }
        fill(ui, rect(23., 348., 154., 1.), 0, colors.line);
        text(ui, 25., 373., "PLAYLISTS", 12., colors.sub);
        let mut new = icon(ui, 165., 373., "plus", "Create playlist", false);
        let mut child = area(ui, rect(0., 396., 200., h - 498.), "lists");
        ScrollArea::vertical().show(&mut child, |ui| {
            if self.lib.playlists.is_empty() {
                new |= nav(ui, 396., "New playlist", "plus", false).clicked()
            }
            for p in &self.lib.playlists {
                let (_, r) = ui.allocate_space(vec2(184., 42.));
                let page = Page::Playlist(p.id.clone());
                let item = nav(
                    ui,
                    r.top(),
                    &p.name,
                    "list",
                    page == self.view.page && self.view.search.is_empty(),
                );
                item.context_menu(|ui| {
                    if menu_item(ui, "edit", "Rename playlist") {
                        self.name = p.name.clone();
                        self.dialog = Some(Dialog::Name(Some(p.id.clone()), None));
                    }
                    if menu_item(ui, "minus", "Delete playlist") {
                        self.dialog = Some(Dialog::Delete(p.id.clone()));
                    }
                });
                if item.clicked() {
                    self.view.go(page)
                }
            }
        });
        if new {
            self.name.clear();
            self.dialog = Some(Dialog::Name(None, None))
        }
        fill(ui, rect(22., h - 96., 156., 1.), 0, colors.line);
        if nav(
            ui,
            h - 87.,
            "Settings",
            "settings",
            self.view.page == Page::Settings && self.view.search.is_empty(),
        )
        .clicked()
        {
            self.view.go(Page::Settings)
        }
        #[cfg(windows)]
        if self.updates.ready() {
            ui.painter()
                .circle_filled(pos2(169., h - 69.), 4., colors.accent);
        }
        ui.painter()
            .circle_filled(pos2(29., h - 26.), 4., Color32::from_rgb(108, 151, 108));
        let state = if self.scan.is_some() {
            format!("Scanning… {}", self.scanned.len())
        } else {
            if self.view.songs.len() == 1 {
                "1 local track".into()
            } else {
                format!("{} local tracks", self.view.songs.len())
            }
        };
        text(ui, 43., h - 26., state, 14., colors.sub);
    }
    pub(super) fn body(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let colors = palette(ui);
        let x = 227.;
        let width = w - x - 26.;
        let query = !self.view.search.trim().is_empty();
        let reset = self.filtering.is_none() && std::mem::take(&mut self.view.reset);
        let title = if query {
            "Search results".into()
        } else {
            self.view.page.title(&self.lib)
        };
        if !query && self.view.page == Page::Queue {
            self.queue_page(ui, w, h, reset);
            return;
        }
        if !query && self.view.page == Page::Settings {
            self.settings_page(ui, w, h, reset);
            return;
        }
        ui.interact(
            rect(201., 148., w - 201., h - 148.),
            ui.id().with("library-background"),
            Sense::click(),
        )
        .context_menu(|ui| {
            if menu_item(ui, "plus", "New playlist") {
                self.name.clear();
                self.dialog = Some(Dialog::Name(None, None));
            }
            if menu_item(ui, "queue", "Open queue") {
                self.view.go(Page::Queue);
            }
            menu_rule(ui);
            if menu_item(ui, "settings", "Settings") {
                self.view.go(Page::Settings);
            }
        });
        let n = self.view.rows.len();
        let mins = self.view.minutes;
        let playlist = !query && matches!(self.view.page, Page::Playlist(_));
        let tx = w - 253.;
        let available = tx - x - if playlist { 96. } else { 18. };
        clip(ui, x, 184., available, &title, 28., colors.fg);
        text(
            ui,
            x,
            213.,
            if mins >= 60 {
                format!(
                    "{}   ·   {} hr {} min",
                    track_count(n),
                    mins / 60,
                    mins % 60
                )
            } else {
                format!("{}   ·   {} min", track_count(n), mins)
            },
            14.,
            colors.sub,
        );
        for (dx, label, key, shuffle) in [
            (0., "Play all", "play", false),
            (119., "Shuffle", "shuffle", true),
        ] {
            if pill(ui, rect(tx + dx, 181., 108., 35.), label, key, !shuffle) && n > 0 {
                self.deck.shuffle = shuffle;
                self.deck.play(
                    &self.view.rows,
                    if shuffle { fastrand::usize(..n) } else { 0 },
                )
            }
        }
        if !query && let Page::Playlist(id) = &self.view.page {
            if icon(ui, tx - 64., 198., "more", "Rename playlist", false) {
                self.name = title;
                self.dialog = Some(Dialog::Name(Some(id.clone()), None))
            }
            if icon(ui, tx - 27., 198., "close", "Delete playlist", false) {
                self.dialog = Some(Dialog::Delete(id.clone()))
            }
        }
        if n == 0 {
            text(
                ui,
                x,
                272.,
                if query {
                    "No matching tracks"
                } else if self.scan.is_some() {
                    "Scanning music..."
                } else if matches!(self.view.page, Page::Playlist(_)) {
                    "Use + next to a track to add it here."
                } else {
                    "No tracks here yet."
                },
                17.,
                colors.sub,
            );
            return;
        }
        let mut scroll = ScrollArea::vertical().id_salt("library-scroll");
        if reset {
            scroll = scroll.vertical_scroll_offset(0.)
        }
        if !self.view.groups.is_empty() {
            let mut child = area(ui, rect(x, 237., width, h - 249.), "groups");
            if self.view.page == Page::Albums {
                let cols = ((width - 12.) / 155.).floor().max(1.) as usize;
                let stride = (width - 12.) / cols as f32;
                let size = stride - 16.;
                let height = size + 61.;
                scroll.show_rows(
                    &mut child,
                    height,
                    self.view.groups.len().div_ceil(cols),
                    |ui, range| {
                        for i in range {
                            let (_, r) = ui.allocate_space(vec2(width - 12., height));
                            for j in 0..cols {
                                let index = i * cols + j;
                                let Some((name, (count, song))) = self.view.groups.get(index)
                                else {
                                    break;
                                };
                                let left = x + j as f32 * stride;
                                let card = rect(left, r.top() + 5., size, size + 45.);
                                let h = hit(ui, card, ("album", index));
                                let hover = highlight(ui, &h);
                                let y = card.top();
                                let art = rect(left, y, size, size);
                                fill(ui, art.translate(vec2(0., 3.)), 7, colors.line);
                                self.covers.draw(ui, art, song);
                                fill(ui, art, 6, colors.bg.gamma_multiply(hover * 0.20));
                                clip(ui, left, y + size + 16., size, name, 15., colors.fg);
                                text(
                                    ui,
                                    left,
                                    y + size + 36.,
                                    track_count(*count),
                                    13.,
                                    colors.sub,
                                );
                                if h.clicked() {
                                    self.view.go(Page::Album(name.clone()));
                                    return;
                                }
                            }
                        }
                    },
                );
                return;
            }
            scroll.show_rows(&mut child, 68., self.view.groups.len(), |ui, range| {
                for i in range {
                    let (key, (count, song)) = self.view.groups[i].clone();
                    let (_, r) = ui.allocate_space(vec2(width - 11., 68.));
                    let row = hit(ui, r, ("group", i));
                    if row.hovered() {
                        fill(ui, r, 9, colors.panel)
                    }
                    self.covers
                        .draw(ui, rect(x + 8., r.top() + 9., 50., 50.), &song);
                    clip(
                        ui,
                        x + 73.,
                        r.center().y - 10.,
                        width - 100.,
                        &key,
                        17.,
                        colors.fg,
                    );
                    text(
                        ui,
                        x + 73.,
                        r.center().y + 12.,
                        track_count(count),
                        14.,
                        colors.sub,
                    );
                    if row.clicked() {
                        self.view.go(if self.view.page == Page::Artists {
                            Page::Artist(key)
                        } else {
                            Page::Album(key)
                        })
                    }
                }
            });
            return;
        }
        let end = x + width - 12.;
        let col = x + 87.;
        let artist = col + (width - 288.) * 0.42;
        let album = col + (width - 288.) * 0.72;
        let time = end - 171.;
        text(ui, x + 12., 246., "#", 13., colors.sub);
        for (i, (left, label)) in [
            (col, "TITLE"),
            (artist, "ARTIST"),
            (album, "ALBUM"),
            (time, "TIME"),
        ]
        .into_iter()
        .enumerate()
        {
            let active = self.view.sort == i + 1;
            text(
                ui,
                left,
                246.,
                label,
                12.,
                if active { colors.accent } else { colors.sub },
            );
            if hit(ui, rect(left, 230., 54., 32.), label).clicked() {
                self.view.reverse = active && !self.view.reverse;
                self.view.sort = i + 1;
                self.view.invalidate()
            }
        }
        fill(ui, rect(x, 263., width, 1.), 0, colors.line);
        let mut child = area(ui, rect(x, 266., width, h - 277.), "tracks");
        scroll.show_rows(&mut child, 49., n, |ui, range| {
            for i in range {
                let s = self.view.rows[i].clone();
                let (_, r) = ui.allocate_space(vec2(width - 12., 49.));
                let y = r.center().y;
                let active = self.deck.song.as_ref().is_some_and(|a| a.path == s.path);
                let row = hit(
                    ui,
                    rect(x, r.top(), width - 126., 49.),
                    ("song", &s.path, i),
                )
                .on_hover_text(&s.path);
                fill(
                    ui,
                    rect(x, r.bottom() - 1., width - 12., 1.),
                    0,
                    blend(colors.bg, colors.line, 0.52),
                );
                let hover = ease(ui, row.id.with("hover"), row.hovered(), 0.14);
                if active || hover > 0. {
                    fill(
                        ui,
                        r,
                        9,
                        if active {
                            blend(colors.bg, colors.accent, 0.12)
                        } else {
                            colors.panel.gamma_multiply(hover)
                        },
                    );
                    glyph(
                        ui,
                        pos2(x + 17., y),
                        if active && self.deck.playing() {
                            "logo"
                        } else {
                            "play"
                        },
                        colors.accent,
                        16.,
                    )
                } else {
                    ui.painter().text(
                        pos2(x + 29., y),
                        Align2::RIGHT_CENTER,
                        (i + 1).to_string(),
                        FontId::proportional(13.),
                        colors.sub,
                    );
                }
                let liked = self.lib.favorites.contains(&s.path);
                let mut toggle_favorite = false;
                let mut remove = false;
                let mut play = false;
                row.context_menu(|ui| {
                    play = if active && self.deck.playing() {
                        menu_item(ui, "pause", "Pause")
                    } else {
                        menu_item(ui, "play", "Play")
                    };
                    if menu_item(ui, "next", "Play next") {
                        self.deck.enqueue(s.clone(), true);
                        self.notice("Playing next");
                    }
                    if menu_item(ui, "queue", "Add to queue") {
                        self.deck.enqueue(s.clone(), false);
                        self.notice("Added to queue");
                    }
                    menu_rule(ui);
                    toggle_favorite = if liked {
                        menu_item(ui, "liked", "Remove from favorites")
                    } else {
                        menu_item(ui, "heart", "Add to favorites")
                    };
                    if menu_item(ui, "list", "Add to playlist") {
                        self.dialog = Some(Dialog::Choose(s.clone()));
                    }
                    if playlist {
                        remove = menu_item(ui, "minus", "Remove from playlist");
                    }
                });
                if play || row.clicked() {
                    if active {
                        self.deck.toggle(&self.view.rows)
                    } else {
                        self.play_selection(i)
                    }
                }
                self.covers.draw(ui, rect(x + 42., y - 19., 38., 38.), &s);
                clip(
                    ui,
                    col,
                    y,
                    artist - col - 13.,
                    &s.title,
                    15.,
                    if active { colors.accent } else { colors.fg },
                );
                clip(
                    ui,
                    artist,
                    y,
                    album - artist - 12.,
                    &s.artist,
                    14.,
                    colors.sub,
                );
                clip(ui, album, y, time - album - 10., &s.album, 14., colors.sub);
                text(ui, time, y, clock(s.seconds), 14., colors.sub);
                ui.push_id(i, |ui| {
                    if icon(ui, end - 99., y, "queue", "Add to queue", false) {
                        self.deck.enqueue(s.clone(), false);
                        self.notice("Added to queue");
                    }
                    if icon(
                        ui,
                        end - 65.,
                        y,
                        if liked { "liked" } else { "heart" },
                        "Favorite",
                        liked,
                    ) || toggle_favorite
                    {
                        if liked {
                            self.lib.favorites.remove(&s.path);
                        } else {
                            self.lib.favorites.insert(s.path.clone());
                        }
                        self.save()
                    }
                    if !query && let Page::Playlist(id) = &self.view.page {
                        if (icon(ui, end - 25., y, "minus", "Remove from playlist", false)
                            || remove)
                            && let Some(p) = self.lib.playlists.iter_mut().find(|p| p.id == *id)
                        {
                            p.tracks.retain(|t| t != &s.path);
                            self.save()
                        }
                    } else if icon(ui, end - 25., y, "plus", "Add to playlist", false) {
                        self.dialog = Some(Dialog::Choose(s))
                    }
                });
            }
        });
    }
    pub(super) fn transport(&mut self, ui: &mut Ui, w: f32) {
        let colors = palette(ui);
        let mid = 100.;
        let y = 105.;
        let cy = y;
        let mut mesh = Mesh::default();
        let r = rect(0., 63., w, 85.);
        for (p, c) in [
            (r.left_top(), colors.panel),
            (r.right_top(), colors.panel),
            (r.left_bottom(), colors.side),
            (r.right_bottom(), colors.side),
        ] {
            mesh.colored_vertex(p, c);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 2, 3);
        ui.painter().add(mesh);
        for y in [63., 147.] {
            fill(ui, rect(0., y, w, 1.), 0, colors.line);
        }
        let queue_active =
            self.view.page == Page::Queue && self.view.search.is_empty() && !self.lyrics.open;
        if icon(ui, w - 244., cy, "list", "Queue", queue_active) {
            self.lyrics.open = false;
            if queue_active {
                self.view.back()
            } else {
                self.view.go(Page::Queue)
            }
        }
        let lcd = rect(244., 72., w - 515., 66.);
        if self.deck.song.is_some() {
            let card = hit(ui, lcd, "lyrics-card").on_hover_text(if self.lyrics.open {
                "Return to library"
            } else {
                "Show lyrics"
            });
            if card.clicked()
                && card
                    .interact_pointer_pos()
                    .is_some_and(|p| !rect(365., 105., lcd.right() - 427., 24.).contains(p))
            {
                self.lyrics.open = !self.lyrics.open;
            }
        }
        fill(ui, lcd, 9, colors.bg);
        ui.painter().rect_stroke(
            lcd,
            9,
            Stroke::new(
                1.0f32,
                if self.lyrics.open {
                    colors.accent
                } else {
                    colors.line
                },
            ),
            StrokeKind::Inside,
        );
        let a = &mut self.animations;
        if a.current.as_ref().map(|s| &s.path) != self.deck.song.as_ref().map(|s| &s.path) {
            a.previous = a.current.take();
            a.current = self.deck.song.clone();
            a.track.restart(ui.ctx());
        }
        let t = a.track.progress(ui.ctx(), 0.32);
        let cover = rect(251., 79., 52., 52.);
        if t >= 1. {
            a.previous = None
        }
        if let Some(old) = &a.previous {
            self.covers.draw(ui, cover, old);
        }
        if let Some(s) = &a.current {
            ui.scope(|ui| {
                ui.set_opacity(t);
                self.covers.draw(ui, cover, s);
                let x = 317.;
                let width = lcd.right() - x - 12.;
                clip(ui, x, 88., width * 0.56, &s.title, 16., colors.fg);
                clip(
                    ui,
                    x + width * 0.58,
                    88.,
                    width * 0.42,
                    &s.artist,
                    14.,
                    colors.sub,
                );
            });
        } else {
            sleeve(ui, cover, "Cadence");
            text(ui, 318., 88., "Nothing playing", 15., colors.sub);
        }
        if icon(ui, 211., cy, "shuffle", "Shuffle", self.deck.shuffle) {
            self.deck.toggle_shuffle()
        }
        if icon(ui, mid - 51., cy, "prev", "Previous", false) {
            self.deck.step(true, false)
        }
        let h =
            hit(ui, rect(mid - 23., cy - 23., 46., 46.), "toggle").on_hover_text("Play / pause");
        let hover = highlight(ui, &h);
        let center = pos2(mid, cy);
        ui.painter()
            .circle_filled(center + vec2(0., 2.), 23., colors.line);
        ui.painter()
            .circle_filled(center, 23., blend(colors.accent, colors.fg, hover * 0.14));
        let playing = ease(ui, h.id.with("playing"), self.deck.playing(), 0.16);
        glyph(
            ui,
            center,
            "play",
            colors.panel.gamma_multiply(1. - playing),
            23.,
        );
        glyph(
            ui,
            center,
            "pause",
            colors.panel.gamma_multiply(playing),
            23.,
        );
        let toggle = h.clicked();
        if icon(ui, mid + 51., cy, "next", "Next", false) {
            self.deck.step(false, false)
        }
        if icon(
            ui,
            w - 205.,
            cy,
            "repeat",
            "Repeat off / all / one",
            self.deck.repeat != 0,
        ) {
            self.deck.repeat = (self.deck.repeat + 1) % 3
        }
        if self.deck.repeat == 2 {
            text(ui, w - 193., cy - 9., "1", 10., colors.accent)
        }
        if toggle {
            self.toggle_playback()
        }
        let total = self.deck.duration;
        let actual = self.deck.time();
        let elapsed = self
            .animations
            .progress
            .sample(ui, actual, self.deck.playing(), t < 1.)
            .min(total);
        text(ui, 318., 117., clock(elapsed), 12., colors.sub);
        text(ui, lcd.right() - 49., 117., clock(total), 12., colors.sub);
        if let (Some(v), _) = slider(
            ui,
            rect(365., 105., lcd.right() - 427., 24.),
            "seek",
            elapsed / total.max(0.01),
        ) && total > 0.
        {
            self.deck.seek(v * total)
        }
        if icon(
            ui,
            w - 158.,
            y,
            if self.deck.muted { "mute" } else { "volume" },
            "Mute",
            false,
        ) {
            self.deck.muted = !self.deck.muted;
            self.deck.gain()
        }
        let (vol, save) = slider(
            ui,
            rect(w - 133., y - 12., 105., 24.),
            "volume",
            if self.deck.muted {
                0.
            } else {
                self.deck.volume
            },
        );
        if let Some(v) = vol {
            self.deck.volume = v;
            self.deck.muted = false;
            self.deck.gain()
        }
        if save {
            self.lib.volume = self.deck.volume;
            self.save()
        }
    }
}
