use super::*;
use std::time::Instant;
#[test]
#[ignore = "requires a silent MP3 fixture directory and audio output"]
fn audio_and_scan() {
    let root = music_dir();
    let mut songs = vec![];
    for result in scan(vec![root.clone(), root]) {
        if let Scan::Batch(chunk) = result {
            songs.extend(chunk)
        }
    }
    assert_eq!(songs.len(), 10);
    let mut deck = Deck::default();
    deck.play(&songs, 0);
    assert!(deck.playing(), "{}", deck.error);
    let deadline = Instant::now() + Duration::from_secs(5);
    while deck.time() == 0. && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(deck.time() > 0.);
    deck.toggle(&songs);
    assert!(!deck.playing());
    deck.seek(12.);
    deck.toggle(&songs);
    let deadline = Instant::now() + Duration::from_secs(5);
    while deck.time() < 11. && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(deck.time() >= 11., "time {} {}", deck.time(), deck.error);
    deck.step(false, false);
    assert_eq!(deck.pos, 1);
    deck.repeat = 2;
    deck.step(false, true);
    assert_eq!(deck.pos, 1);
}
#[test]
#[ignore = "scans the current OS Music directory"]
fn local_scan() {
    let mut n = 0;
    for msg in scan(vec![music_dir()]) {
        if let Scan::Batch(b) = msg {
            n += b.len()
        }
    }
    println!("Indexed {n} tracks");
    assert!(n > 0);
}

#[test]
fn profile_round_trip() {
    let mut lib = Library::default();
    lib.favorites.insert("track".into());
    lib.playlists.push(Playlist {
        id: "mix".into(),
        name: "Mix".into(),
        tracks: vec!["b".into(), "a".into()],
    });
    let restored: Library = serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
    assert!(restored.favorites.contains("track"));
    assert_eq!(restored.list("mix").unwrap().tracks, ["b", "a"]);
}

#[test]
fn appearance_migration() {
    let mut lib: Library = serde_json::from_str(r#"{"volume":0.25}"#).unwrap();
    assert!(!lib.dark && !lib.reduced_motion);
    lib.dark = true;
    lib.reduced_motion = true;
    let loaded: Library = serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
    assert!(loaded.dark && loaded.reduced_motion);
    assert_eq!(loaded.volume, 0.25);
}

#[test]
fn discord_app_id_is_configured() {
    let expected = option_env!("CADENCE_DISCORD_APP_ID")
        .filter(|id| !id.is_empty())
        .unwrap_or("1583965530019074201");
    assert_eq!(discord_app_id(), expected);
}

#[test]
#[cfg(windows)]
fn settings_sections_do_not_overlap_with_discord_enabled() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut app = App::with_library(Library::default(), None, None);
    app.lib.discord = true;
    app.view.go(Page::Settings);
    let input = RawInput {
        screen_rect: Some(rect(0., 0., 1190., 1080.)),
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| app.render(ctx));
    let y = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                Shape::Text(text) if text.galley.text() == label => Some(text.pos.y),
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing settings text: {label}"))
    };
    assert!(y("UPDATES") > y("Waiting for playback") + 30.);
}

#[test]
fn latest_query_wins() {
    let mut app = App::with_library(Library::default(), None, None);
    let ctx = Context::default();
    app.view.songs = std::sync::Arc::new(
        (0..20000)
            .map(|i| {
                std::sync::Arc::new(Track {
                    genre: String::new(),
                    title: format!("Track {i}"),
                    artist: "Studio".into(),
                    album: format!("Album {}", i % 1000),
                    path: i.to_string(),
                    key: format!("track {i}"),
                    seconds: 180.,
                    cover: false,
                })
            })
            .collect(),
    );
    for q in ["track", "track 1", "TRACK 19999"] {
        app.view.search = q.into();
        app.view.invalidate();
        app.update_results(&ctx);
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.filtering.is_some() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
        app.update_results(&ctx);
    }
    assert_eq!(app.view.rows.len(), 1);
    assert_eq!(app.view.rows[0].path, "19999");
    assert_eq!(app.view.minutes, 3);
    app.view.go(Page::Albums);
    app.view.refresh(&app.lib);
    assert_eq!(app.view.groups.len(), 1000);
    assert_eq!(app.view.groups[0].1.0, 20);
}

