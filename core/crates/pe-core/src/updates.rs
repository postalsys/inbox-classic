//! Whether a newer version of the app is out, for the Windows app installed by its installer (the Mac has Sparkle,
//! Linux its package managers, the Microsoft Store its own updates). GitHub's address of the latest release redirects
//! to the release's tag: the version is read off that redirect, never off a page, and nothing is downloaded. The user
//! downloads the installer from the release page themselves.

use std::time::Duration;

use pe_net::http::{Request, send};

use crate::{Core, Event, Result};

/// The latest release; GitHub answers with a redirect to `/releases/tag/v<version>`
const LATEST: &str = "https://github.com/postalsys/inbox-classic/releases/latest";

/// The page of the release of `version`, where its installer is downloaded
pub fn release_page(version: &str) -> String {
    format!("https://github.com/postalsys/inbox-classic/releases/tag/v{version}")
}

/// How long a check by itself waits after the last one
const INTERVAL: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateState {
    /// This is the newest version
    Current,
    /// A newer version is out
    Available,
    /// The check did not get an answer
    Failed,
}

/// What a check found
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCheck {
    pub state: UpdateState,
    /// The newest version, for `Available` and `Current`; empty for `Failed`
    pub version: String,
    /// Whether the app says so: always after Help > Check for Updates; after a check by itself only for a newer
    /// version it did not tell of before
    pub tell: bool,
}

/// A check's answer: whether the user asked for it, and the newest version or why not
pub(crate) type Answer = (bool, std::result::Result<String, String>);

/// The version `x.y.z` as numbers; None for anything else (a pre-release, a tag of another kind)
fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.split('.');
    let mut next = || -> Option<u64> {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) || part.len() > 9 {
            return None;
        }
        part.parse().ok()
    };
    let version = (next()?, next()?, next()?);
    parts.next().is_none().then_some(version)
}

/// The version a redirect to the latest release names: `.../releases/tag/v1.2.3`
pub(crate) fn version_of_location(location: &str) -> Option<String> {
    let path = location.split(['?', '#']).next()?;
    let (_, tag) = path.rsplit_once("/releases/tag/")?;
    let version = tag.strip_prefix('v')?;
    parse_version(version).map(|_| version.to_string())
}

/// Whether `latest` is newer than `current`
pub(crate) fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

/// Whether a check by itself is due, `last` the start of the one before (a clock set back counts as due)
pub(crate) fn due(now: u64, last: Option<u64>) -> bool {
    last.is_none_or(|last| now < last || now - last >= INTERVAL)
}

