//! The team section of the bot editor, with the test playing the server: joining with a code,
//! the team's bots, saving with conflict checks, history and leaving.

mod common;

use common::{
    app, editor_text, has_button, paste, press, reply, requests, texts, type_code, type_field,
};
use coral_online::{CreatedBot, Error, SavedVersion, Team, TeamBot, VersionInfo};
use coral_view::{OnlineReply, OnlineRequest, TeamField};

fn team() -> Team {
    Team {
        id: "team-1".into(),
        name: "Anemones".into(),
    }
}

fn reefer(version: i64, code: &str, by: &str) -> TeamBot {
    TeamBot {
        bot_id: "bot-1".into(),
        name: "reefer".into(),
        version_id: Some(version),
        version_number: None,
        code: Some(code.into()),
        saved_by_name: Some(by.into()),
        saved_at: Some("2026-11-10T20:00:00Z".into()),
    }
}

/// Opens the editor, joins Anemones as Erin and receives its one bot at version 3.
fn joined() -> bevy::prelude::App {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    type_field(&mut app, TeamField::Code, "abcd-efgh");
    type_field(&mut app, TeamField::Name, "Erin");
    press(&mut app, "Join team");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Join {
            code: "abcd-efgh".into(),
            name: "Erin".into()
        }]
    );
    reply(&mut app, OnlineReply::Joined(Ok(team())));
    assert_eq!(requests(&mut app), [OnlineRequest::Teams]);
    reply(&mut app, OnlineReply::Teams(Ok(vec![team()])));
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Bots {
            team: "team-1".into()
        }]
    );
    reply(
        &mut app,
        OnlineReply::Bots {
            team: "team-1".into(),
            result: Ok(vec![reefer(3, "v3 code", "Finn")]),
        },
    );
    app
}

#[test]
fn joining_shows_the_team_and_its_bots() {
    let mut app = joined();
    let shown = texts(&mut app);
    assert!(
        shown
            .iter()
            .any(|t| t.starts_with("Team Anemones - you are Erin")),
        "{shown:?}"
    );
    assert!(!has_button(&mut app, "Join team") || shown.iter().any(|t| t == "Anemones bots"));
    press(&mut app, "reefer v3");
    assert_eq!(editor_text(&mut app), "v3 code");
    assert!(has_button(&mut app, "Save to team"));
}

#[test]
fn a_wrong_code_is_explained() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    type_field(&mut app, TeamField::Code, "nope");
    press(&mut app, "Join team");
    requests(&mut app);
    reply(&mut app, OnlineReply::Joined(Err(Error::WrongCode)));
    assert!(
        texts(&mut app)
            .iter()
            .any(|t| t == "no team has this join code.")
    );
}

#[test]
fn a_stale_save_is_refused_and_can_overwrite_on_purpose() {
    let mut app = joined();
    press(&mut app, "reefer v3");
    type_code(&mut app, "my edit");
    press(&mut app, "Save to team");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Save {
            bot: "bot-1".into(),
            base: Some(3),
            code: "my edit".into(),
            note: None,
        }]
    );

    reply(
        &mut app,
        OnlineReply::Saved {
            bot: "bot-1".into(),
            code: "my edit".into(),
            result: Err(Error::Conflict { latest: Some(4) }),
        },
    );
    requests(&mut app);
    assert!(texts(&mut app).iter().any(|t| t.starts_with("Not saved")));
    assert!(has_button(&mut app, "Load theirs"));

    press(&mut app, "Overwrite with mine");
    let sent = requests(&mut app);
    assert!(
        matches!(&sent[..], [OnlineRequest::Save { base: Some(4), code, .. }] if code == "my edit"),
        "{sent:?}"
    );
    reply(
        &mut app,
        OnlineReply::Saved {
            bot: "bot-1".into(),
            code: "my edit".into(),
            result: Ok(SavedVersion {
                version_id: 5,
                version_number: None,
                saved_at: "2026-11-10T20:05:00Z".into(),
            }),
        },
    );
    assert!(has_button(&mut app, "reefer v5"));
    assert!(!has_button(&mut app, "Load theirs"));
}

#[test]
fn loading_theirs_replaces_local_edits() {
    let mut app = joined();
    press(&mut app, "reefer v3");
    type_code(&mut app, "my edit");
    press(&mut app, "Save to team");
    requests(&mut app);
    reply(
        &mut app,
        OnlineReply::Saved {
            bot: "bot-1".into(),
            code: "my edit".into(),
            result: Err(Error::Conflict { latest: Some(4) }),
        },
    );
    requests(&mut app);
    press(&mut app, "Load theirs");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Bots {
            team: "team-1".into()
        }]
    );
    reply(
        &mut app,
        OnlineReply::Bots {
            team: "team-1".into(),
            result: Ok(vec![reefer(4, "Finn's code", "Finn")]),
        },
    );
    assert_eq!(editor_text(&mut app), "Finn's code");
    assert!(has_button(&mut app, "reefer v4"));
}

