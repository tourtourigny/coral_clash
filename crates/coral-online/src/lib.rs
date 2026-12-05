//! Coral Clash teams and bots in Supabase.
//!
//! Players never make accounts: the first call signs in anonymously and the session is kept on
//! the device (a file natively, `localStorage` in the browser). Joining a team with its join code
//! is what gives access to the team's bots; the database's row level security does the rest (see
//! `supabase/migrations`).
//!
//! Every save is a new version. A save names the version it was edited from, and is refused with
//! [`Error::Conflict`] when a teammate saved a newer one in the meantime.

mod store;

use std::sync::{Arc, Mutex};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use store::SessionStore;

/// The Supabase project Coral Clash uses. The publishable key is meant to be public: row level
/// security decides what each player may read and write.
pub const SUPABASE_URL: &str = "https://eivmiiltqoqelpmqffct.supabase.co";
pub const SUPABASE_KEY: &str = "sb_publishable_eUQqifasebPqUmgkl145JA_7YzUpNXR";

/// A session is refreshed when it has less than this many seconds left.
const REFRESH_MARGIN_SECS: u64 = 60;

/// Where the API lives.
#[derive(Clone, Debug)]
pub struct Config {
    /// The PostgREST base URL (`<project>/rest/v1` on Supabase).
    pub rest_url: String,
    /// The Supabase Auth base URL (`<project>/auth/v1`).
    pub auth_url: String,
    pub key: String,
}

impl Config {
    pub fn supabase(project_url: &str, key: &str) -> Self {
        let base = project_url.trim_end_matches('/');
        Self {
            rest_url: format!("{base}/rest/v1"),
            auth_url: format!("{base}/auth/v1"),
            key: key.to_string(),
        }
    }

    /// The Coral Clash project, or the one named by `CORAL_SUPABASE_URL` and `CORAL_SUPABASE_KEY`
    /// when both are set (native only).
    pub fn standard() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        if let (Ok(url), Ok(key)) = (
            std::env::var("CORAL_SUPABASE_URL"),
            std::env::var("CORAL_SUPABASE_KEY"),
        ) {
            return Self::supabase(&url, &key);
        }
        Self::supabase(SUPABASE_URL, SUPABASE_KEY)
    }
}

/// A signed-in anonymous player.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Unix seconds.
    pub expires_at: u64,
    pub user_id: String,
}

impl Session {
    fn fresh(&self, now: u64) -> bool {
        self.expires_at > now + REFRESH_MARGIN_SECS
    }
}

#[derive(Deserialize)]
struct AuthResponse {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
    user: AuthUser,
}

