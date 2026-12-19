use super::*;
use std::{collections::VecDeque, sync::Arc};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    track_name: String,
    artist_name: String,
    duration: f32,
    #[serde(default)]
    instrumental: bool,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}
#[derive(Clone)]
enum ResultView {
    Synced(Vec<(f32, String)>),
    Plain(String),
    Message(&'static str),
    Failed,
}
fn timestamp(token: &str) -> Option<f32> {
    let (m, s) = token.split_once(':')?;
    let secs = s.parse::<f32>().ok()?;
    if !(0.0..60.0).contains(&secs) {
        return None;
    }
    Some(m.parse::<u16>().ok()? as f32 * 60. + secs)
}
fn parse(raw: &str) -> Vec<(f32, String)> {
    let mut lines = Vec::new();
    let mut offset = 0.;
    for line in raw.lines() {
        let mut remaining = line.trim();
        let mut times = Vec::new();
        while let Some((tag, rest)) = remaining.strip_prefix('[').and_then(|s| s.split_once(']')) {
            if let Some(ms) = tag
                .strip_prefix("offset:")
                .and_then(|s| s.trim().parse::<i32>().ok())
            {
                offset = ms as f32 / 1000.;
                break;
            }
            let Some(t) = timestamp(tag) else { break };
            times.push(t);
            remaining = rest.trim_start();
        }
        if remaining.is_empty() {
            continue;
        }
        for time in times {
            if lines.len() >= 4000 || remaining.len() > 2048 {
                return vec![];
            }
            lines.push((time, remaining.to_owned()));
        }
    }
    for (t, _) in &mut lines {
        *t = (*t - offset).max(0.)
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines
}
fn lookup(track: &Track) -> ResultView {
    let normalized = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let title = normalized(&track.title);
    let artist = normalized(&track.artist);
    let known = artist != "unknownartist" && !artist.is_empty();
    if title.is_empty() || (!known && track.seconds <= 0.) {
        return ResultView::Message("More track information is needed.");
    }
    let mut url = format!(
        "https://lrclib.net/api/search?track_name={}",
        urlencoding::encode(track.title.trim())
    );
    if known {
        url.push_str("&artist_name=");
        url.push_str(&urlencoding::encode(track.artist.trim()));
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .into();
    let client = option_env!("CADENCE_LRCLIB_CONTACT").unwrap_or(env!("CARGO_PKG_REPOSITORY"));
    let Ok(json) = agent
        .get(url.as_str())
        .header(
            "User-Agent",
            format!("Cadence/{} ({client})", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .and_then(|mut r| r.body_mut().with_config().limit(4_000_000).read_to_string())
    else {
        return ResultView::Failed;
    };
    let Ok(mut records) = serde_json::from_str::<Vec<Record>>(&json) else {
        return ResultView::Failed;
    };
    records.retain(|r| {
        normalized(&r.track_name) == title
            && (!known || normalized(&r.artist_name) == artist)
            && (track.seconds <= 0. || (r.duration - track.seconds).abs() <= 2.)
    });
    if !known
        && records
            .iter()
            .any(|r| normalized(&r.artist_name) != normalized(&records[0].artist_name))
    {
        return ResultView::Message("No unambiguous match. Check the artist tag.");
    }
    records.sort_by(|a, b| {
        (a.duration - track.seconds)
            .abs()
            .total_cmp(&(b.duration - track.seconds).abs())
    });
    let mut fallback = None;
    for record in records {
        if let Some(raw) = record.synced_lyrics {
            let parsed = parse(&raw);
            if !parsed.is_empty() {
                return ResultView::Synced(parsed);
            }
        }
        if record.instrumental {
            fallback.get_or_insert(ResultView::Message("Instrumental"));
        }
        if let Some(raw) = record.plain_lyrics.filter(|s| !s.trim().is_empty()) {
            fallback.get_or_insert(ResultView::Plain(raw));
        }
    }
    fallback.unwrap_or(ResultView::Message("No matching lyrics found on LRCLIB."))
}

#[derive(Default)]
pub struct Lyrics {
    pub open: bool,
    key: String,
    ready: Option<Instant>,
    pending: Option<mpsc::Receiver<ResultView>>,
    cache: VecDeque<(String, Arc<ResultView>)>,
    content: Option<Arc<ResultView>>,
    layout: Lines,
    fade: Transition,
}
#[derive(Default)]
struct Lines {
    width: f32,
    rows: Vec<(f32, Arc<Galley>)>,
    center: Option<f32>,
    manual: bool,
}
impl Lyrics {
    fn update(&mut self, ctx: &Context, song: &Song) {
        if self.key != song.path {
            self.key = song.path.clone();
            self.layout = Default::default();
            self.pending = None;
            self.content = self
                .cache
                .iter()
                .find(|(k, _)| *k == self.key)
                .map(|(_, r)| r.clone());
            self.fade.restart(ctx);
            self.ready = Some(Instant::now() + Duration::from_millis(250));
        }
        if self.content.is_none() && self.pending.is_none() {
            if let Some(wait) = self
                .ready
                .and_then(|deadline| deadline.checked_duration_since(Instant::now()))
            {
                ctx.request_repaint_after(wait);
                return;
            }
            let (tx, rx) = mpsc::channel();
            self.pending = Some(rx);
            let song = song.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(lookup(&song));
                ctx.request_repaint();
            });
        }
        if let Some(rx) = &self.pending {
            let result = match rx.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => ResultView::Failed,
            };
            self.pending = None;
            let data = Arc::new(result);
            if !matches!(*data, ResultView::Failed) {
                if self.cache.len() >= 24 {
                    self.cache.pop_front();
                }
                self.cache.push_back((self.key.clone(), data.clone()));
            }
            self.content = Some(data);
            self.fade.restart(ctx);
        }
    }
    pub fn draw(&mut self, ui: &mut Ui, w: f32, h: f32, deck: &mut Deck, covers: &mut Covers) {
        let Some(song) = deck.song.clone() else {
            self.open = false;
            return;
        };
        self.update(ui.ctx(), &song);
        let c = palette(ui);
        let side = (w * 0.36).clamp(290., 480.);
        fill(ui, rect(0., 148., side, h - 148.), 0, c.side);
        let size = (side - 84.).min(h - 350.).max(110.);
        let left = (side - size) * 0.5;
        let y = 148. + (h - 148. - size - 85.) * 0.5;
        let cover = rect(left, y, size, size);
        fill(ui, cover.translate(vec2(0., 4.)), 8, c.line);
        covers.draw(ui, cover, &song);
        clip(ui, left, y + size + 32., size, &song.title, 24., c.fg);
        clip(ui, left, y + size + 63., size, &song.artist, 16., c.sub);
        let x = side + 38.;
        let width = w - x - 38.;
        text(ui, x, 185., "LYRICS    /    LRCLIB", 12., c.sub);
        if icon(ui, w - 40., 185., "close", "Close lyrics", false) {
            self.open = false
        }
        let body = rect(x, 220., width, h - 248.);
        let mut child = area(ui, body, "lyrics");
        let t = self.fade.progress(ui.ctx(), 0.22);
        child.set_opacity(t);
        match self.content.as_deref() {
            Some(ResultView::Synced(lines)) => {
                if self.layout.manual
                    && pill(
                        ui,
                        rect(w - 192., 168., 121., 32.),
                        "Sync lyrics",
                        "",
                        false,
                    )
                {
                    self.layout.manual = false
                }
                self.layout.draw(&mut child, body, lines, deck);
            }
            Some(ResultView::Plain(raw)) => {
                ScrollArea::vertical()
                    .id_salt(&self.key)
                    .show(&mut child, |ui| {
                        ui.label(RichText::new(raw).size(21.).color(c.fg));
                    });
            }
            Some(ResultView::Message(msg)) => text(&child, x, body.center().y, msg, 17., c.sub),
            Some(ResultView::Failed) => {
                text(
                    &child,
                    x,
                    body.center().y - 26.,
                    "Couldn’t load lyrics from LRCLIB.",
                    17.,
                    c.sub,
                );
                if pill(
                    &mut child,
                    rect(x, body.center().y + 6., 100., 35.),
                    "Retry",
                    "repeat",
                    false,
                ) {
                    self.key.clear()
                }
            }
            None => text(
                &child,
                x,
                body.center().y,
                "Looking for lyrics…",
                17.,
                c.sub,
            ),
        }
    }
}
impl Lines {
    fn draw(&mut self, ui: &mut Ui, r: Rect, lines: &[(f32, String)], deck: &mut Deck) {
        let c = palette(ui);
        if self.width != r.width() {
            self.width = r.width();
            self.rows.clear();
            self.center = None;
            let mut y = 0.;
            for (_, text) in lines {
                let galley = ui.painter().layout(
                    text.clone(),
                    FontId::new(
                        (r.width() * 0.046).clamp(23., 34.),
                        FontFamily::Name("heading".into()),
                    ),
                    Color32::WHITE,
                    r.width() - 6.,
                );
                let height = galley.size().y;
                self.rows.push((y + height * 0.5, galley));
                y += height + 24.;
            }
        }
        let elapsed = deck.time();
        let active = lines
            .partition_point(|(time, _)| *time <= elapsed)
            .checked_sub(1);
        let target = self.rows[active.unwrap_or(0)].0;
        let center = self.center.get_or_insert(target);
        let wheel = ui.input(|i| {
            if i.pointer.hover_pos().is_some_and(|p| r.contains(p)) {
                i.smooth_scroll_delta.y
            } else {
                0.
            }
        });
        if wheel != 0. {
            self.manual = true;
            *center = (*center - wheel).clamp(self.rows[0].0, self.rows.last().unwrap().0);
        }
        if !self.manual {
            let delta = target - *center;
            if delta.abs() < 0.3
                || ui.style().animation_time == 0.
                || delta.abs() > r.height() * 1.8
            {
                *center = target
            } else {
                *center += delta * (1. - (-ui.input(|i| i.stable_dt.min(0.05)) * 12.).exp());
                ui.ctx().request_repaint()
            }
        }
        for (i, (y, g)) in self.rows.iter().enumerate() {
            let mid = r.center().y + y - *center;
            let row = rect(r.left(), mid - g.size().y * 0.5, r.width(), g.size().y);
            if !r.intersects(row) {
                continue;
            }
            let h = hit(ui, row, ("line", i));
            if h.clicked() {
                deck.seek(lines[i].0);
                self.manual = false
            }
            let on = ease(ui, h.id.with("sing"), active == Some(i), 0.25);
            let edge = ((mid - r.center().y).abs() / r.height() * 2.).clamp(0., 1.);
            let color = blend(if h.hovered() { c.fg } else { c.sub }, c.accent, on);
            ui.painter().galley_with_override_text_color(
                row.min,
                g.clone(),
                color.gamma_multiply(1. - 0.68 * edge.powi(3)),
            );
        }
        // Mask partial lines without shifting the active line's center.
        for (edge, inner) in [(r.top(), r.top() + 40.), (r.bottom(), r.bottom() - 40.)] {
            let mut fade = Mesh::default();
            for x in [r.left(), r.right()] {
                fade.colored_vertex(pos2(x, edge), c.bg);
                fade.colored_vertex(pos2(x, inner), Color32::TRANSPARENT);
            }
            fade.add_triangle(0, 1, 2);
            fade.add_triangle(1, 2, 3);
            ui.painter().add(fade);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing() {
        let rows = parse(
            "[ar:Test]\n[00:04.500][01:02.50]Repeat\n[00:01.20]First\n[00:72]bad\n[offset:+200]",
        );
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], (1., "First".into()));
        assert!((rows[2].0 - 62.3).abs() < 0.01);
    }
    #[test]
    #[ignore = "requires LRCLIB network access"]
    fn live_lookup() {
        let track = Track {
            title: "I Want to Live".into(),
            artist: "Borislav Slavov".into(),
            album: String::new(),
            genre: String::new(),
            path: String::new(),
            seconds: 233.,
            key: String::new(),
            cover: false,
        };
        match lookup(&track) {
            ResultView::Synced(lines) => assert!(lines.len() > 2),
            ResultView::Message(m) => panic!("{m}"),
            ResultView::Plain(_) => panic!("plain only"),
            _ => panic!("network or decode error"),
        }
    }
}