#[test]
fn a_teammates_save_does_not_touch_local_edits() {
    let mut app = joined();
    press(&mut app, "reefer v3");
    type_code(&mut app, "my edit");
    press(&mut app, "Refresh");
    requests(&mut app);
    reply(
        &mut app,
        OnlineReply::Bots {
            team: "team-1".into(),
            result: Ok(vec![reefer(4, "Finn's code", "Finn")]),
        },
    );
    assert_eq!(editor_text(&mut app), "my edit");
    assert!(has_button(&mut app, "reefer v3 * (newer online)"));
    assert!(
        texts(&mut app)
            .iter()
            .any(|t| t.ends_with("Finn saved a newer one"))
    );
}

#[test]
fn an_example_bot_is_saved_as_a_new_team_bot() {
    let mut app = joined();
    press(&mut app, "basic_pearl_diver");
    type_field(&mut app, TeamField::BotName, "my bot");
    press(&mut app, "Rename");
    press(&mut app, "Save as team bot");
    let sent = requests(&mut app);
    let [OnlineRequest::Create { team, name, code }] = &sent[..] else {
        panic!("{sent:?}");
    };
    assert_eq!((team.as_str(), name.as_str()), ("team-1", "my bot"));
    assert!(code.contains("def decide"));
    reply(
        &mut app,
        OnlineReply::Created {
            team: team.clone(),
            name: name.clone(),
            code: code.clone(),
            result: Ok(CreatedBot {
                bot_id: "bot-2".into(),
                version_id: 7,
                version_number: None,
            }),
        },
    );
    assert!(has_button(&mut app, "my bot v7"));
    assert!(
        texts(&mut app)
            .iter()
            .any(|t| t == "Editing team bot my bot version 7")
    );
}

#[test]
fn an_old_version_comes_back_from_the_history() {
    let mut app = joined();
    press(&mut app, "reefer v3");
    press(&mut app, "History");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::History {
            bot: "bot-1".into()
        }]
    );
    reply(
        &mut app,
        OnlineReply::History {
            bot: "bot-1".into(),
            result: Ok(vec![
                VersionInfo {
                    version_id: 3,
                    version_number: None,
                    note: None,
                    saved_by_name: "Finn".into(),
                    saved_at: "2026-11-10T20:00:00Z".into(),
                },
                VersionInfo {
                    version_id: 2,
                    version_number: None,
                    note: Some("first try".into()),
                    saved_by_name: "Erin".into(),
                    saved_at: "2026-11-10T19:00:00Z".into(),
                },
            ]),
        },
    );
    press(&mut app, "v2  Erin  2026-11-10 19:00 - first try");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Version {
            bot: "bot-1".into(),
            version: 2
        }]
    );
    reply(
        &mut app,
        OnlineReply::Version {
            bot: "bot-1".into(),
            version: 2,
            result: Ok("v2 code".into()),
        },
    );
    assert_eq!(editor_text(&mut app), "v2 code");
    assert!(has_button(&mut app, "reefer v2 * (from history)"));
}

#[test]
fn renaming_a_team_bot_renames_it_for_the_team() {
    let mut app = joined();
    press(&mut app, "reefer v3");
    type_field(&mut app, TeamField::BotName, "reef king");
    press(&mut app, "Rename");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Rename {
            bot: "bot-1".into(),
            name: "reef king".into()
        }]
    );
    reply(
        &mut app,
        OnlineReply::Renamed {
            bot: "bot-1".into(),
            name: "Drifter".into(),
            result: Err(Error::NameTaken),
        },
    );
    assert!(has_button(&mut app, "reefer v3"));
    reply(
        &mut app,
        OnlineReply::Renamed {
            bot: "bot-1".into(),
            name: "reef king".into(),
            result: Ok(()),
        },
    );
    assert!(has_button(&mut app, "reef king v3"));
}

#[test]
fn leaving_removes_the_team_bots() {
    let mut app = joined();
    press(&mut app, "reefer v3");
    press(&mut app, "Leave");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Leave {
            team: "team-1".into()
        }]
    );
    reply(
        &mut app,
        OnlineReply::Left {
            team: "team-1".into(),
            result: Ok(()),
        },
    );
    assert!(!has_button(&mut app, "reefer v3"));
    assert!(texts(&mut app).iter().any(|t| t == "You left Anemones."));
    assert!(
        texts(&mut app)
            .iter()
            .any(|t| t == "Editing level1_drifter.py")
    );
}