#[derive(Deserialize)]
struct AuthUser {
    id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Team {
    pub id: String,
    pub name: String,
}

/// A team's bot with its latest version.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TeamBot {
    pub bot_id: String,
    pub name: String,
    /// `None` only for a bot whose first version was never saved.
    pub version_id: Option<i64>,
    /// The version's number for this bot (1, 2, 3...); `None` before the numbering migration.
    #[serde(default)]
    pub version_number: Option<i64>,
    pub code: Option<String>,
    pub saved_by_name: Option<String>,
    pub saved_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CreatedBot {
    pub bot_id: String,
    pub version_id: i64,
    #[serde(default)]
    pub version_number: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SavedVersion {
    pub version_id: i64,
    #[serde(default)]
    pub version_number: Option<i64>,
    pub saved_at: String,
}

/// One saved version of a bot, without its code.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct VersionInfo {
    pub version_id: i64,
    #[serde(default)]
    pub version_number: Option<i64>,
    pub note: Option<String>,
    pub saved_by_name: String,
    pub saved_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The request did not get an answer.
    Network(String),
    /// A teammate saved a newer version than the one the edit started from.
    Conflict { latest: Option<i64> },
    /// The team already has a bot with this name.
    NameTaken,
    /// No team has this join code.
    WrongCode,
    /// Any other refusal, with the server's message.
    Server { status: u16, message: String },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Network(e) => write!(f, "no connection: {e}"),
            Error::Conflict { latest: Some(v) } => {
                write!(f, "a teammate saved version {v} since you loaded this bot")
            }
            Error::Conflict { latest: None } => {
                write!(f, "a teammate changed this bot since you loaded it")
            }
            Error::NameTaken => write!(f, "your team already has a bot with this name"),
            Error::WrongCode => write!(f, "no team has this join code"),
            Error::Server { status, message } => write!(f, "{message} (HTTP {status})"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Deserialize)]
struct PostgrestError {
    code: Option<String>,
    message: Option<String>,
    details: Option<String>,
}

/// Turns an error response into an [`Error`].
pub fn parse_error(status: u16, body: &[u8]) -> Error {
    let parsed: Option<PostgrestError> = serde_json::from_slice(body).ok();
    let code = parsed
        .as_ref()
        .and_then(|e| e.code.clone())
        .unwrap_or_default();
    match code.as_str() {
        "PT409" => Error::Conflict {
            latest: parsed
                .as_ref()
                .and_then(|e| e.details.as_deref())
                .and_then(|d| d.parse().ok()),
        },
        "23505" => Error::NameTaken,
        "PT404" => {
            let message = parsed.and_then(|e| e.message).unwrap_or_default();
            if message.contains("join code") {
                Error::WrongCode
            } else {
                Error::Server { status, message }
            }
        }
        _ => Error::Server {
            status,
            message: parsed
                .and_then(|e| e.message)
                .unwrap_or_else(|| String::from_utf8_lossy(body).chars().take(200).collect()),
        },
    }
}

fn now() -> u64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Talks to the API for one player. Cheap to clone; clones share the session.
#[derive(Clone)]
pub struct Client {
    config: Config,
    session: Arc<Mutex<Option<Session>>>,
    store: SessionStore,
}

impl Client {
    /// A client that keeps its session in `store`, starting from whatever the store holds.
    pub fn new(config: Config, store: SessionStore) -> Self {
        let session = store.load();
        Self {
            config,
            session: Arc::new(Mutex::new(session)),
            store,
        }
    }

    /// A client signed in with `session`, kept in memory only.
    pub fn with_session(config: Config, session: Session) -> Self {
        Self {
            config,
            session: Arc::new(Mutex::new(Some(session))),
            store: SessionStore::Memory,
        }
    }

    pub fn session(&self) -> Option<Session> {
        self.session.lock().expect("session lock").clone()
    }

    fn set_session(&self, session: Option<Session>) {
        self.store.save(session.as_ref());
        *self.session.lock().expect("session lock") = session;
    }

    fn post_json(&self, url: String, body: &Value, token: Option<&str>) -> ehttp::Request {
        let mut request = ehttp::Request::post(url, body.to_string().into_bytes());
        self.add_headers(&mut request, token);
        request
    }

    fn add_headers(&self, request: &mut ehttp::Request, token: Option<&str>) {
        request.headers.insert("apikey", &self.config.key);
        request.headers.insert("Content-Type", "application/json");
        request.headers.insert("Accept", "application/json");
        if let Some(token) = token {
            request
                .headers
                .insert("Authorization", format!("Bearer {token}"));
        }
    }

    async fn send(request: ehttp::Request) -> Result<ehttp::Response> {
        ehttp::fetch_async(request).await.map_err(Error::Network)
    }

    async fn authenticate(&self, request: ehttp::Request) -> Result<Session> {
        let response = Self::send(request).await?;
        if !response.ok {
            return Err(parse_error(response.status, &response.bytes));
        }
        let auth: AuthResponse =
            serde_json::from_slice(&response.bytes).map_err(|e| Error::Server {
                status: response.status,
                message: format!("unexpected sign-in answer: {e}"),
            })?;
        let session = Session {
            access_token: auth.access_token,
            refresh_token: auth.refresh_token,
            expires_at: now() + auth.expires_in,
            user_id: auth.user.id,
        };
        self.set_session(Some(session.clone()));
        Ok(session)
    }

