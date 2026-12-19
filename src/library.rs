use crate::music::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
};

pub fn discord_app_id() -> &'static str {
    option_env!("CADENCE_DISCORD_APP_ID")
        .filter(|id| !id.is_empty())
        .unwrap_or("1583965530019074201")
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub tracks: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub favorites: HashSet<String>,
    pub playlists: Vec<Playlist>,
    pub folders: Vec<PathBuf>,
    pub mixer: crate::mixer::MixerSettings,
    pub automatic_mix: bool,
    pub auto_update: bool,
    pub close_to_tray: bool,
    pub discord: bool,
    pub dark: bool,
    pub reduced_motion: bool,
    pub volume: f32,
}
impl Default for Library {
    fn default() -> Self {
        Self {
            mixer: Default::default(),
            automatic_mix: true,
            auto_update: true,
            close_to_tray: true,
            discord: false,
            dark: false,
            reduced_motion: false,
            volume: 0.65,
            folders: vec![],
            favorites: HashSet::new(),
            playlists: vec![],
        }
    }
}
impl Library {
    pub fn file() -> PathBuf {
        std::env::var_os("CADENCE_DATA")
            .map(PathBuf::from)
            .or_else(|| dirs::config_dir().map(|p| p.join("CadenceRust")))
            .expect("No user profile")
            .join("library.json")
    }
    pub fn read(file: &Path) -> io::Result<Self> {
        match fs::read(file) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    pub fn save(&self, file: &Path) -> io::Result<()> {
        fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, file)
    }
    pub fn roots(&self) -> Vec<PathBuf> {
        std::iter::once(music_dir())
            .chain(self.folders.iter().cloned())
            .collect()
    }
    pub fn list(&self, id: &str) -> Option<&Playlist> {
        self.playlists.iter().find(|l| l.id == id)
    }
}
#[derive(Default, Clone, PartialEq, Eq)]
pub enum Page {
    #[default]
    All,
    Albums,
    Artists,
    Favorites,
    Queue,
    Settings,
    Folder(PathBuf),
    Playlist(String),
    Artist(String),
    Album(String),
}
impl Page {
    pub fn title(&self, lib: &Library) -> String {
        match self {
            Self::All => "All tracks".into(),
            Self::Albums => "Albums".into(),
            Self::Artists => "Artists".into(),
            Self::Queue => "Queue".into(),
            Self::Favorites => "Favorites".into(),
            Self::Settings => "Settings".into(),
            Self::Folder(p) => p
                .file_name()
                .unwrap_or(p.as_os_str())
                .to_string_lossy()
                .into_owned(),
            Self::Playlist(id) => lib.list(id).map(|p| p.name.clone()).unwrap_or_default(),
            Self::Artist(s) | Self::Album(s) => s.clone(),
        }
    }
}
#[derive(Default)]
pub struct View {
    pub songs: std::sync::Arc<Vec<Song>>,
    pub minutes: u64,
    pub rows: Vec<Song>,
    pub groups: Vec<(String, (usize, Song))>,
    pub page: Page,
    pub history: Vec<Page>,
    pub search: String,
    pub sort: usize,
    pub reverse: bool,
    pub dirty: bool,
    pub reset: bool,
}
impl View {
    pub fn go(&mut self, page: Page) {
        if self.page != page {
            self.history.push(self.page.clone());
            self.page = page
        }
        self.search.clear();
        self.sort = 0;
        self.reverse = false;
        self.invalidate()
    }
    pub fn back(&mut self) {
        if self.search.is_empty() {
            self.page = self.history.pop().unwrap_or_default()
        }
        self.go(self.page.clone())
    }
    pub fn invalidate(&mut self) {
        self.dirty = true;
        self.reset = true
    }
    pub fn refresh(&mut self, lib: &Library) {
        let query = self.search.trim().to_lowercase();
        let mut tracks: Vec<Song> =
            if query.is_empty() && matches!(self.page, Page::Queue | Page::Settings) {
                vec![]
            } else if !query.is_empty() {
                self.songs
                    .iter()
                    .filter(|s| s.key.contains(&query))
                    .cloned()
                    .collect()
            } else if let Page::Playlist(id) = &self.page {
                let index: HashMap<_, _> = self.songs.iter().map(|s| (&s.path, s)).collect();
                lib.list(id)
                    .into_iter()
                    .flat_map(|p| &p.tracks)
                    .filter_map(|p| index.get(p).map(|s| (*s).clone()))
                    .collect()
            } else {
                self.songs
                    .iter()
                    .filter(|s| match &self.page {
                        Page::Favorites => lib.favorites.contains(&s.path),
                        Page::Album(a) => &s.album == a,
                        Page::Artist(a) => &s.artist == a,
                        Page::Folder(p) => Path::new(&s.path).starts_with(p),
                        _ => true,
                    })
                    .cloned()
                    .collect()
            };
        let mut groups = BTreeMap::new();
        if query.is_empty() && matches!(self.page, Page::Albums | Page::Artists) {
            for s in &tracks {
                let key = if self.page == Page::Artists {
                    &s.artist
                } else {
                    &s.album
                };
                let item = groups.entry(key.clone()).or_insert_with(|| (0, s.clone()));
                item.0 += 1;
                if !item.1.cover && s.cover {
                    item.1 = s.clone()
                }
            }
        }
        self.groups = groups.into_iter().collect();
        if self.sort != 0 || !matches!(self.page, Page::Playlist(_)) || !query.is_empty() {
            match self.sort {
                2 => tracks.sort_by_cached_key(|s| s.artist.to_lowercase()),
                3 => tracks.sort_by_cached_key(|s| s.album.to_lowercase()),
                4 => tracks.sort_by(|a, b| a.seconds.total_cmp(&b.seconds)),
                _ => tracks.sort_by(|a, b| a.key.cmp(&b.key)),
            }
        }
        if self.reverse {
            tracks.reverse()
        }
        self.minutes = tracks.iter().map(|s| s.seconds as f64).sum::<f64>() as u64 / 60;
        self.rows = tracks;
        self.dirty = false;
    }
}
