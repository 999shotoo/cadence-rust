use super::*;
use velopack::{UpdateCheck, UpdateManager, VelopackAsset, sources::GithubSource};

#[derive(Default)]
pub struct Updates {
    manager: Option<UpdateManager>,
    state: State,
    worker: Option<mpsc::Receiver<State>>,
    next_check: Option<Instant>,
}
#[derive(Default)]
enum State {
    #[default]
    Idle,
    Checking,
    Downloading,
    Current,
    Ready(Box<VelopackAsset>),
    Error(&'static str),
}
impl Updates {
    pub fn new() -> Self {
        let source = GithubSource::new(env!("CARGO_PKG_REPOSITORY"), None, false);
        let manager = UpdateManager::new(source, None, None).ok();
        Self {
            manager,
            ..Default::default()
        }
    }
    pub fn enabled(&self) -> bool {
        self.manager.is_some()
    }
    pub fn ready(&self) -> bool {
        matches!(self.state, State::Ready(_))
    }
    pub fn status(&self) -> String {
        if !self.enabled() {
            return "Standalone build. Use Setup for updates.".into();
        }
        match &self.state {
            State::Idle => "GitHub Releases".into(),
            State::Checking => "Checking GitHub…".into(),
            State::Downloading => "Downloading update…".into(),
            State::Current => "Up to date".into(),
            State::Ready(asset) => format!("Version {} ready", asset.Version),
            State::Error(reason) => reason.to_string(),
        }
    }
    pub fn action(&self) -> Option<&'static str> {
        if !self.enabled() {
            return None;
        }
        match self.state {
            State::Checking | State::Downloading => None,
            State::Ready(_) => Some("Restart to update"),
            _ => Some("Check for updates"),
        }
    }
    pub fn activate(&mut self, ctx: &Context) {
        let Some(manager) = self.manager.clone() else {
            return;
        };
        if let State::Ready(asset) = &self.state {
            if manager.apply_updates_and_restart(asset.as_ref()).is_err() {
                self.state = State::Error("Restart Cadence to finish updating.")
            }
            return;
        }
        if self.worker.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.worker = Some(rx);
        self.state = State::Checking;
        self.next_check = Some(Instant::now() + Duration::from_secs(24 * 3600));
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let notify = |s| {
                let _ = tx.send(s);
                ctx.request_repaint();
            };
            let outcome = match manager.check_for_updates() {
                Ok(UpdateCheck::UpdateAvailable(info)) => {
                    let asset = &info.TargetFullRelease;
                    if !valid_asset(asset, &manager.get_app_id()) {
                        State::Error("Invalid release metadata.")
                    } else {
                        notify(State::Downloading);
                        match manager.download_updates(&info, None) {
                            Ok(()) => State::Ready(Box::new(info.TargetFullRelease)),
                            Err(_) => State::Error("Download or verification failed."),
                        }
                    }
                }
                Ok(UpdateCheck::NoUpdateAvailable) => State::Current,
                Ok(UpdateCheck::RemoteIsEmpty) => State::Error("No stable release available."),
                Err(_) => State::Error("Could not check GitHub. Try again."),
            };
            notify(outcome);
        });
    }
    pub fn poll(&mut self, ctx: &Context, automatic: bool) -> bool {
        if !self.enabled() {
            return false;
        }
        if let Some(rx) = &self.worker {
            let result = match rx.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Empty) => return false,
                Err(_) => State::Error("Update interrupted. Try again."),
            };
            self.state = result;
            if matches!(self.state, State::Downloading) {
                ctx.request_repaint();
                return false;
            }
            self.worker = None;
            return self.ready();
        }
        if automatic && !self.ready() {
            if let Some(delay) = self
                .next_check
                .and_then(|due| due.checked_duration_since(Instant::now()))
            {
                ctx.request_repaint_after(delay)
            } else {
                self.activate(ctx)
            }
        }
        false
    }
}
fn valid_asset(asset: &VelopackAsset, id: &str) -> bool {
    asset.PackageId == id
        && asset.Size > 0
        && asset.SHA256.len() == 64
        && asset.SHA256.bytes().all(|b| b.is_ascii_hexdigit())
        && asset.FileName.ends_with(".nupkg")
        && !asset.FileName.contains(['/', '\\', ':'])
}

#[cfg(test)]
mod tests {
    use super::*;
    use velopack::{locator::VelopackLocatorConfig, sources::FileSource};
    #[test]
    fn reject_unexpected_assets() {
        let mut asset:VelopackAsset=serde_json::from_str(r#"{"PackageId":"Cadence","Version":"1.2.3","Type":"Full","FileName":"Cadence-1.2.3-full.nupkg","Size":1024}"#).unwrap();
        assert!(!valid_asset(&asset, "Cadence"));
        asset.SHA256 = "a".repeat(64);
        assert!(valid_asset(&asset, "Cadence"));
        assert!(!valid_asset(&asset, "Other"));
        asset.FileName = "../other.nupkg".into();
        assert!(!valid_asset(&asset, "Cadence"));
    }
    #[test]
    #[ignore = "requires a built release directory in CADENCE_TEST_FEED"]
    fn local_feed() {
        let feed = std::env::var_os("CADENCE_TEST_FEED")
            .expect("Set CADENCE_TEST_FEED to the release directory");
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let paths = VelopackLocatorConfig {
            RootAppDir: root.into(),
            PackagesDir: root.join("packages"),
            CurrentBinaryDir: root.join("current"),
            UpdateExePath: root.join("Update.exe"),
            ManifestPath: root.join("current/sq.version"),
            IsPortable: true,
        };
        std::fs::create_dir_all(&paths.CurrentBinaryDir).unwrap();
        std::fs::write(&paths.UpdateExePath, []).unwrap();
        std::fs::write(&paths.ManifestPath,r#"<package><metadata><id>Cadence</id><title>Cadence</title><version>0.0.1</version><channel>win</channel><mainExe>Cadence.exe</mainExe><os>win</os></metadata></package>"#).unwrap();
        let manager = UpdateManager::new(FileSource::new(feed), None, Some(paths)).unwrap();
        let mut updates = Updates {
            manager: Some(manager),
            ..Default::default()
        };
        let ctx = Context::default();
        assert!(!updates.poll(&ctx, false));
        assert!(updates.worker.is_none());
        updates.poll(&ctx, true);
        let deadline = Instant::now() + Duration::from_secs(30);
        while updates.worker.is_some() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
            updates.poll(&ctx, true);
        }
        assert!(updates.ready(), "{}", updates.status());
        let pending = updates
            .manager
            .unwrap()
            .get_update_pending_restart()
            .unwrap();
        assert_eq!(pending.Version, env!("CARGO_PKG_VERSION"));
    }
}