    async fn sign_in_anonymously(&self) -> Result<Session> {
        let url = format!("{}/signup", self.config.auth_url);
        self.authenticate(self.post_json(url, &json!({}), None))
            .await
    }

    async fn refresh(&self, session: &Session) -> Result<Session> {
        let url = format!("{}/token?grant_type=refresh_token", self.config.auth_url);
        let body = json!({ "refresh_token": session.refresh_token });
        self.authenticate(self.post_json(url, &body, None)).await
    }

    /// A usable session: the stored one, refreshed when it is about to expire, or a new anonymous
    /// one. A refresh that is refused (the session was revoked) falls back to a new sign-in.
    pub async fn ensure_session(&self) -> Result<Session> {
        match self.session() {
            Some(session) if session.fresh(now()) => Ok(session),
            Some(session) => match self.refresh(&session).await {
                Err(Error::Server { status, .. }) if (400..500).contains(&status) => {
                    self.sign_in_anonymously().await
                }
                other => other,
            },
            None => self.sign_in_anonymously().await,
        }
    }

    /// Forgets the session: the next call signs in as a new anonymous player.
    pub fn sign_out(&self) {
        self.set_session(None);
    }

    /// Calls the REST API, refreshing the session once if the server says it expired.
    async fn rest<T: DeserializeOwned>(
        &self,
        method: ehttp::Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<T> {
        let mut session = self.ensure_session().await?;
        for attempt in 0..2 {
            let mut request = ehttp::Request::get(format!("{}/{path}", self.config.rest_url));
            request.method = method.clone();
            request.body = body
                .as_ref()
                .map(|b| b.to_string().into_bytes())
                .unwrap_or_default();
            self.add_headers(&mut request, Some(&session.access_token));
            let response = Self::send(request).await?;
            if response.status == 401 && attempt == 0 {
                session = self.refresh(&session).await?;
                continue;
            }
            if !response.ok {
                return Err(parse_error(response.status, &response.bytes));
            }
            let bytes = if response.bytes.is_empty() {
                b"null".as_slice()
            } else {
                &response.bytes
            };
            return serde_json::from_slice(bytes).map_err(|e| Error::Server {
                status: response.status,
                message: format!("unexpected answer: {e}"),
            });
        }
        unreachable!("the loop returns on its second attempt")
    }

    async fn rpc<T: DeserializeOwned>(&self, function: &str, args: Value) -> Result<T> {
        self.rest(ehttp::Method::POST, &format!("rpc/{function}"), Some(args))
            .await
    }

    async fn rpc_one<T: DeserializeOwned>(&self, function: &str, args: Value) -> Result<T> {
        let rows: Vec<T> = self.rpc(function, args).await?;
        rows.into_iter().next().ok_or_else(|| Error::Server {
            status: 200,
            message: format!("{function} returned nothing"),
        })
    }

    /// The teams this player has joined.
    pub async fn my_teams(&self) -> Result<Vec<Team>> {
        self.rest(
            ehttp::Method::GET,
            "coral_teams?select=id,name&order=name",
            None,
        )
        .await
    }

    /// Joins the team with this code (any case, with or without the dash).
    pub async fn join_team(&self, code: &str, display_name: &str) -> Result<Team> {
        let name = display_name.trim();
        self.rpc_one(
            "coral_join_team",
            json!({ "code": code, "display_name": if name.is_empty() { None } else { Some(name) } }),
        )
        .await
    }

    pub async fn leave_team(&self, team_id: &str) -> Result<()> {
        let user = self.ensure_session().await?.user_id;
        let _: Value = self
            .rest(
                ehttp::Method::DELETE,
                &format!("coral_team_members?team_id=eq.{team_id}&user_id=eq.{user}"),
                None,
            )
            .await?;
        Ok(())
    }

    /// Every bot of the team with its latest code.
    pub async fn team_bots(&self, team_id: &str) -> Result<Vec<TeamBot>> {
        self.rpc("coral_team_bots", json!({ "team": team_id }))
            .await
    }

    pub async fn create_bot(&self, team_id: &str, name: &str, code: &str) -> Result<CreatedBot> {
        self.rpc_one(
            "coral_create_bot",
            json!({ "team": team_id, "bot_name": name, "source": code }),
        )
        .await
    }

    /// Renames a team bot. Fails with [`Error::NameTaken`] if the team has a bot with that name.
    pub async fn rename_bot(&self, bot_id: &str, name: &str) -> Result<()> {
        let _: Value = self
            .rest(
                ehttp::Method::PATCH,
                &format!("coral_bots?id=eq.{bot_id}"),
                Some(json!({ "name": name })),
            )
            .await?;
        Ok(())
    }

    /// Saves `code` as a new version of the bot. `base_version` is the version the code was
    /// edited from; pass the latest version to overwrite after a [`Error::Conflict`].
    pub async fn save_bot(
        &self,
        bot_id: &str,
        base_version: Option<i64>,
        code: &str,
        note: Option<&str>,
    ) -> Result<SavedVersion> {
        self.rpc_one(
            "coral_save_bot",
            json!({
                "target_bot": bot_id,
                "base_version": base_version,
                "source": code,
                "message": note,
            }),
        )
        .await
    }

    /// The bot's latest 30 versions, newest first.
    pub async fn history(&self, bot_id: &str) -> Result<Vec<VersionInfo>> {
        self.rpc("coral_bot_history", json!({ "target_bot": bot_id }))
            .await
    }

    /// The code of one saved version.
    pub async fn version_code(&self, version_id: i64) -> Result<String> {
        #[derive(Deserialize)]
        struct Row {
            code: String,
        }
        let rows: Vec<Row> = self
            .rest(
                ehttp::Method::GET,
                &format!("coral_bot_versions?id=eq.{version_id}&select=code"),
                None,
            )
            .await?;
        rows.into_iter()
            .next()
            .map(|r| r.code)
            .ok_or_else(|| Error::Server {
                status: 404,
                message: format!("version {version_id} is not in your teams"),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_save_is_a_conflict_naming_the_latest_version() {
        let body = br#"{"code":"PT409","message":"a teammate saved this bot since you loaded it","details":"42","hint":null}"#;
        assert_eq!(parse_error(409, body), Error::Conflict { latest: Some(42) });
    }

    #[test]
    fn known_refusals_get_their_own_errors() {
        let taken =
            br#"{"code":"23505","message":"duplicate key value violates unique constraint"}"#;
        assert_eq!(parse_error(409, taken), Error::NameTaken);
        let wrong = br#"{"code":"PT404","message":"no team has this join code"}"#;
        assert_eq!(parse_error(404, wrong), Error::WrongCode);
        let other = br#"{"code":"42501","message":"you are not in this team"}"#;
        assert_eq!(
            parse_error(403, other),
            Error::Server {
                status: 403,
                message: "you are not in this team".into()
            }
        );
        assert_eq!(
            parse_error(502, b"Bad gateway"),
            Error::Server {
                status: 502,
                message: "Bad gateway".into()
            }
        );
    }

    #[test]
    fn sessions_are_refreshed_shortly_before_they_expire() {
        let session = Session {
            access_token: "a".into(),
            refresh_token: "r".into(),
            expires_at: 1_000,
            user_id: "u".into(),
        };
        assert!(session.fresh(1_000 - REFRESH_MARGIN_SECS - 1));
        assert!(!session.fresh(1_000 - REFRESH_MARGIN_SECS));
    }

    #[test]
    fn project_urls_map_to_the_rest_and_auth_endpoints() {
        let config = Config::supabase("https://abc.supabase.co/", "key");
        assert_eq!(config.rest_url, "https://abc.supabase.co/rest/v1");
        assert_eq!(config.auth_url, "https://abc.supabase.co/auth/v1");
    }
}
