use crate::Session;

/// Where a player's session is kept between runs: a JSON file natively, `localStorage` in the
/// browser, or nowhere (tests and throwaway clients).
#[derive(Clone, Debug)]
pub enum SessionStore {
    Memory,
    #[cfg(not(target_arch = "wasm32"))]
    File(std::path::PathBuf),
    #[cfg(target_arch = "wasm32")]
    LocalStorage(String),
}

impl SessionStore {
    /// The default place for this platform. Natively that is `CORAL_SESSION_FILE` when set (so two
    /// copies of the game can play as two teammates on one computer), otherwise
    /// `coral-clash/session.json` in the user's config directory.
    pub fn standard() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            SessionStore::LocalStorage("coral-clash-session".into())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = std::env::var_os("CORAL_SESSION_FILE") {
                return SessionStore::File(path.into());
            }
            let config = std::env::var_os("XDG_CONFIG_HOME")
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
                })
                .or_else(|| std::env::var_os("APPDATA").map(std::path::PathBuf::from));
            match config {
                Some(dir) => SessionStore::File(dir.join("coral-clash").join("session.json")),
                None => SessionStore::Memory,
            }
        }
    }

    pub fn load(&self) -> Option<Session> {
        let text = match self {
            SessionStore::Memory => return None,
            #[cfg(not(target_arch = "wasm32"))]
            SessionStore::File(path) => std::fs::read_to_string(path).ok()?,
            #[cfg(target_arch = "wasm32")]
            SessionStore::LocalStorage(key) => web_sys::window()?
                .local_storage()
                .ok()??
                .get_item(key)
                .ok()??,
        };
        serde_json::from_str(&text).ok()
    }

    /// Keeps `session`, or forgets the stored one when `None`. Failures are ignored: the player
    /// then just signs in again next time.
    pub fn save(&self, session: Option<&Session>) {
        let text = session.and_then(|s| serde_json::to_string(s).ok());
        match self {
            SessionStore::Memory => {}
            #[cfg(not(target_arch = "wasm32"))]
            SessionStore::File(path) => {
                let _ = match text {
                    Some(text) => path
                        .parent()
                        .map_or(Ok(()), std::fs::create_dir_all)
                        .and_then(|()| std::fs::write(path, text)),
                    None => std::fs::remove_file(path),
                };
            }
            #[cfg(target_arch = "wasm32")]
            SessionStore::LocalStorage(key) => {
                if let Some(storage) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    let _ = match text {
                        Some(text) => storage.set_item(key, &text),
                        None => storage.remove_item(key),
                    };
                }
            }
        }
    }
}
