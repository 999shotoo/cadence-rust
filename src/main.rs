#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod lyrics;
mod mixer;
mod motion;
mod settings;
mod theme;
#[cfg(windows)]
mod updates;
use motion::*;
use theme::*;
mod library;
mod music;
mod paint;
mod panels;
mod queue;
#[cfg(test)]
mod tests;
use eframe::egui::*;
use library::*;
use music::*;
use paint::*;
use std::{
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};
#[derive(Clone)]
enum Dialog {
    Choose(Song),
    Name(Option<String>, Option<String>),
    Delete(String),
    Remove(PathBuf),
}
#[derive(Default)]
struct Animations {
    progress: Playhead,
    wheel: Wheel,
    page: PageFade,
    dialog: Transition,
    track: Transition,
    previous: Option<Song>,
    current: Option<Song>,
}
struct App {
    #[cfg(windows)]
    updates: updates::Updates,
    lyrics: lyrics::Lyrics,
    animations: Animations,
    filtering: Option<mpsc::Receiver<View>>,

    lib: Library,
    view: View,
    deck: Deck,
    covers: Covers,
    scan: Option<mpsc::Receiver<Scan>>,
    scanned: Vec<Song>,
    folder: Option<mpsc::Receiver<Option<PathBuf>>>,
    dialog: Option<Dialog>,
    name: String,
    toast: Option<(String, Instant)>,
    save_error: Option<String>,
    read_only: bool,
}
impl App {
    fn new() -> Self {
        let (lib, save_error) = match Library::read(&Library::file()) {
            Ok(lib) => (lib, None),
            Err(e) => (
                Library::default(),
                Some(format!(
                    "Library could not be read. Changes will not be saved. {e}"
                )),
            ),
        };
        let scan = Some(scan(lib.roots()));
        let mut app = Self::with_library(lib, save_error, scan);
        #[cfg(windows)]
        {
            app.updates = updates::Updates::new();
        }
        app
    }
    fn with_library(
        lib: Library,
        save_error: Option<String>,
        scan: Option<mpsc::Receiver<Scan>>,
    ) -> Self {
        let deck = Deck {
            volume: lib.volume,
            mixer: lib.mixer,
            ..Default::default()
        };
        Self {
            #[cfg(windows)]
            updates: Default::default(),
            lyrics: Default::default(),
            animations: Default::default(),
            filtering: None,
            read_only: save_error.is_some(),
            lib,
            view: View::default(),
            deck,
            covers: Covers::default(),
            scan,
            scanned: Vec::new(),
            folder: None,
            dialog: None,
            name: String::new(),
            toast: None,
            save_error,
        }
    }
    fn play_selection(&mut self, index: usize) {
        if let Some(song) = self.view.rows.get(index) {
            if self.lib.automatic_mix
                && (!self.view.search.trim().is_empty()
                    || matches!(self.view.page, Page::All | Page::Artist(_)))
            {
                self.deck.play_mix(song, &self.view.songs)
            } else {
                self.deck.play(&self.view.rows, index)
            }
        }
    }
    fn toggle_playback(&mut self) {
        if self.deck.song.is_none() && self.deck.queue.is_empty() {
            self.play_selection(0)
        } else {
            self.deck.toggle(&[])
        }
    }
    fn save(&mut self) {
        self.view.dirty = true;
        if !self.read_only {
            self.save_error = self
                .lib
                .save(&Library::file())
                .err()
                .map(|e| format!("Cannot save library: {e}"))
        }
    }
    fn rescan(&mut self) {
        self.scanned.clear();
        self.scan = Some(scan(self.lib.roots()))
    }
    fn notice(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now() + Duration::from_secs(4)))
    }
    fn add(&mut self, ctx: &Context) {
        if self.folder.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.folder = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title("Add a music folder")
                .pick_folder();
            let _ = tx.send(path);
            ctx.request_repaint();
        });
    }
    // Only one worker runs at a time. A newer input invalidates its result.
    fn update_results(&mut self, ctx: &Context) {
        if let Some(rx) = &self.filtering {
            match rx.try_recv() {
                Ok(result) => {
                    self.filtering = None;
                    if !self.view.dirty {
                        self.view.rows = result.rows;
                        self.view.groups = result.groups;
                        self.view.minutes = result.minutes;
                    }
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => {
                    self.filtering = None;
                    self.view.dirty = true;
                    self.notice("Could not update results");
                }
            }
        }
        if !self.view.dirty {
            return;
        }
        if (self.view.songs.len() < 512 || matches!(self.view.page, Page::Queue | Page::Settings))
            && self.view.search.trim().is_empty()
        {
            self.view.refresh(&self.lib);

            return;
        }
        let mut snapshot = View {
            songs: self.view.songs.clone(),
            page: self.view.page.clone(),
            search: self.view.search.clone(),
            sort: self.view.sort,
            reverse: self.view.reverse,
            ..Default::default()
        };
        let lib = if matches!(snapshot.page, Page::Favorites | Page::Playlist(_))
            && snapshot.search.trim().is_empty()
        {
            self.lib.clone()
        } else {
            Library::default()
        };
        let (tx, rx) = mpsc::channel();
        self.filtering = Some(rx);
        self.view.dirty = false;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            snapshot.refresh(&lib);
            let _ = tx.send(snapshot);
            ctx.request_repaint();
        });
    }
    fn tick(&mut self, ctx: &Context, minimized: bool) {
        if let Some(rx) = &self.folder {
            if let Ok(folder) = rx.try_recv() {
                self.folder = None;
                if let Some(path) = folder {
                    if self.lib.roots().iter().any(|r| path.starts_with(r)) {
                        self.notice("Folder already included")
                    } else {
                        self.lib.folders.push(path);
                        self.save();
                        self.rescan();
                        self.view.go(Page::Settings)
                    }
                }
            }
        }
        while let Some(rx) = &self.scan {
            match rx.try_recv() {
                Ok(Scan::Batch(s)) => {
                    self.scanned.extend(s);
                }
                Ok(Scan::Complete(n)) => {
                    // Publish one consistent library. Batches only update the progress label.
                    self.view.songs = std::sync::Arc::new(std::mem::take(&mut self.scanned));
                    self.view.dirty = true;
                    self.covers = Covers::default();
                    self.scan = None;
                    if n > 0 {
                        self.notice(format!("Skipped {n} inaccessible paths"))
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(_) => {
                    self.scan = None;
                    self.scanned.clear();
                    self.notice("Scanner stopped unexpectedly")
                }
            }
        }
        #[cfg(windows)]
        if self.updates.poll(ctx, self.lib.auto_update) {
            self.notice("Update ready. Restart from Settings to install.")
        }
        self.deck.advance_playback();
        if self.deck.playing() && !minimized {
            ctx.request_repaint()
        } else if self.scan.is_some() || self.deck.playing() {
            ctx.request_repaint_after(Duration::from_millis(125))
        }
        if !self.deck.error.is_empty() {
            let e = std::mem::take(&mut self.deck.error);
            self.notice(e)
        }
    }
    fn edit(&mut self, ctx: &Context) {
        let Some(mode) = self.dialog.clone() else {
            return;
        };
        let mut close = false;
        let t = self.animations.dialog.progress(ctx, 0.18);
        let dialog = Modal::new(Id::new("dialog"))
            .backdrop_color(Color32::from_black_alpha((100. * t) as u8))
            .frame(Frame::popup(&ctx.style()).inner_margin(18))
            .show(ctx, |ui| {
                let c = palette(ui);
                ui.set_opacity(t);
                ui.set_width(340.);
                ui.spacing_mut().item_spacing = vec2(10., 12.);
                ui.spacing_mut().button_padding = vec2(14., 9.);
                match mode {
                    Dialog::Choose(song) => {
                        ui.heading("Add to playlist");
                        ui.label(&song.title);
                        ScrollArea::vertical().max_height(260.).show(ui, |ui| {
                            for list in &mut self.lib.playlists {
                                let has = list.tracks.contains(&song.path);
                                if ui
                                    .selectable_label(
                                        has,
                                        format!("{}  {}", if has { "✓" } else { "+" }, list.name),
                                    )
                                    .clicked()
                                {
                                    if has {
                                        list.tracks.retain(|p| p != &song.path)
                                    } else {
                                        list.tracks.push(song.path.clone())
                                    }
                                    close = true;
                                }
                            }
                        });
                        if close {
                            self.save()
                        }
                        if ui.button("+  New playlist").clicked() {
                            self.name.clear();
                            self.dialog = Some(Dialog::Name(None, Some(song.path.clone())))
                        }
                    }
                    Dialog::Name(id, track) => {
                        ui.heading(if id.is_some() {
                            "Rename playlist"
                        } else {
                            "New playlist"
                        });
                        let edit = ui.add(
                            TextEdit::singleline(&mut self.name)
                                .desired_width(322.)
                                .hint_text("Playlist name")
                                .char_limit(60),
                        );
                        edit.request_focus();
                        let name = self.name.trim().to_owned();
                        let duplicate = self.lib.playlists.iter().any(|p| {
                            Some(&p.id) != id.as_ref()
                                && p.name.to_lowercase() == name.to_lowercase()
                        });
                        if duplicate {
                            ui.colored_label(c.accent, "That name is already in use.");
                        }
                        let valid = !name.is_empty() && !duplicate;
                        if ui
                            .add_enabled(
                                valid,
                                Button::new(RichText::new("Save playlist").color(c.bg))
                                    .fill(c.accent),
                            )
                            .clicked()
                            || valid && ui.input(|i| i.key_pressed(Key::Enter))
                        {
                            if let Some(id) = id {
                                if let Some(p) = self.lib.playlists.iter_mut().find(|p| p.id == id)
                                {
                                    p.name = name
                                }
                            } else {
                                let id = format!("{:032x}", fastrand::u128(..));
                                self.lib.playlists.push(Playlist {
                                    id: id.clone(),
                                    name,
                                    tracks: track.into_iter().collect(),
                                });
                                self.view.go(Page::Playlist(id))
                            }
                            self.save();
                            close = true;
                        }
                    }
                    Dialog::Delete(id) => {
                        ui.heading("Delete this playlist?");
                        ui.label("Your audio files will stay on disk.");
                        if ui.button("Delete playlist").clicked() {
                            self.lib.playlists.retain(|p| p.id != id);
                            self.view.go(Page::All);
                            self.view
                                .history
                                .retain(|p| *p != Page::Playlist(id.clone()));
                            self.save();
                            close = true
                        }
                    }
                    Dialog::Remove(path) => {
                        ui.heading("Remove folder from library?");
                        ui.label(path.to_string_lossy());
                        ui.label("This keeps all files on disk.");
                        if ui.button("Remove folder").clicked() {
                            self.lib.folders.retain(|p| p != &path);
                            self.save();
                            self.rescan();
                            close = true
                        }
                    }
                }
                if ui.button("Cancel").clicked() {
                    close = true
                }
            });
        if close || dialog.should_close() {
            self.dialog = None
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.render(ctx);
    }
}
impl App {
    fn render(&mut self, ctx: &Context) {
        // A minimized Windows viewport can still deliver frames at icon size.
        let minimized = ctx.input(|i| {
            i.viewport().minimized == Some(true)
                || i.screen_rect().width() < 400.
                || i.screen_rect().height() < 200.
        });
        self.tick(ctx, minimized);
        if minimized {
            return;
        }
        apply(ctx, self.lib.dark, self.lib.reduced_motion);
        self.animations
            .wheel
            .update(ctx, self.lib.reduced_motion || self.view.reset);
        let had_dialog = self.dialog.is_some();
        if self.dialog.is_none() && !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(Key::Space)) {
                self.toggle_playback()
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                self.deck.step(false, false)
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
                self.deck.step(true, false)
            }
        }
        CentralPanel::default()
            .frame(Frame::new().fill(ctx.style().visuals.panel_fill))
            .show(ctx, |ui| {
                let w = ui.max_rect().width();
                let h = ui.max_rect().height();
                self.top(ui, w);
                let first = paint_index(ui);
                let lyrics = self.lyrics.open;
                if !lyrics {
                    self.sidebar(ui, h);
                }
                let body = paint_index(ui);
                self.update_results(ctx);
                let screen = if lyrics {
                    Screen::Lyrics
                } else {
                    Screen::Library(self.view.page.clone())
                };
                let c = palette(ui);
                let waiting = self.filtering.is_some() && self.view.reset;

                if self.lyrics.open {
                    self.lyrics.draw(ui, w, h, &mut self.deck, &mut self.covers);
                } else if !waiting || !self.view.rows.is_empty() {
                    ui.scope(|ui| {
                        if waiting {
                            ui.disable();
                        }
                        self.body(ui, w, h)
                    });
                } else {
                    text(ui, 230., 194., "Updating library…", 15., c.sub);
                    ctx.request_repaint_after(Duration::from_millis(50));
                }

                self.animations.page.finish(ui, screen, first, body);
                self.transport(ui, w);
                if let Some((_, until)) = &self.toast {
                    if *until <= Instant::now() {
                        self.toast = None
                    } else {
                        ctx.request_repaint_after(until.saturating_duration_since(Instant::now()))
                    }
                }
                if let Some(msg) = self
                    .toast
                    .as_ref()
                    .map(|t| &t.0)
                    .or(self.save_error.as_ref())
                {
                    let r = rect(225., h - 48., w - 250., 34.);
                    fill(ui, r, 9, c.line);
                    clip(
                        ui,
                        r.left() + 12.,
                        r.center().y,
                        r.width() - 24.,
                        msg,
                        14.,
                        c.accent,
                    );
                }
            });
        if !had_dialog && self.dialog.is_some() {
            self.animations.dialog.restart(ctx)
        }
        self.edit(ctx);
    }
}
#[cfg(windows)]
fn style(cc: &eframe::CreationContext) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::{Graphics::Dwm::*, UI::Controls::MARGINS};
    if let Ok(handle) = cc.window_handle() {
        if let RawWindowHandle::Win32(raw) = handle.as_raw() {
            let hwnd = raw.hwnd.get() as _;
            let corners = DWMWCP_ROUND;
            let margins = MARGINS {
                cxLeftWidth: 1,
                cxRightWidth: 1,
                cyTopHeight: 1,
                cyBottomHeight: 1,
            };
            // The window handle belongs to this live eframe context. Older DWM versions
            // may ignore the corner hint.
            unsafe {
                DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE as _,
                    (&corners as *const i32).cast(),
                    std::mem::size_of_val(&corners) as u32,
                );
                DwmExtendFrameIntoClientArea(hwnd, &margins);
            }
        }
    }
}
fn main() -> eframe::Result {
    #[cfg(windows)]
    velopack::VelopackApp::build().run();
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1190., 780.])
            .with_min_inner_size([890., 610.])
            .with_decorations(false)
            .with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        "Cadence",
        opts,
        Box::new(|cc| {
            #[cfg(windows)]
            style(cc);
            install_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(Visuals::light());
            Ok(Box::new(App::new()))
        }),
    )
}
