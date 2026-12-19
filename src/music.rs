use crate::mixer::{Command, Envelope, Fade, MixerSettings};
use lofty::{
    file::{AudioFile, TaggedFileExt},
    prelude::Accessor,
    probe::Probe,
};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs::File,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    time::Duration,
};
#[derive(serde::Serialize, Deserialize)]
pub struct Track {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub seconds: f32,
    pub key: String,
    pub cover: bool,
}
pub type Song = Arc<Track>;
pub fn music_dir() -> PathBuf {
    std::env::var_os("CADENCE_MUSIC")
        .map(PathBuf::from)
        .or_else(dirs::audio_dir)
        .or_else(|| dirs::home_dir().map(|d| d.join("Music")))
        .unwrap_or_default()
}
fn read(path: &Path) -> Song {
    let mut title = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut artist = String::new();
    let mut genre = String::new();
    let mut album = String::new();
    let mut seconds = 0.;
    let mut cover = false;
    if let Ok(file) = Probe::open(path).and_then(|p| p.read()) {
        seconds = file.properties().duration().as_secs_f32();
        if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
            if let Some(t) = tag.title().filter(|s| !s.trim().is_empty()) {
                title = t.into_owned()
            }
            artist = tag.artist().unwrap_or_default().into_owned();
            album = tag.album().unwrap_or_default().into_owned();
            genre = tag.genre().unwrap_or_default().trim().to_lowercase();
            cover = !tag.pictures().is_empty();
        }
    }
    if artist.is_empty() {
        if let Some((a, t)) = title.split_once(" - ") {
            artist = a.to_string();
            title = t.to_owned()
        } else {
            artist = "Unknown artist".into()
        }
    }
    if album.is_empty() {
        album = path
            .parent()
            .and_then(|p| p.file_name())
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
    let key = format!("{title} {artist} {album}").to_lowercase();
    Arc::new(Track {
        path: path.to_string_lossy().into_owned(),
        title,
        artist,
        album,
        genre,
        seconds,
        key,
        cover,
    })
}
#[derive(serde::Serialize, Deserialize)]
struct Entry {
    len: u64,
    modified: std::time::SystemTime,
    track: Song,
}
type Cache = std::collections::HashMap<PathBuf, Entry>;

fn cached_track(path: &Path, old: &mut Cache, updated: &mut Cache) -> Song {
    let Ok(meta) = path.metadata() else {
        return read(path);
    };
    let Ok(modified) = meta.modified() else {
        return read(path);
    };
    let len = meta.len();
    let track = old
        .remove(path)
        .filter(|e| e.modified == modified && e.len == len && Path::new(&e.track.path) == path)
        .map(|e| e.track)
        .unwrap_or_else(|| read(path));
    updated.insert(
        path.to_owned(),
        Entry {
            len,
            modified,
            track: track.clone(),
        },
    );
    track
}

