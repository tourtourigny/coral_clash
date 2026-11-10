//! The bridge between the bot editor and the team's online storage. The editor queues
//! [`OnlineRequest`]s and reads [`OnlineReply`]s; [`SupabasePlugin`] answers them over the network.
//! Without the plugin nothing is sent, which is how tests answer requests themselves.

use bevy::prelude::*;
use bevy::tasks::IoTaskPool;
use coral_online::{
    Client, Config, CreatedBot, Result, SavedVersion, SessionStore, Team, TeamBot, VersionInfo,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnlineRequest {
    Teams,
    Join {
        code: String,
        name: String,
    },
    Leave {
        team: String,
    },
    Bots {
        team: String,
    },
    Create {
        team: String,
        name: String,
        code: String,
    },
    Save {
        bot: String,
        base: Option<i64>,
        code: String,
        note: Option<String>,
    },
    History {
        bot: String,
    },
    Version {
        bot: String,
        version: i64,
    },
    Rename {
        bot: String,
        name: String,
    },
}

#[derive(Clone, Debug)]
pub enum OnlineReply {
    Teams(Result<Vec<Team>>),
    Joined(Result<Team>),
    Left {
        team: String,
        result: Result<()>,
    },
    Bots {
        team: String,
        result: Result<Vec<TeamBot>>,
    },
    Created {
        team: String,
        name: String,
        code: String,
        result: Result<CreatedBot>,
    },
    Saved {
        bot: String,
        code: String,
        result: Result<SavedVersion>,
    },
    History {
        bot: String,
        result: Result<Vec<VersionInfo>>,
    },
    Version {
        bot: String,
        version: i64,
        result: Result<String>,
    },
    Renamed {
        bot: String,
        name: String,
        result: Result<()>,
    },
}

/// Requests waiting to be sent and replies waiting to be read.
#[derive(Resource)]
pub struct Online {
    pub outbox: Vec<OnlineRequest>,
    /// Requests sent and not answered yet.
    pub in_flight: usize,
    replies: async_channel::Sender<OnlineReply>,
    inbox: async_channel::Receiver<OnlineReply>,
}

impl Default for Online {
    fn default() -> Self {
        let (replies, inbox) = async_channel::unbounded();
        Self {
            outbox: Vec::new(),
            in_flight: 0,
            replies,
            inbox,
        }
    }
}

impl Online {
    pub fn send(&mut self, request: OnlineRequest) {
        self.in_flight += 1;
        self.outbox.push(request);
    }

    /// Hands a reply to the editor (from the network, or from a test).
    pub fn deliver(&self, reply: OnlineReply) {
        let _ = self.replies.try_send(reply);
    }

    pub(crate) fn next_reply(&mut self) -> Option<OnlineReply> {
        let reply = self.inbox.try_recv().ok()?;
        self.in_flight = self.in_flight.saturating_sub(1);
        Some(reply)
    }

    fn sender(&self) -> async_channel::Sender<OnlineReply> {
        self.replies.clone()
    }
}

/// Sends the editor's requests to Supabase.
pub struct SupabasePlugin {
    pub config: Config,
    pub store: SessionStore,
}

impl Default for SupabasePlugin {
    fn default() -> Self {
        Self {
            config: Config::standard(),
            store: SessionStore::standard(),
        }
    }
}

#[derive(Resource, Clone)]
struct OnlineClient(Client);

impl Plugin for SupabasePlugin {
    fn build(&self, app: &mut App) {
        let client = Client::new(self.config.clone(), self.store.clone());
        let signed_in = client.session().is_some();
        app.init_resource::<Online>()
            .insert_resource(OnlineClient(client))
            .add_systems(Update, dispatch);
        // Players who joined a team before see it straight away; others sign in when they join.
        if signed_in {
            app.world_mut()
                .resource_mut::<Online>()
                .send(OnlineRequest::Teams);
        }
    }
}

fn dispatch(mut online: ResMut<Online>, client: Res<OnlineClient>) {
    for request in std::mem::take(&mut online.outbox) {
        let client = client.0.clone();
        let replies = online.sender();
        IoTaskPool::get()
            .spawn(async move {
                let _ = replies.send(answer(&client, request).await).await;
            })
            .detach();
    }
}

async fn answer(client: &Client, request: OnlineRequest) -> OnlineReply {
    match request {
        OnlineRequest::Teams => OnlineReply::Teams(client.my_teams().await),
        OnlineRequest::Join { code, name } => {
            OnlineReply::Joined(client.join_team(&code, &name).await)
        }
        OnlineRequest::Leave { team } => {
            let result = client.leave_team(&team).await;
            OnlineReply::Left { team, result }
        }
        OnlineRequest::Bots { team } => {
            let result = client.team_bots(&team).await;
            OnlineReply::Bots { team, result }
        }
        OnlineRequest::Create { team, name, code } => {
            let result = client.create_bot(&team, &name, &code).await;
            OnlineReply::Created {
                team,
                name,
                code,
                result,
            }
        }
        OnlineRequest::Save {
            bot,
            base,
            code,
            note,
        } => {
            let result = client.save_bot(&bot, base, &code, note.as_deref()).await;
            OnlineReply::Saved { bot, code, result }
        }
        OnlineRequest::History { bot } => {
            let result = client.history(&bot).await;
            OnlineReply::History { bot, result }
        }
        OnlineRequest::Rename { bot, name } => {
            let result = client.rename_bot(&bot, &name).await;
            OnlineReply::Renamed { bot, name, result }
        }
        OnlineRequest::Version { bot, version } => {
            let result = client.version_code(version).await;
            OnlineReply::Version {
                bot,
                version,
                result,
            }
        }
    }
}