#[test]
fn render_library_and_dialogs() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut app = App::with_library(Library::default(), None, None);
    app.read_only = true;
    let song = std::sync::Arc::new(Track {
        genre: String::new(),
        title: "Morning".into(),
        album: "Sunday".into(),
        artist: "Studio".into(),
        key: "morning".into(),
        path: "sample".into(),
        seconds: 200.,
        cover: false,
    });
    app.view.songs = std::sync::Arc::new(vec![song.clone()]);
    app.lib.playlists.push(Playlist {
        id: "mix".into(),
        name: "Mix".into(),
        tracks: vec!["sample".into()],
    });
    for (dark, w, h, scale) in [
        (false, 890., 610., 1.),
        (true, 1190., 780., 1.25),
        (false, 1920., 1080., 1.5),
    ] {
        app.lib.dark = dark;
        app.lib.reduced_motion = dark;
        let draw = |app: &mut App| {
            let mut input = RawInput {
                screen_rect: Some(rect(0., 0., w, h)),
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(scale);
            let output = ctx.run(input, |ctx| app.render(ctx));
            assert!(output.shapes.len() > 30);
            assert!(
                !ctx.tessellate(output.shapes, output.pixels_per_point)
                    .is_empty()
            );
        };
        for page in [
            Page::All,
            Page::Albums,
            Page::Album("Sunday".into()),
            Page::Artists,
            Page::Artist("Studio".into()),
            Page::Favorites,
            Page::Queue,
            Page::Settings,
            Page::Folder("Demo".into()),
            Page::Playlist("mix".into()),
        ] {
            app.view.go(page);
            draw(&mut app);
        }
        for dialog in [
            Dialog::Choose(song.clone()),
            Dialog::Name(None, None),
            Dialog::Remove("Demo".into()),
            Dialog::Delete("mix".into()),
        ] {
            app.dialog = Some(dialog);
            draw(&mut app);
            draw(&mut app);
            app.dialog = None;
        }
    }
}

#[test]
fn scan_batches_keep_visible_rows_stable() {
    let (tx, rx) = mpsc::channel();
    let mut app = App::with_library(Library::default(), None, Some(rx));
    let ctx = Context::default();
    let track = |title: &str| {
        std::sync::Arc::new(Track {
            genre: String::new(),
            title: title.into(),
            album: "Album".into(),
            artist: "Studio".into(),
            key: title.into(),
            path: title.into(),
            seconds: 90.,
            cover: false,
        })
    };
    app.view.songs = std::sync::Arc::new(vec![track("old")]);
    app.view.refresh(&app.lib);
    for title in ["b", "a"] {
        tx.send(Scan::Batch(vec![track(title)])).unwrap();
        app.tick(&ctx, false);
        app.update_results(&ctx);
        assert_eq!(app.view.rows[0].title, "old");
        assert!(!app.view.reset);
    }
    tx.send(Scan::Complete(0)).unwrap();
    app.tick(&ctx, false);
    app.update_results(&ctx);
    assert_eq!(app.view.rows.len(), 2);
    assert_eq!(app.view.rows[0].title, "a");
    assert!(!app.animations.page.active());
}

#[test]
fn minimize_button_only_minimizes_and_restore_renders() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut app = App::with_library(Library::default(), None, None);
    let frame = |app: &mut App, minimized: bool, events: Vec<Event>| {
        let size = if minimized {
            vec2(160., 28.)
        } else {
            vec2(1190., 780.)
        };
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .minimized = Some(minimized);
        ctx.run(input, |ctx| app.render(ctx))
    };
    frame(&mut app, false, vec![]);
    let pos = pos2(1086., 31.);
    let click = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::default(),
    };
    frame(&mut app, false, vec![Event::PointerMoved(pos), click(true)]);
    let output = frame(&mut app, false, vec![click(false)]);
    let commands = &output.viewport_output[&ViewportId::ROOT].commands;
    assert!(commands.contains(&ViewportCommand::Minimized(true)));
    assert!(!commands.contains(&ViewportCommand::Close));
    assert!(frame(&mut app, true, vec![]).shapes.is_empty());
    assert!(frame(&mut app, false, vec![]).shapes.len() > 30);
}