pub enum Scan {
    Batch(Vec<Song>),
    Complete(usize),
}
pub fn scan(roots: Vec<PathBuf>) -> mpsc::Receiver<Scan> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut seen = HashSet::new();
        let cache_dir = std::env::var_os("CADENCE_DATA")
            .map(PathBuf::from)
            .or_else(|| dirs::cache_dir().map(|p| p.join("CadenceRust")));
        let mut old: Cache = cache_dir
            .as_ref()
            .and_then(|p| std::fs::read(p.join("metadata-v2.json")).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let mut updated = Cache::new();
        let mut batch = Vec::new();
        let mut errors = 0;
        let roots_count = roots.len();
        for root in roots {
            for entry in walkdir::WalkDir::new(root).follow_links(false) {
                let Ok(entry) = entry else {
                    errors += 1;
                    continue;
                };
                if !entry.file_type().is_file() {
                    continue;
                }
                let path = entry.path();
                let ext = path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_ascii_lowercase();
                if !matches!(
                    ext.as_str(),
                    "mp3" | "flac" | "ogg" | "wav" | "m4a" | "aiff" | "aif" | "oga"
                ) {
                    continue;
                }
                let canonical = if roots_count == 1 {
                    path.to_owned()
                } else {
                    path.canonicalize().unwrap_or_else(|_| path.to_owned())
                };
                if !seen.insert(canonical) {
                    continue;
                }
                batch.push(cached_track(path, &mut old, &mut updated));
                if batch.len() >= 96 || seen.len() == 12 {
                    if tx.send(Scan::Batch(std::mem::take(&mut batch))).is_err() {
                        return;
                    }
                }
            }
        }
        if tx.send(Scan::Batch(batch)).is_err() {
            return;
        }
        if let Some(dir) = cache_dir {
            if let Ok(bytes) = serde_json::to_vec(&updated) {
                let _ = std::fs::create_dir_all(&dir);
                let temp = dir.join(format!("metadata-{}.tmp", fastrand::u64(..)));
                if std::fs::write(&temp, bytes).is_ok() {
                    let _ = std::fs::rename(temp, dir.join("metadata-v2.json"));
                }
            }
        }
        let _ = tx.send(Scan::Complete(errors));
    });
    rx
}
pub fn artwork(track: &Track) -> Option<eframe::egui::ColorImage> {
    if !track.cover {
        return None;
    }
    let file = Probe::open(&track.path).ok()?.read().ok()?;
    let data = file
        .primary_tag()
        .or_else(|| file.first_tag())?
        .pictures()
        .first()?
        .data();
    let image = image::load_from_memory(data)
        .ok()?
        .resize_to_fill(320, 320, image::imageops::FilterType::Triangle)
        .to_rgba8();
    Some(eframe::egui::ColorImage::from_rgba_unmultiplied(
        [320, 320],
        &image,
    ))
}
#[derive(Clone)]
pub struct QueueItem {
    pub song: Song,
    // Explicit requests have no library rank and keep their place during shuffle.
    rank: Option<usize>,
}
impl QueueItem {
    pub fn requested(&self) -> bool {
        self.rank.is_none()
    }
}
#[derive(Default)]
pub struct Deck {
    pub(crate) device: Option<MixerDeviceSink>,
    pub player: Option<Player>,
    pub mixer: MixerSettings,
    pub(crate) fading: Option<Player>,
    pub(crate) envelope: Option<mpsc::Sender<Command>>,
    pub(crate) overlap_seconds: f32,
    pub song: Option<Song>,
    pub queue: Vec<QueueItem>,
    pub pos: usize,
    pub volume: f32,
    pub muted: bool,
    pub shuffle: bool,
    pub mix: bool,
    pub repeat: u8,
    pub duration: f32,

