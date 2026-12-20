use super::support::*;
use serde_json::{Value, json};

type LiveApp = App<CapturingStore, FixedPassword, FileProfileStore>;

async fn run(app: &LiveApp, server: &str, args: &[&str]) -> Result<Value, AppError> {
    let mut argv = vec!["wekan", "--server", server, "--output", "json"];
    argv.extend_from_slice(args);
    let result = app
        .execute(Cli::try_parse_from(argv).unwrap().command)
        .await?;
    let rendered = wekan_cli::output::render_success(OutputFormat::Json, &result);
    Ok(serde_json::from_str::<Value>(&rendered).unwrap()["data"].clone())
}

struct Target<'a> {
    app: &'a LiveApp,
    server: &'a str,
    board: &'a str,
    integration: &'a str,
}
impl Target<'_> {
    async fn command(&self, args: &[&str]) -> Result<Value, AppError> {
        let mut argv = vec!["integration"];
        argv.extend_from_slice(args);
        argv.extend(["--board", self.board]);
        run(self.app, self.server, &argv).await
    }
    async fn detail(&self) -> Value {
        self.command(&["get", self.integration]).await.unwrap()
    }
}

fn assert_stored_secret(integration: &str, field: &str, expected: Option<&str>) {
    // The read projection always omits both fields. Return only a boolean.
    let result = attachment_fixtures::fixture_command(
        "mongodb",
        "mongosh",
        r#"
        const d=db.getSiblingDB('wekan').integrations.findOne({_id:p.id});
        print(JSON.stringify({matches:!!d && (p.expected===null ? !Object.hasOwn(d,p.field) : d[p.field]===p.expected)}));
    "#,
        &json!({"id":integration,"field":field,"expected":expected}),
    );
    assert_eq!(result["matches"], true, "unexpected stored {field} state");
}

