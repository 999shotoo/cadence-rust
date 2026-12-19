use super::*;
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{KillTimer, PostMessageW, SetTimer, WM_PAINT},
};
const TRAY_TIMER: usize = 0x434144;
struct WakeTimer(HWND);
impl WakeTimer {
    fn start(hwnd: HWND) -> Result<Self, String> {
        // Winit's regular redraw requests are suppressed for a hidden window.
        // Post one paint on the owning event loop to tick playback and poll tray commands.
        unsafe extern "system" fn wake(hwnd: HWND, _: u32, _: usize, _: u32) {
            unsafe {
                PostMessageW(hwnd, WM_PAINT, 0, 0);
            }
        }
        if hwnd.is_null() || unsafe { SetTimer(hwnd, TRAY_TIMER, 100, Some(wake)) } == 0 {
            return Err("Background timer unavailable".into());
        }
        Ok(Self(hwnd))
    }
}
impl Drop for WakeTimer {
    fn drop(&mut self) {
        unsafe {
            KillTimer(self.0, TRAY_TIMER);
        }
    }
}

use tray_icon::{
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

#[derive(Default)]
pub struct Background {
    pub hwnd: HWND,
    pub hidden: bool,
    exiting: bool,
    tray: Option<Controls>,
}
struct Controls {
    _timer: WakeTimer,
    icon: TrayIcon,
    song: MenuItem,
    play: MenuItem,
    mute: MenuItem,
    last: Option<(String, bool, bool)>,
}
impl Controls {
    fn new(hwnd: HWND) -> Result<Self, String> {
        let song = MenuItem::new("Cadence", false, None);
        let item = |id: &str, label: &str| MenuItem::with_id(id, label, true, None);
        let play = item("play", "Pause");
        let mute = item("mute", "Mute");
        let menu = Menu::with_items(&[
            &song,
            &PredefinedMenuItem::separator(),
            &item("previous", "Previous track"),
            &play,
            &item("next", "Next track"),
            &mute,
            &PredefinedMenuItem::separator(),
            &item("open", "Open Cadence"),
            &item("exit", "Quit Cadence"),
        ])
        .map_err(|e| e.to_string())?;
        let icon = TrayIconBuilder::new()
            .with_icon(app_icon::tray_icon(32))
            .with_tooltip("Cadence")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(true)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            _timer: WakeTimer::start(hwnd)?,
            icon,
            song,
            play,
            mute,
            last: None,
        })
    }
    fn refresh(&mut self, deck: &Deck) {
        let label = deck.song.as_ref().map_or_else(
            || "Cadence".into(),
            |s| {
                format!("{} — {}", s.title, s.artist)
                    .chars()
                    .take(55)
                    .collect()
            },
        );
        let playing = deck.playing();
        let muted = deck.muted;
        let key = (label, playing, muted);
        if self.last.as_ref() == Some(&key) {
            return;
        }
        self.song.set_text(key.0.replace('&', "&&"));
        let _ = self.icon.set_tooltip(Some(format!("Cadence · {}", key.0)));
        self.play.set_text(if playing { "Pause" } else { "Play" });
        self.mute.set_text(if muted { "Unmute" } else { "Mute" });
        self.last = Some(key);
    }
}

impl App {
    pub(super) fn handle_tray(&mut self, ctx: &Context) {
        if self.background.exiting {
            return;
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self.lib.close_to_tray
            && (self.deck.playing() || self.background.hidden)
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if !self.background.hidden {
                match Controls::new(self.background.hwnd) {
                    Ok(mut tray) => {
                        tray.refresh(&self.deck);
                        self.background.tray = Some(tray);
                        self.background.hidden = true;
                        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                    }
                    Err(e) => self.notice(format!("Could not open the system tray: {e}")),
                }
            }
        }
        if !self.background.hidden {
            return;
        }
        let mut restore = false;
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                match button {
                    MouseButton::Left => restore = true,
                    MouseButton::Middle => self.toggle_playback(),
                    MouseButton::Right => {}
                }
            }
        }
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            match event.id.0.as_str() {
                "open" => restore = true,
                "play" => self.toggle_playback(),
                "previous" => self.deck.step(true, false),
                "next" => self.deck.step(false, false),
                "mute" => {
                    self.deck.muted = !self.deck.muted;
                    self.deck.gain()
                }
                "exit" => {
                    self.background.exiting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    ctx.request_repaint();
                    return;
                }
                _ => {}
            }
        }
        if restore {
            self.background.hidden = false;
            self.background.tray = None;
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            ctx.request_repaint();
        } else if let Some(tray) = &mut self.background.tray {
            tray.refresh(&self.deck)
        }
    }
}