    pub error: String,
}
impl Deck {
    pub fn playing(&self) -> bool {
        self.player
            .as_ref()
            .is_some_and(|p| !p.is_paused() && !p.empty())
    }
    pub fn time(&self) -> f32 {
        self.player
            .as_ref()
            .map(|p| p.get_pos().as_secs_f32())
            .unwrap_or_default()
    }
    fn volume_level(&self) -> f32 {
        if self.muted {
            0.
        } else {
            self.volume * self.volume
        }
    }
    pub fn gain(&self) {
        for player in self.player.iter().chain(&self.fading) {
            player.set_volume(self.volume_level())
        }
    }
    fn finish_fade(&mut self) {
        self.fading = None;
        self.overlap_seconds = 0.;
        if let Some(tx) = &self.envelope {
            let _ = tx.send(Command::FullVolume);
        }
    }
    pub fn configure(&mut self, mixer: MixerSettings) {
        self.mixer = mixer;
        if !mixer.enabled && self.fading.is_some() {
            self.finish_fade()
        }
    }
    pub fn seek(&mut self, t: f32) {
        self.finish_fade();
        if let Some(p) = &self.player {
            if let Err(e) = p.try_seek(Duration::from_secs_f32(t.max(0.))) {
                self.error = e.to_string()
            }
        }
    }
    fn load(&mut self, song: &Song, overlap: f32) -> Result<(), Box<dyn std::error::Error>> {
        let decoder = Decoder::try_from(File::open(&song.path)?)?;
        if self.device.is_none() {
            self.device = Some(DeviceSinkBuilder::open_default_sink()?)
        }
        let duration = decoder
            .total_duration()
            .map(|d| d.as_secs_f32())
            .unwrap_or(song.seconds);
        let seconds = if self.playing() {
            overlap
                .min((self.duration - self.time()).max(0.))
                .min(duration * 0.5)
        } else {
            0.
        };
        let fade = Fade {
            seconds,
            equal_power: self.mixer.equal_power,
        };
        let (source, commands) = Envelope::new(decoder, fade);
        let p = Player::connect_new(self.device.as_ref().unwrap().mixer());
        p.set_volume(self.volume_level());
        self.fading = None;
        if seconds > 0. {
            if let Some(tx) = &self.envelope {
                let _ = tx.send(Command::FadeOut(fade));
            }
            self.fading = self.player.take();
        }
        self.overlap_seconds = seconds;
        self.envelope = Some(commands);
        self.duration = duration;
        p.append(source);
        self.player = Some(p);
        self.song = Some(song.clone());
        Ok(())
    }
    pub fn start(&mut self, index: usize) {
        let overlap = if self.mixer.enabled && self.mixer.smooth_skips {
            0.45
        } else {
            0.
        };
        self.start_with_fade(index, overlap, false)
    }
    fn start_with_fade(&mut self, index: usize, seconds: f32, automatic: bool) {
        let Some(song) = self.queue.get(index).map(|entry| entry.song.clone()) else {
            return;
        };
        self.error.clear();
        match self.load(&song, seconds) {
            Ok(()) => self.pos = index,
            Err(e) => {
                self.error = format!("Cannot play {}: {e}", song.title);
                if automatic && index != self.pos {
                    // Preserve the audible track when the following file is missing.
                    self.queue.remove(index);
                    if index < self.pos {
                        self.pos -= 1
                    }
                } else {
                    self.finish_fade();
                    self.player = None;
                    self.song = None;
                    self.duration = 0.;
                    self.pos = 0;
                    self.queue.drain(..=index);
                }
            }
        }
    }
    pub fn advance_playback(&mut self) {
        if self
            .fading
            .as_ref()
            .is_some_and(|p| p.empty() || self.time() >= self.overlap_seconds)
        {
            self.finish_fade();
        }
        if self.player.as_ref().is_some_and(Player::empty) {
            self.finish_fade();
            self.step(false, true);
            return;
        }
        if !self.playing()
            || self.fading.is_some()
            || !self.mixer.enabled
            || self.repeat == 2
            || self.queue.len() < 2
        {
            return;
        }
        let next = if self.pos + 1 < self.queue.len() {
            self.pos + 1
        } else if self.repeat == 1 {
            0
        } else {
            return;
        };
        let overlap = self
            .mixer
            .overlap(self.duration, self.queue[next].song.seconds);
        let remaining = self.duration - self.time();
        if overlap > 0. && remaining > 0. && remaining <= overlap {
            self.start_with_fade(next, remaining, true);
        }
    }
    pub fn upcoming_start(&self) -> usize {
        if self.song.is_some() { self.pos + 1 } else { 0 }
    }
    pub fn upcoming(&self) -> &[QueueItem] {
        &self.queue[self.upcoming_start()..]
    }
    pub fn enqueue(&mut self, song: Song, next: bool) {
        let offset = if next {
            0
        } else {
            self.upcoming()
                .iter()
                .rposition(QueueItem::requested)
                .map_or(0, |i| i + 1)
        };
        self.queue.insert(
            self.upcoming_start() + offset,
            QueueItem { song, rank: None },
        );
    }
    pub fn clear_upcoming(&mut self) {
        self.queue.truncate(self.upcoming_start());
    }
    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        let start = self.upcoming_start();
        let mut automatic: Vec<_> = self
            .upcoming()
            .iter()
            .filter(|s| !s.requested())
            .cloned()
            .collect();
        if self.shuffle {
            fastrand::shuffle(&mut automatic)
        } else {
            automatic.sort_by_key(|s| s.rank)
        }
        for (slot, item) in self.queue[start..]
            .iter_mut()
            .filter(|s| !s.requested())
            .zip(automatic)
        {
            *slot = item
        }
    }
    fn prepare(&mut self, tracks: &[Song], index: usize) -> usize {
        let requests: Vec<_> = self
            .upcoming()
            .iter()
            .filter(|s| s.requested())
            .cloned()
            .collect();
        self.queue = tracks
            .iter()
            .enumerate()
            .map(|(i, s)| QueueItem {
                song: s.clone(),
                rank: Some(i),
            })
            .collect();
        let current = if self.shuffle {
            self.queue.swap(0, index);
            fastrand::shuffle(&mut self.queue[1..]);
            0
        } else {
            index
        };
        self.queue.splice(current + 1..current + 1, requests);
        current
    }
    pub fn play_mix(&mut self, seed: &Song, library: &[Song]) {
        let tracks = recommendations(seed, library, self.upcoming());
        self.play(&tracks, 0);
        self.mix = true;
    }
    pub fn play(&mut self, tracks: &[Song], index: usize) {
        if index < tracks.len() {
            self.mix = false;
            let current = self.prepare(tracks, index);
            self.start(current)
        }
    }
    pub fn toggle(&mut self, tracks: &[Song]) {
        if let Some(p) = &self.player {
            let resume = p.is_paused();
            for track in self.player.iter().chain(&self.fading) {
                if resume { track.play() } else { track.pause() }
            }
        } else if self.song.is_some() {
            self.start(self.pos)
        } else if !self.queue.is_empty() {
            self.start(0)
        } else {
            self.play(tracks, 0)
        }
    }
    pub fn step(&mut self, prev: bool, auto: bool) {
        let n = self.queue.len();
        if n == 0 {
            return;
        }
        if self.song.is_none() {
            self.start(0);
            return;
        }
        if prev && self.time() > 3. {
            self.seek(0.);
            return;
        }
        let next = if auto && self.repeat == 2 {
            self.pos
        } else if prev {
            (self.pos + n - 1) % n
        } else if auto && self.pos + 1 == n && self.repeat == 0 {
            self.player = None;
            return;
        } else {
            (self.pos + 1) % n
        };
        if auto {
            self.start_with_fade(next, 0., true)
        } else {
            self.start(next)
        }
    }
}