#[tokio::test]
#[ignore = "destructive: requires an isolated Wekan v13.65 stack and WEKAN_INTEGRATION_E2E_URL"]
async fn complete_integration_lifecycle_matches_wekan_v13_65() {
    let server = env::var("WEKAN_INTEGRATION_E2E_URL")
        .expect("set WEKAN_INTEGRATION_E2E_URL to an isolated Wekan v13.65 stack");
    let canonical = ServerUrl::parse(&server).unwrap().as_str().to_owned();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let username = format!("wekan_cli_integration_{nonce}");
    let password = format!("Integration-{nonce}!");
    let directory = TestDirectory::new("integration-lifecycle");
    let app = App::with_profile_store(
        ServerSelection::new(Some(server.clone()), Some("default".into()), false),
        CapturingStore::default(),
        FixedPassword(SecretString::from(password.clone())),
        FileProfileStore::at(directory.path().to_owned()),
    );
    let registration = run(
        &app,
        &server,
        &[
            "auth",
            "register",
            "--username",
            &username,
            "--email",
            &format!("{username}@example.test"),
            "--password-stdin",
        ],
    )
    .await
    .unwrap();
    let user_id = registration["user_id"].as_str().unwrap();
    let token = app
        .credential_store()
        .credential
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .3
        .clone();
    let board = run(
        &app,
        &server,
        &["board", "create", "--title", "Integration lifecycle"],
    )
    .await
    .unwrap()["board_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let foreign = run(
        &app,
        &server,
        &["board", "create", "--title", "Other integration board"],
    )
    .await
    .unwrap()["board_id"]
        .as_str()
        .unwrap()
        .to_owned();
    // Register roles before integrations exist so no fixture generates deliveries.
    let (_reader_dir, reader, _) =
        register_live_board_role(&server, &canonical, &token, &board, nonce, "readonly").await;
    let (_normal_dir, normal, _) =
        register_live_board_role(&server, &canonical, &token, &board, nonce, "normal").await;
    let base = Target {
        app: &app,
        server: &server,
        board: &board,
        integration: "",
    };
    assert_eq!(
        base.command(&["list"]).await.unwrap(),
        json!({"board_id":board, "integrations":[]})
    );
    for invalid in ["", "not-a-url", "ftp://example.test/hook"] {
        let error = base
            .command(&["create", "--url", invalid])
            .await
            .unwrap_err();
        assert_eq!(error.details().http_status, Some(400), "{error:?}");
        assert_eq!(
            error.details().server_error.as_deref(),
            Some("invalid-webhook-url")
        );
    }
    assert!(
        base.command(&["list"]).await.unwrap()["integrations"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    // Literal public IP avoids a DNS dependency. URL validation never sends HTTP.
    let created = base
        .command(&[
            "create",
            "--url",
            "https://8.8.8.8/wekan-cli-test",
            "--changed-field",
            "dates",
            "--signing-secret-stdin",
        ])
        .await
        .unwrap();
    let integration = created["integration_id"].as_str().unwrap();
    let target = Target {
        integration,
        ..base
    };
    let defaults = target.detail().await;
    assert_eq!(defaults["enabled"], true);
    assert_eq!(defaults["integration_type"], "outgoing-webhooks");
    assert_eq!(defaults["activities"], json!(["all"]));
    assert_eq!(defaults["title"], Value::Null);
    assert_eq!(defaults["user_id"], user_id);
    assert_eq!(defaults["board_id"], board);
    assert!(defaults.get("token").is_none());
    assert_eq!(defaults["changed_fields"], json!(["dates"]));
    assert!(defaults.get("signing_secret").is_none());
    assert_stored_secret(integration, "signingSecret", Some(&password));
    target
        .command(&["update", integration, "--changed-field", "members"])
        .await
        .unwrap();
    assert_stored_secret(integration, "signingSecret", Some(&password));
    target
        .command(&[
            "update",
            integration,
            "--changed-field",
            "members",
            "--changed-field",
            "listId",
            "--clear-signing-secret",
        ])
        .await
        .unwrap();
    assert_stored_secret(integration, "signingSecret", None);
    // Exercise the raw stdin boundary with a separate input provider for each update.
    for (input, expected) in [("  test-key  ", Some("test-key")), ("   ", None)] {
        let store = CapturingStore::default();
        *store.credential.lock().unwrap() =
            app.credential_store().credential.lock().unwrap().clone();
        let writer = App::with_profile_store(
            ServerSelection::new(Some(server.clone()), Some("default".into()), false),
            store,
            FixedPassword(SecretString::from(input.to_owned())),
            FileProfileStore::at(directory.path().to_owned()),
        );
        if expected.is_some() {
            let created = run(
                &writer,
                &server,
                &[
                    "integration",
                    "create",
                    "--board",
                    &foreign,
                    "--url",
                    "https://8.8.8.8/wekan-cli-test",
                    "--signing-secret-stdin",
                ],
            )
            .await
            .unwrap();
            let id = created["integration_id"].as_str().unwrap();
            assert_stored_secret(id, "signingSecret", expected);
            run(
                &writer,
                &server,
                &["integration", "delete", id, "--board", &foreign, "--yes"],
            )
            .await
            .unwrap();
        }
        run(
            &writer,
            &server,
            &[
                "integration",
                "update",
                integration,
                "--board",
                &board,
                "--signing-secret-stdin",
            ],
        )
        .await
        .unwrap();
        assert_stored_secret(integration, "signingSecret", expected);
    }
    assert_eq!(
        target.detail().await["changed_fields"],
        json!(["members", "listId"])
    );
    target
        .command(&["update", integration, "--clear-changed-fields"])
        .await
        .unwrap();
    assert_eq!(target.detail().await["changed_fields"], json!([]));
    assert_stored_secret(integration, "token", None);
    assert!(defaults["notification_delivery"].is_null());
    assert!(defaults["mattermost_direct_messages"].is_null());
    assert!(defaults["bot"].is_null());
    target.command(&["update", integration, "--notification-delivery", r#"{"webhook":{"text":false,"fields":["standard"],"schedule":"daily","dailyTime":"09:30","timezone":"Africa/Nairobi"}}"#]).await.unwrap();
    let delivery = target.detail().await;
    assert_eq!(delivery["notification_delivery"]["webhook"]["text"], false);
    assert_eq!(
        delivery["notification_delivery"]["webhook"]["daily_time"],
        "09:30"
    );
    let invalid = target
        .command(&[
            "update",
            integration,
            "--notification-delivery",
            r#"{"webhook":{"schedule":"invalid"}}"#,
        ])
        .await
        .unwrap_err();
    assert_eq!(invalid.details().http_status, Some(400));
    assert_eq!(
        target.detail().await["notification_delivery"],
        delivery["notification_delivery"]
    );
    target
        .command(&["update", integration, "--clear-notification-delivery"])
        .await
        .unwrap();
    assert!(target.detail().await["notification_delivery"].is_null());
    super::support::attachment_fixtures::fixture_command(
        "mongodb",
        "mongosh",
        "db.getSiblingDB('wekan').integrations.updateOne({_id:p.id},{$set:{mattermostDirectMessages:true,bot:true}});print('{}');",
        &json!({"id":integration}),
    );
    let flags = target.detail().await;
    assert_eq!(flags["mattermost_direct_messages"], true);
    assert_eq!(flags["bot"], true);
    target
        .command(&["update", integration, "--enabled", "false"])
        .await
        .unwrap();
    assert_eq!(target.detail().await["enabled"], false);
    assert_eq!(
        target.command(&["list"]).await.unwrap()["integrations"],
        json!([target.detail().await])
    );
    let updated = target
        .command(&[
            "update",
            integration,
            "--title",
            "Hook title",
            "--url",
            "https://8.8.4.4/wekan-cli-test",
            "--token-stdin",
            "--activity",
            "createCard",
            "--activity",
            "createCard",
            "--activity",
            "future-event",
        ])
        .await
        .unwrap();
    assert_eq!(
        updated["submitted_fields"],
        json!(["title", "url", "token", "activities"])
    );
    assert!(updated.get("mutation_confirmed").is_none());
    let detail = target.detail().await;
    assert_eq!(detail["title"], "Hook title");
    assert_eq!(detail["url"], "https://8.8.4.4/wekan-cli-test");
    assert_eq!(
        detail["activities"],
        json!(["createCard", "createCard", "future-event"])
    );
    assert!(detail.get("token").is_none());
    assert_stored_secret(integration, "token", Some(&password));
    let added = target
        .command(&[
            "activity",
            "add",
            integration,
            "--activity",
            "future-event",
            "--activity",
            "addComment",
            "--activity",
            "addComment",
        ])
        .await
        .unwrap();
    assert_eq!(
        added["requested_activities"],
        json!(["future-event", "addComment", "addComment"])
    );
    assert_eq!(
        added["activities"],
        json!(["createCard", "createCard", "future-event", "addComment"])
    );
    assert_eq!(added["activities"], target.detail().await["activities"]);
    let removed = target
        .command(&[
            "activity",
            "remove",
            integration,
            "--activity",
            "createCard",
            "--activity",
            "absent",
        ])
        .await
        .unwrap();
    assert_eq!(removed["activities"], json!(["future-event", "addComment"]));
    assert_eq!(removed["activities"], target.detail().await["activities"]);
    target
        .command(&[
            "update",
            integration,
            "--clear-activities",
            "--clear-token",
            "--title",
            "",
        ])
        .await
        .unwrap();
    let cleared = target.detail().await;
    assert_eq!(cleared["activities"], json!([]));
    assert_eq!(cleared["title"], Value::Null);
    assert_stored_secret(integration, "token", None);
    target
        .command(&["update", integration, "--activity", "all"])
        .await
        .unwrap();
    assert_eq!(
        target
            .command(&["activity", "add", integration, "--activity", "createCard"])
            .await
            .unwrap()["activities"],
        json!(["all", "createCard"])
    );
    let unchanged = target.detail().await;
    let empty = target.command(&["update", integration]).await.unwrap();
    assert_eq!(empty["submitted_fields"], json!([]));
    assert_eq!(target.detail().await, unchanged);
    target
        .command(&["update", integration, "--enabled", "true"])
        .await
        .unwrap();
    assert_eq!(target.detail().await["enabled"], true);
    target
        .command(&["update", integration, "--enabled", "false"])
        .await
        .unwrap();

    // Rejected URL validation leaves the other fields from this update unchanged.
    let before = target.detail().await;
    let error = target
        .command(&[
            "update",
            integration,
            "--title",
            "Rejected",
            "--url",
            "not-a-url",
        ])
        .await
        .unwrap_err();
    assert_eq!(error.details().http_status, Some(400));
    assert_eq!(target.detail().await, before);

    for (selected_board, id, native_error, message) in [
        (
            foreign.as_str(),
            "missing-integration",
            "Integration not found",
            "the integration was not found on that Wekan board",
        ),
        (
            foreign.as_str(),
            integration,
            "Integration not found",
            "the integration was not found on that Wekan board",
        ),
        (
            "missing-board",
            integration,
            "Board not found",
            "the Wekan board was not found",
        ),
    ] {
        let scope = Target {
            board: selected_board,
            integration: id,
            ..target
        };
        for args in [
            vec!["get", id],
            vec!["update", id, "--title", "No match"],
            vec!["delete", id, "--yes"],
            vec!["activity", "add", id, "--activity", "all"],
            vec!["activity", "remove", id, "--activity", "all"],
        ] {
            let error = scope.command(&args).await.unwrap_err();
            assert_eq!(error.code(), ErrorCode::NotFound);
            assert_eq!(error.details().http_status, Some(404));
            assert_eq!(error.details().server_error.as_deref(), Some(native_error));
            assert_eq!(error.message(), message);
        }
    }
    assert_eq!(target.detail().await, before);
    for app in [&reader, &normal] {
        let scope = Target { app, ..target };
        let expected = json!({
            "integration_id": integration,
            "board_id": board,
            "enabled": before["enabled"],
            "activities": before["activities"],
        });
        assert_eq!(scope.detail().await, expected);
        assert_eq!(
            scope.command(&["list"]).await.unwrap()["integrations"],
            json!([expected])
        );
    }
    let deleted = target
        .command(&["delete", integration, "--yes"])
        .await
        .unwrap();
    assert!(deleted.get("deletion_requested").is_none());
    assert!(deleted.get("mutation_confirmed").is_none());
    assert!(
        target.command(&["list"]).await.unwrap()["integrations"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        target
            .command(&["get", integration])
            .await
            .unwrap_err()
            .code(),
        ErrorCode::NotFound
    );
    assert_eq!(
        target
            .command(&["delete", integration, "--yes"])
            .await
            .unwrap_err()
            .details()
            .http_status,
        Some(404)
    );
    for board in [&board, &foreign] {
        run(&app, &server, &["board", "delete", board, "--yes"])
            .await
            .unwrap();
    }
}
