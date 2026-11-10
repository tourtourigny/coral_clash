//! The client against a real PostgREST and the real migrations. `supabase/tests/run.sh` starts
//! them in Docker and sets the environment; without it this test does nothing.

use coral_online::{Client, Config, Error, Session};
use futures_lite::future::block_on;

fn client(token: &str, user: &str) -> Client {
    let rest_url = std::env::var("CORAL_TEST_REST_URL").unwrap();
    let config = Config {
        rest_url,
        auth_url: "http://unused.invalid".into(),
        key: "unused".into(),
    };
    Client::with_session(
        config,
        Session {
            access_token: std::env::var(token).unwrap(),
            refresh_token: "unused".into(),
            expires_at: 4_102_444_800,
            user_id: std::env::var(user).unwrap(),
        },
    )
}

#[test]
fn two_teammates_share_bots_without_overwriting_each_other() {
    if std::env::var("CORAL_TEST_REST_URL").is_err() {
        eprintln!("skipped: run supabase/tests/run.sh to test against PostgREST");
        return;
    }
    let code = std::env::var("CORAL_TEST_CODE").unwrap();
    let erin = client("CORAL_TEST_TOKEN_A", "CORAL_TEST_USER_A");
    let finn = client("CORAL_TEST_TOKEN_B", "CORAL_TEST_USER_B");
    block_on(async {
        assert_eq!(
            erin.join_team("NOPE-NOPE", "Erin").await,
            Err(Error::WrongCode)
        );
        let team = erin
            .join_team(&code.to_lowercase().replace('-', ""), "Erin")
            .await
            .unwrap();
        assert_eq!(team.name, "Anemones");
        assert_eq!(erin.my_teams().await.unwrap(), vec![team.clone()]);

        let created = erin.create_bot(&team.id, "reefer", "v1").await.unwrap();
        assert_eq!(
            erin.create_bot(&team.id, "reefer", "again").await,
            Err(Error::NameTaken)
        );

        finn.join_team(&code, "Finn").await.unwrap();
        let bots = finn.team_bots(&team.id).await.unwrap();
        let names: Vec<&str> = bots.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["Brute", "Drifter", "Pearl Diver", "reefer"]);
        let drifter = &bots[1];
        assert_eq!(drifter.saved_by_name.as_deref(), Some("Coral Clash"));
        assert_eq!(
            drifter.code.as_deref(),
            Some(include_str!("../../../bots/level1_drifter.py"))
        );
        let reefer = &bots[3];
        assert_eq!(reefer.version_id, Some(created.version_id));
        assert_eq!(reefer.code.as_deref(), Some("v1"));
        assert_eq!(reefer.saved_by_name.as_deref(), Some("Erin"));

        // Both edit version 1; Finn saves first, so Erin's save is refused.
        let finns = finn
            .save_bot(
                &created.bot_id,
                Some(created.version_id),
                "v2 by Finn",
                Some("faster"),
            )
            .await
            .unwrap();
        assert_eq!(
            erin.save_bot(
                &created.bot_id,
                Some(created.version_id),
                "v2 by Erin",
                None
            )
            .await,
            Err(Error::Conflict {
                latest: Some(finns.version_id)
            })
        );
        assert_eq!(
            erin.version_code(finns.version_id).await.unwrap(),
            "v2 by Finn"
        );
        let history = erin.history(&created.bot_id).await.unwrap();
        let savers: Vec<&str> = history.iter().map(|v| v.saved_by_name.as_str()).collect();
        assert_eq!(savers, ["Finn", "Erin"]);
        assert_eq!(history[0].note.as_deref(), Some("faster"));

        // Erin overwrites on purpose by saving on top of the latest version.
        erin.save_bot(&created.bot_id, Some(finns.version_id), "v3 by Erin", None)
            .await
            .unwrap();
        let bots = finn.team_bots(&team.id).await.unwrap();
        assert_eq!(bots[3].code.as_deref(), Some("v3 by Erin"));

        finn.rename_bot(&created.bot_id, "reef king").await.unwrap();
        assert_eq!(
            finn.rename_bot(&created.bot_id, "Drifter").await,
            Err(Error::NameTaken)
        );
        let names: Vec<String> = erin
            .team_bots(&team.id)
            .await
            .unwrap()
            .into_iter()
            .map(|b| b.name)
            .collect();
        assert!(names.contains(&"reef king".to_string()), "{names:?}");

        finn.leave_team(&team.id).await.unwrap();
        assert!(finn.my_teams().await.unwrap().is_empty());
        assert!(finn.team_bots(&team.id).await.unwrap().is_empty());
    });
}