/// The newest version, as `url` (GitHub's latest release) redirects to it; `plain_http` for a test server only
pub(crate) async fn latest(url: &str, plain_http: bool) -> std::result::Result<String, String> {
    let request = Request {
        max_response: 64 << 10,
        plain_http,
        ..Request::get(url, Duration::from_secs(30))
    };
    let response = send(request).await.map_err(|error| error.to_string())?;
    if !(300..400).contains(&response.status) {
        return Err(format!("HTTP {}", response.status));
    }
    response
        .header("location")
        .and_then(version_of_location)
        .ok_or_else(|| "no release named".to_string())
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Core {
    /// Whether the app checks for a new version by itself, once a day (Options' "Check for updates automatically")
    pub fn checks_for_updates(&self) -> Result<bool> {
        Ok(self.store().checks_for_updates()?)
    }

    pub fn set_checks_for_updates(&self, on: bool) -> Result<()> {
        Ok(self.store().set_checks_for_updates(on)?)
    }

    /// Asks for the latest release in the background: [`Event::UpdateChecked`] follows with the request this
    /// returns. `asked`: Help > Check for Updates, at once and whatever the setting; otherwise only while the setting
    /// is on and a day after the check before, and None when it is not due.
    pub fn update_check_start(&self, asked: bool) -> Result<Option<u64>> {
        let now = now();
        {
            let store = self.store();
            if !asked && (!store.checks_for_updates()? || !due(now, store.updates_checked_at()?)) {
                return Ok(None);
            }
            store.set_updates_checked_at(now)?;
        }
        let (url, plain_http) = match self.updates_url() {
            Some(url) => (url, true),
            None => (LATEST.to_string(), false),
        };
        let request = self.next_request.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let work = async move { (asked, latest(&url, plain_http).await) };
        self.updates
            .start(self.runtime()?, request, work, self.events.clone(), |request| {
                Event::UpdateChecked { request }
            });
        Ok(Some(request))
    }

    /// What a check found, once it is done and once; None while it runs or for an unknown request. A newer version
    /// it tells of is remembered, so a check by itself tells of each version once.
    pub fn update_check_result(&self, request: u64) -> Option<UpdateCheck> {
        let (asked, answer) = self.updates.take(request)?;
        let Ok(version) = answer else {
            return Some(UpdateCheck {
                state: UpdateState::Failed,
                version: String::new(),
                tell: asked,
            });
        };
        if !is_newer(&version, crate::VERSION) {
            return Some(UpdateCheck {
                state: UpdateState::Current,
                version,
                tell: asked,
            });
        }
        let store = self.store();
        let told = store.update_told().ok().flatten();
        let tell = asked || told.as_deref() != Some(version.as_str());
        if tell {
            let _ = store.set_update_told(&version);
        }
        Some(UpdateCheck {
            state: UpdateState::Available,
            version,
            tell,
        })
    }

    /// Checks ask `url` (`http://` too) in place of GitHub: for tests, from the command line only
    pub fn set_updates_url(&self, url: &str) {
        *self.updates_url.lock().unwrap_or_else(|p| p.into_inner()) = Some(url.to_string());
    }

    fn updates_url(&self) -> Option<String> {
        self.updates_url.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_comes_from_the_tag_of_the_redirect() {
        let at = "https://github.com/postalsys/inbox-classic/releases/tag/v0.30.0";
        assert_eq!(version_of_location(at).as_deref(), Some("0.30.0"));
        assert_eq!(
            version_of_location("/postalsys/inbox-classic/releases/tag/v1.2.3?x=1").as_deref(),
            Some("1.2.3")
        );
        for not in [
            "https://github.com/postalsys/inbox-classic/releases",
            "https://github.com/postalsys/inbox-classic/releases/tag/0.30.0",
            "https://github.com/postalsys/inbox-classic/releases/tag/v0.30.0-beta.1",
            "https://github.com/postalsys/inbox-classic/releases/tag/v0.30",
            "https://github.com/postalsys/inbox-classic/releases/tag/v0.30.0/evil",
            "https://github.com/postalsys/inbox-classic/releases/tag/v+1.2.3",
        ] {
            assert_eq!(version_of_location(not), None, "{not}");
        }
    }

    #[test]
    fn newer_compares_numbers_not_text() {
        assert!(is_newer("0.30.0", "0.29.1"));
        assert!(is_newer("0.29.10", "0.29.9"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(!is_newer("0.29.1", "0.29.1"));
        assert!(!is_newer("0.29.0", "0.29.1"));
        assert!(!is_newer("garbage", "0.29.1"));
    }

    #[test]
    fn a_check_by_itself_is_due_once_a_day() {
        assert!(due(1000, None));
        assert!(!due(1000 + INTERVAL - 1, Some(1000)));
        assert!(due(1000 + INTERVAL, Some(1000)));
        // the clock set back
        assert!(due(500, Some(1000)));
    }

    /// A server on loopback that answers every request with a redirect to the release `tag`
    fn github(tag: &'static str) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/releases/latest", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf);
                let answer = format!(
                    "HTTP/1.1 302 Found\r\nLocation: https://github.com/postalsys/inbox-classic/releases/tag/{tag}\r\n\
                     Content-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(answer.as_bytes());
            }
        });
        url
    }

    fn checked(core: &Core, events: &std::sync::mpsc::Receiver<Event>, request: u64) -> UpdateCheck {
        let until = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            let left = until.saturating_duration_since(std::time::Instant::now());
            match events.recv_timeout(left) {
                Ok(Event::UpdateChecked { request: done }) if done == request => break,
                Ok(_) => {}
                Err(_) => panic!("no UpdateChecked"),
            }
        }
        core.update_check_result(request).unwrap()
    }

    #[test]
    fn a_newer_release_is_told_once_by_itself_and_always_when_asked() {
        let dir = pe_testkit::TempDir::new("core-updates");
        let (core, _inbox, events) = crate::list_load::tests::opened(&dir, 0);
        core.set_updates_url(&github("v999.0.0"));

        let request = core.update_check_start(false).unwrap().unwrap();
        let found = checked(&core, &events, request);
        assert_eq!(found.state, UpdateState::Available);
        assert_eq!(found.version, "999.0.0");
        assert!(found.tell);
        assert_eq!(
            release_page(&found.version),
            "https://github.com/postalsys/inbox-classic/releases/tag/v999.0.0"
        );

        // not due again for a day
        assert_eq!(core.update_check_start(false).unwrap(), None);
        // a day later the same version is not told again
        core.store().set_updates_checked_at(1).unwrap();
        let request = core.update_check_start(false).unwrap().unwrap();
        assert!(!checked(&core, &events, request).tell);
        // asked for, it is
        let request = core.update_check_start(true).unwrap().unwrap();
        assert!(checked(&core, &events, request).tell);

        // turned off, no check by itself, but Help > Check for Updates still asks
        core.set_checks_for_updates(false).unwrap();
        core.store().set_updates_checked_at(1).unwrap();
        assert_eq!(core.update_check_start(false).unwrap(), None);
        assert!(core.update_check_start(true).unwrap().is_some());
    }

    #[test]
    fn the_same_version_is_current_and_no_answer_is_a_failure() {
        let dir = pe_testkit::TempDir::new("core-updates-current");
        let (core, _inbox, events) = crate::list_load::tests::opened(&dir, 0);
        core.set_updates_url(&github(concat!("v", env!("CARGO_PKG_VERSION"))));
        let request = core.update_check_start(true).unwrap().unwrap();
        let found = checked(&core, &events, request);
        assert_eq!((found.state, found.tell), (UpdateState::Current, true));
        assert_eq!(found.version, crate::VERSION);

        // nobody listening
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/releases/latest", listener.local_addr().unwrap());
        drop(listener);
        core.set_updates_url(&url);
        let request = core.update_check_start(true).unwrap().unwrap();
        let found = checked(&core, &events, request);
        assert_eq!(
            (found.state, found.tell, found.version.as_str()),
            (UpdateState::Failed, true, "")
        );
    }
}