// Keep manual requests separate from the generated set, including duplicates.
pub fn recommendations(seed: &Song, library: &[Song], pending: &[QueueItem]) -> Vec<Song> {
    let mut seen: HashSet<&str> = pending
        .iter()
        .filter(|e| e.requested())
        .map(|e| e.song.path.as_str())
        .collect();
    seen.insert(&seed.path);
    let mut buckets: [Vec<&Song>; 5] = Default::default();
    for s in library {
        if !seen.insert(&s.path) {
            continue;
        }
        let artist = !seed.artist.is_empty()
            && seed.artist != "Unknown artist"
            && seed.artist.eq_ignore_ascii_case(&s.artist);
        let genre = !seed.genre.is_empty()
            && seed.genre != "unknown"
            && seed.genre.eq_ignore_ascii_case(&s.genre);
        let album = !seed.album.is_empty() && seed.album.eq_ignore_ascii_case(&s.album);
        let rank = match (artist, genre, album) {
            (true, true, _) | (true, _, true) => 0,
            (true, _, _) => 1,
            (_, true, _) => 2,
            (_, _, true) => 3,
            _ => 4,
        };
        buckets[rank].push(s)
    }
    for bucket in &mut buckets {
        fastrand::shuffle(bucket)
    }
    std::iter::once(seed.clone())
        .chain(buckets.into_iter().flatten().take(25).cloned())
        .collect()
}
pub fn clock(seconds: f32) -> String {
    let n = seconds as u64;
    format!("{}:{:02}", n / 60, n % 60)
}
use eframe::egui;
pub struct Covers {
    jobs: mpsc::SyncSender<Song>,
    done: mpsc::Receiver<(String, Option<egui::ColorImage>)>,
    pending: HashSet<String>,
    images: std::collections::VecDeque<(String, Option<egui::TextureHandle>)>,
}
impl Default for Covers {
    fn default() -> Self {
        let (jobs, rx) = mpsc::sync_channel::<Song>(16);
        let (tx, done) = mpsc::sync_channel(16);
        std::thread::spawn(move || {
            for s in rx {
                if tx.send((s.path.clone(), artwork(&s))).is_err() {
                    break;
                }
            }
        });
        Self {
            jobs,
            done,
            pending: HashSet::new(),
            images: Default::default(),
        }
    }
}
impl Covers {
    pub fn draw(&mut self, ui: &egui::Ui, r: egui::Rect, s: &Song) {
        if s.cover {
            while let Ok((path, bitmap)) = self.done.try_recv() {
                self.pending.remove(&path);
                if self.images.len() >= 96 {
                    self.images.pop_front();
                }
                self.images.push_back((
                    path,
                    bitmap.map(|img| ui.ctx().load_texture("album", img, Default::default())),
                ));
            }
            if let Some((_, img)) = self.images.iter().find(|(p, _)| *p == s.path) {
                if let Some(t) = img {
                    ui.painter().image(
                        t.id(),
                        r,
                        crate::paint::rect(0., 0., 1., 1.),
                        egui::Color32::WHITE,
                    );
                    return;
                }
            } else {
                if !self.pending.contains(&s.path) && self.jobs.try_send(s.clone()).is_ok() {
                    self.pending.insert(s.path.clone());
                }
                ui.ctx().request_repaint_after(Duration::from_millis(50));
            }
        }
        crate::paint::sleeve(ui, r, &s.key)
    }
}