#[test]
#[ignore = "requires isolated silent MP3 fixtures and audio output"]
fn queue_playback_order() {
    let mut songs = Vec::new();
    for msg in scan(vec![music_dir()]) {
        if let Scan::Batch(batch) = msg {
            songs.extend(batch)
        }
    }
    assert_eq!(songs.len(), 10);
    let mut deck = Deck::default();
    deck.enqueue(songs[0].clone(), false);
    deck.toggle(&[]);
    assert!(deck.playing(), "{}", deck.error);
    deck.enqueue(songs[5].clone(), false);
    deck.play(&songs[..4], 0);
    deck.enqueue(songs[6].clone(), false);
    deck.enqueue(songs[7].clone(), true);
    deck.toggle_shuffle();
    assert_eq!(deck.upcoming()[0].song.path, songs[7].path);
    deck.toggle_shuffle();
    assert_eq!(deck.upcoming()[3].song.path, songs[1].path);
    deck.step(false, true);
    assert_eq!(deck.song.as_ref().unwrap().path, songs[7].path);
    let first = deck.upcoming_start();
    deck.queue.swap(first, first + 1);
    deck.queue.remove(first + 1);
    deck.step(false, false);
    assert_eq!(deck.song.as_ref().unwrap().path, songs[6].path);
    deck.step(false, true);
    assert_eq!(deck.song.as_ref().unwrap().path, songs[1].path);
    deck.clear_upcoming();
    assert!(deck.upcoming().is_empty());
    assert!(deck.playing());
    deck.step(false, true);
    assert!(deck.player.is_none());
}

fn sample_song(name: &str, artist: &str, genre: &str) -> Song {
    std::sync::Arc::new(Track {
        path: name.into(),
        title: name.into(),
        artist: artist.into(),
        album: String::new(),
        genre: genre.into(),
        seconds: 180.,
        key: name.into(),
        cover: false,
    })
}
#[test]
fn automatic_mix_priorities() {
    let seed = sample_song("one", "A", "pop");
    let artist = sample_song("two", "a", "acoustic");
    let genre = sample_song("three", "B", "Pop");
    let other = sample_song("four", "C", "rock");
    let manual = sample_song("five", "A", "pop");
    let songs = vec![
        seed.clone(),
        other,
        manual.clone(),
        genre,
        artist.clone(),
        artist,
    ];
    let mut deck = Deck::default();
    deck.enqueue(manual, false);
    let result = recommendations(&seed, &songs, deck.upcoming());
    assert_eq!(
        result.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(),
        ["one", "two", "three", "four"]
    );
}
#[test]
fn card_and_seek_are_separate() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut app = App::with_library(Library::default(), None, None);
    app.deck.song = Some(sample_song("one", "A", "pop"));
    app.deck.duration = 180.;
    let mut click = |pos: Pos2| {
        for state in [None, Some(true), Some(false)] {
            let mut input = RawInput {
                screen_rect: Some(rect(0., 0., 890., 610.)),
                ..Default::default()
            };
            input.events.push(Event::PointerMoved(pos));
            if let Some(pressed) = state {
                input.events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                })
            }
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default()
                    .show(ctx, |ui| app.transport(ui, 890.))
                    .inner
            });
        }
        app.lyrics.open
    };
    assert!(!click(pos2(414., 117.)));
    assert!(click(pos2(330., 88.)));
    assert!(!click(pos2(270., 105.)));
}