/// Answers the history request for reefer with two versions whose database ids (4712, 4719)
/// differ from the numbers players see (1, 2).
fn open_numbered_history(app: &mut bevy::prelude::App) {
    press(app, "History");
    requests(app);
    let version = |id, number, by: &str| VersionInfo {
        version_id: id,
        version_number: Some(number),
        note: None,
        saved_by_name: by.into(),
        saved_at: "2026-11-10T20:00:00Z".into(),
    };
    reply(
        app,
        OnlineReply::History {
            bot: "bot-1".into(),
            result: Ok(vec![version(4719, 2, "Finn"), version(4712, 1, "Erin")]),
        },
    );
}

fn numbered_team() -> bevy::prelude::App {
    let mut app = joined();
    reply(
        &mut app,
        OnlineReply::Bots {
            team: "team-1".into(),
            result: Ok(vec![TeamBot {
                version_id: Some(4719),
                version_number: Some(2),
                ..reefer(4719, "v2 code", "Finn")
            }]),
        },
    );
    press(&mut app, "reefer v2");
    app
}

#[test]
fn versions_are_numbered_per_bot_not_by_database_id() {
    let mut app = numbered_team();
    open_numbered_history(&mut app);
    assert!(has_button(&mut app, "v1  Erin  2026-11-10 20:00"));
    assert!(!texts(&mut app).iter().any(|t| t.contains("4712")));

    type_code(&mut app, "my edit");
    press(&mut app, "Save to team");
    assert!(
        matches!(
            &requests(&mut app)[..],
            [OnlineRequest::Save {
                base: Some(4719),
                ..
            }]
        ),
        "saves still check against the database id"
    );
    reply(
        &mut app,
        OnlineReply::Saved {
            bot: "bot-1".into(),
            code: "my edit".into(),
            result: Ok(SavedVersion {
                version_id: 4800,
                version_number: Some(3),
                saved_at: "2026-11-10T20:05:00Z".into(),
            }),
        },
    );
    assert!(has_button(&mut app, "reefer v3"));
    assert!(texts(&mut app).iter().any(|t| t == "Saved as version 3."));
}

#[test]
fn loading_an_old_version_over_unsaved_edits_asks_first() {
    let mut app = numbered_team();
    type_code(&mut app, "my edit");
    open_numbered_history(&mut app);

    press(&mut app, "v1  Erin  2026-11-10 20:00");
    assert!(
        requests(&mut app).is_empty(),
        "nothing is loaded before confirming"
    );
    assert!(
        texts(&mut app)
            .iter()
            .any(|t| t == "You have unsaved changes. Load v1 and lose them?")
    );
    press(&mut app, "Cancel");
    assert_eq!(editor_text(&mut app), "my edit");
    assert!(!has_button(&mut app, "Load v1 anyway"));

    press(&mut app, "v1  Erin  2026-11-10 20:00");
    press(&mut app, "Load v1 anyway");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Version {
            bot: "bot-1".into(),
            version: 4712
        }]
    );
    reply(
        &mut app,
        OnlineReply::Version {
            bot: "bot-1".into(),
            version: 4712,
            result: Ok("v1 code".into()),
        },
    );
    assert_eq!(editor_text(&mut app), "v1 code");
    assert!(has_button(&mut app, "reefer v1 * (from history)"));

    press(&mut app, "v2  Finn  2026-11-10 20:00");
    assert_eq!(
        requests(&mut app).len(),
        1,
        "an unchanged old version is not unsaved work, so switching again needs no confirmation"
    );
}

#[test]
fn a_pasted_team_code_joins_even_with_words_and_a_line_break_around_it() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    paste(&mut app, Some(TeamField::Code), "Code: abcd-efgh\n");
    type_field(&mut app, TeamField::Name, "Erin");
    press(&mut app, "Join team");
    assert_eq!(
        requests(&mut app),
        [OnlineRequest::Join {
            code: "abcd-efgh".into(),
            name: "Erin".into()
        }]
    );
}

#[test]
fn pasted_code_keeps_its_lines_in_the_editor() {
    let mut app = app();
    press(&mut app, "Bot editor (E)");
    press(&mut app, "level1_drifter");
    type_code(&mut app, "");
    paste(&mut app, None, "def decide(state):\r\n    return PASS\r\n");
    assert_eq!(
        editor_text(&mut app),
        "def decide(state):\n    return PASS\n"
    );
}
