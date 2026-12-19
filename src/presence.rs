use super::*;
use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{Activity, ActivityType, Assets, StatusDisplayType, Timestamps},
};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub struct Presence {
    worker: Option<mpsc::Sender<Option<TrackInfo>>>,
    status: Option<mpsc::Receiver<&'static str>>,
    last: Option<TrackInfo>,
    refresh: Option<Instant>,
    pub message: &'static str,
    next: Option<Instant>,
}
#[derive(Clone)]
struct TrackInfo {
    app_id: String,
    title: String,
    artist: String,
    start: i64,
    duration: i64,
}
pub fn valid_id(id: &str) -> bool {
    (17..=20).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_digit())
        && id.parse::<u64>().is_ok_and(|n| n > 0)
}
fn payload(track: &TrackInfo) -> Activity<'_> {
    let mut times = Timestamps::new().start(track.start);
    if track.duration > 0 {
        times = times.end(track.start + track.duration)
    }
    Activity::new()
        .activity_type(ActivityType::Listening)
        .status_display_type(StatusDisplayType::Details)
        .details(track.title.as_str())
        .state(track.artist.as_str())
        .assets(
            Assets::new()
                .large_image("cadence-icon")
                .large_text("Cadence"),
        )
        .timestamps(times)
}
fn run(rx: mpsc::Receiver<Option<TrackInfo>>, status: mpsc::Sender<&'static str>, ctx: Context) {
    let mut client: Option<(String, DiscordIpcClient)> = None;
    while let Ok(mut request) = rx.recv() {
        while let Ok(latest) = rx.try_recv() {
            request = latest
        }
        if client
            .as_ref()
            .is_some_and(|(id, _)| request.as_ref().map(|s| &s.app_id) != Some(id))
        {
            if let Some((_, mut old)) = client.take() {
                let _ = old.clear_activity();
                let _ = old.close();
            }
        }
        let Some(track) = request else { continue };
        let message = if let Ok(()) = publish(&mut client, &track) {
            "Sharing current song"
        } else {
            client = None;
            "Waiting for Discord · check your ID"
        };
        let _ = status.send(message);
        ctx.request_repaint();
    }
    if let Some((_, mut old)) = client {
        let _ = old.clear_activity();
        let _ = old.close();
    }
}
fn publish(client: &mut Option<(String, DiscordIpcClient)>, track: &TrackInfo) -> Result<(), ()> {
    if client.is_none() {
        let mut ipc = DiscordIpcClient::new(&track.app_id);
        ipc.connect().map_err(|_| ())?;
        *client = Some((track.app_id.clone(), ipc));
    }
    let (_, ipc) = client.as_mut().ok_or(())?;
    ipc.set_activity(payload(track)).map_err(|_| ())?;
    let (op, ack) = ipc.recv().map_err(|_| ())?;
    if op == 1 && ack["cmd"] == "SET_ACTIVITY" && ack["evt"] != "ERROR" {
        Ok(())
    } else {
        Err(())
    }
}
impl Presence {
    pub fn sync(&mut self, ctx: &Context, lib: &Library, deck: &Deck) {
        let app_id = discord_app_id();
        if let Some(rx) = &self.status {
            while let Ok(s) = rx.try_recv() {
                self.message = s
            }
        }
        let Some(song) = deck
            .song
            .as_ref()
            .filter(|_| lib.discord && valid_id(app_id) && deck.playing())
        else {
            if self.last.take().is_some() {
                if let Some(tx) = &self.worker {
                    let _ = tx.send(None);
                }
            }
            self.message = if valid_id(app_id) {
                "Waiting for playback"
            } else {
                "Configured Discord Application ID is invalid"
            };
            self.next = None;
            return;
        };
        if self.next.is_some_and(|when| when > Instant::now()) {
            return;
        }
        self.next = Some(Instant::now() + Duration::from_millis(500));
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        let start = now - (deck.time() * 1000.) as i64;
        let info = TrackInfo {
            app_id: app_id.to_owned(),
            title: song.title.chars().take(120).collect(),
            artist: song.artist.chars().take(120).collect(),
            start,
            duration: (deck.duration * 1000.) as i64,
        };
        if self.refresh.is_some_and(|when| when > Instant::now())
            && self.last.as_ref().is_some_and(|prev| {
                prev.app_id == info.app_id
                    && prev.title == info.title
                    && prev.artist == info.artist
                    && (prev.start - start).abs() < 1000
                    && prev.duration == info.duration
            })
        {
            return;
        }
        if self.worker.is_none() {
            let (tx, rx) = mpsc::channel();
            let (status, updates) = mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || run(rx, status, ctx));
            self.worker = Some(tx);
            self.status = Some(updates);
        }
        if self.last.is_none() {
            self.message = "Connecting to Discord…";
        }
        if let Some(tx) = &self.worker {
            let _ = tx.send(Some(info.clone()));
        }
        self.last = Some(info);
        self.refresh = Some(Instant::now() + Duration::from_secs(20));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discord_listening_activity() {
        let track = TrackInfo {
            app_id: "123456789012345678".into(),
            title: "Evening".into(),
            artist: "Local Artist".into(),
            start: 1700000000000,
            duration: 190000,
        };
        let data = serde_json::to_value(payload(&track)).unwrap();
        assert_eq!(data["type"], 2);
        assert_eq!(data["details"], "Evening");
        assert_eq!(data["state"], "Local Artist");
        assert_eq!(data["assets"]["large_image"], "cadence-icon");
        assert_eq!(data["assets"]["large_text"], "Cadence");
        assert_eq!(data["timestamps"]["start"], track.start);
        assert_eq!(data["timestamps"]["end"], track.start + track.duration);
        assert!(valid_id(&track.app_id));
        assert!(valid_id(discord_app_id()));
        assert!(!valid_id("12345"));
        assert!(!valid_id("not a public application ID"));
        assert!(!Library::default().discord);
    }
    #[test]
    #[ignore = "requires isolated audio fixtures, uses a mock Discord worker"]
    fn presence_follows_playback() {
        let mut songs = vec![];
        for msg in scan(vec![music_dir()]) {
            if let Scan::Batch(batch) = msg {
                songs.extend(batch)
            }
        }
        let (tx, rx) = mpsc::channel();
        let mut presence = Presence {
            worker: Some(tx),
            ..Default::default()
        };
        let mut lib = Library::default();
        let mut deck = Deck::default();
        let ctx = Context::default();
        deck.play(&songs, 0);
        presence.sync(&ctx, &lib, &deck);
        assert!(rx.try_recv().is_err());
        lib.discord = true;
        presence.sync(&ctx, &lib, &deck);
        assert_eq!(rx.try_recv().unwrap().unwrap().title, songs[0].title);
        deck.toggle(&songs);
        presence.sync(&ctx, &lib, &deck);
        assert!(rx.try_recv().unwrap().is_none());
        deck.step(false, false);
        presence.sync(&ctx, &lib, &deck);
        assert_eq!(rx.try_recv().unwrap().unwrap().title, songs[1].title);
        lib.discord = false;
        presence.sync(&ctx, &lib, &deck);
        assert!(rx.try_recv().unwrap().is_none());
    }
}