#[test]
fn navigation_fades_only_on_view_changes() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut app = App::with_library(Library::default(), None, None);
    let song = sample_song("sample", "A", "pop");
    app.deck.enqueue(song.clone(), false);
    app.deck.song = Some(song);
    let frame = |app: &mut App, time: f64| {
        let input = RawInput {
            time: Some(time),
            screen_rect: Some(rect(0., 0., 890., 610.)),
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| app.render(ctx));
        let has = |label: &str| {
            out.shapes.iter().find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == label => Some(t.opacity_factor),
                _ => None,
            })
        };
        (
            has("All tracks"),
            has("LYRICS    /    LRCLIB"),
            has("Cadence"),
        )
    };
    frame(&mut app, 0.);
    app.lyrics.open = true;
    frame(&mut app, 0.01);
    let (old, new, toolbar) = frame(&mut app, 0.09);
    assert!((old.unwrap() - 0.5).abs() < 0.01);
    assert!((new.unwrap() - 0.5).abs() < 0.01);
    assert_eq!(toolbar, Some(1.));
    app.lyrics.open = false;
    let (library, lyrics, _) = frame(&mut app, 0.10);
    assert!(library.unwrap() > 0.4 && lyrics.unwrap() < 0.6);
    assert_eq!(frame(&mut app, 0.21).1, None);
    assert!(!app.animations.page.active());
    app.view.invalidate();
    frame(&mut app, 0.22);
    assert!(!app.animations.page.active());
    app.view.go(Page::Queue);
    frame(&mut app, 0.24);
    assert!(app.animations.page.active());
    app.lib.reduced_motion = true;
    app.lyrics.open = true;
    assert_eq!(frame(&mut app, 0.25).1, Some(1.));
    assert!(!app.animations.page.active());
}

#[test]
#[ignore = "requires isolated silent MP3 fixtures and audio output"]
fn crossfade_playback() {
    let mut songs = vec![];
    for msg in scan(vec![music_dir()]) {
        if let Scan::Batch(s) = msg {
            songs.extend(s)
        }
    }
    let mut deck = Deck {
        volume: 0.25,
        ..Default::default()
    };
    deck.play(&songs, 0);
    deck.seek(deck.duration - 3.);
    let deadline = Instant::now() + Duration::from_secs(3);
    while deck.time() < deck.duration - 5. && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10))
    }
    deck.repeat = 2;
    deck.advance_playback();
    assert_eq!(deck.pos, 0);
    deck.repeat = 0;
    deck.advance_playback();
    assert_eq!(deck.pos, 1);
    assert!(deck.fading.is_some() && deck.playing());
    deck.toggle(&songs);
    assert!(deck.fading.as_ref().unwrap().is_paused() && !deck.playing());
    deck.muted = true;
    deck.gain();
    assert_eq!(deck.fading.as_ref().unwrap().volume(), 0.);
    assert_eq!(deck.player.as_ref().unwrap().volume(), 0.);
    deck.toggle(&songs);
    deck.seek(1.);
    assert!(deck.fading.is_none());
    deck.mixer.smooth_skips = true;
    deck.step(false, false);
    assert_eq!(deck.pos, 2);
    assert!(deck.fading.is_some());
    std::thread::sleep(Duration::from_millis(800));
    deck.advance_playback();
    assert!(deck.fading.is_none());
    assert_eq!(deck.pos, 2);
    deck.mixer.enabled = false;
    deck.step(false, false);
    assert_eq!(deck.pos, 3);
    assert!(deck.fading.is_none());
}

#[test]
fn title_bar_preferences_and_playlist_dialog() {
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut app = App::with_library(Library::default(), None, None);
    app.read_only = true;
    let frame = |app: &mut App, events: Vec<Event>| {
        let input = RawInput {
            screen_rect: Some(rect(0., 0., 890., 610.)),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| app.render(ctx))
    };
    let click = |app: &mut App, pos: Pos2| {
        for pressed in [true, false] {
            frame(
                app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::default(),
                    },
                ],
            );
        }
    };
    frame(&mut app, vec![]);
    click(&mut app, pos2(725., 31.));
    click(&mut app, pos2(686., 31.));
    assert!(app.lib.dark && app.lib.reduced_motion);
    app.dialog = Some(Dialog::Name(None, None));
    frame(&mut app, vec![]);
    let output = frame(&mut app, vec![]);
    let button = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() / 2.),
                _ => None,
            })
            .unwrap()
    };
    let create = button("Create playlist");
    assert!((button("Cancel").y - create.y).abs() < 1.);
    click(&mut app, create);
    assert!(app.dialog.is_some() && app.lib.playlists.is_empty());
    frame(&mut app, vec![Event::Text("Evening".into())]);
    click(&mut app, create);
    assert!(app.dialog.is_none());
    assert_eq!(app.lib.playlists[0].name, "Evening");
}
