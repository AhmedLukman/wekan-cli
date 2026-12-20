//! Complete pinned import/export catalogs, using actual server-generated artifacts.
use super::support::{
    attachment_fixtures::fixture_command,
    live::{LiveApp, run},
    *,
};
use clap::CommandFactory;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};

fn choices(path: &[&str], argument: &str) -> Vec<String> {
    let mut root = Cli::command();
    root.build();
    let mut command = &root;
    for part in path {
        command = command.find_subcommand(part).unwrap();
    }
    command
        .get_arguments()
        .find(|a| a.get_id() == argument)
        .unwrap()
        .get_possible_values()
        .into_iter()
        .map(|v| v.get_name().to_owned())
        .collect()
}

async fn artifact(app: &LiveApp, server: &str, args: &[&str]) -> Vec<u8> {
    let cli = Cli::try_parse_from(
        ["wekan", "--server", server, "--output", "raw"]
            .into_iter()
            .chain(args.iter().copied())
            .chain(["--destination", "-"]),
    )
    .unwrap();
    cli.command.validate_output(OutputFormat::Raw).unwrap();
    let success = app
        .execute(cli.command)
        .await
        .unwrap_or_else(|e| panic!("{args:?}: {e:?}"));
    let mut bytes = Vec::new();
    let mut errors = Vec::new();
    write_success(OutputFormat::Raw, success, &mut bytes, &mut errors)
        .await
        .unwrap();
    assert!(errors.is_empty());
    assert!(!bytes.is_empty(), "{args:?}");
    bytes
}

fn archive(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut files = BTreeMap::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).unwrap();
        if entry.is_dir() {
            continue;
        }
        let mut data = Vec::new();
        entry
            .read_to_end(&mut data)
            .expect("each entry must decompress and pass CRC");
        files.insert(entry.name().unwrap().into_owned(), data);
    }
    assert!(!files.is_empty());
    files
}

async fn verify_jira_metadata(
    app: &LiveApp,
    server: &str,
    board: &str,
    input: &Value,
    detail: &Value,
    native: &Value,
    export: &Value,
) {
    let labels = run(app, server, &["board", "label", "list", "--board", board])
        .await
        .unwrap();
    assert_eq!(labels["labels"], detail["labels"]);
    run(app, server, &["board", "member", "list", "--board", board])
        .await
        .unwrap();
    let component = |labels: &Value| {
        labels
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["name"] == "Search")
            .unwrap()
            .clone()
    };
    let stored = component(&detail["labels"]);
    assert_eq!(stored["jira_component"]["lead_display_name"], "Lead");
    assert_eq!(stored["jira_component"]["is_assignee_type_valid"], false);
    let mut metadata = input["jiraProjectComponents"][0].clone();
    metadata.as_object_mut().unwrap().remove("name");
    assert_eq!(component(&native["labels"])["jiraComponent"], metadata);
    assert_eq!(
        export["jiraProjectComponents"],
        input["jiraProjectComponents"]
    );

    let issues = export["issues"].as_array().unwrap();
    let issue = issues
        .iter()
        .find(|i| i["fields"]["summary"] == "[META-1] Imported issue")
        .unwrap();
    assert_eq!(issue["changelog"], input["issues"][0]["changelog"]);
    let fields = &issue["fields"];
    assert_eq!(fields["priority"], json!({"name":"High","id":"20"}));
    assert_eq!(fields["components"], json!([{"name":"Search","id":"11"}]));
    for name in [
        "resolution",
        "creator",
        "votes",
        "watches",
        "progress",
        "aggregateprogress",
        "aggregatetimeoriginalestimate",
        "aggregatetimeestimate",
        "aggregatetimespent",
        "statuscategorychangedate",
    ] {
        assert_eq!(fields[name], input["issues"][0]["fields"][name], "{name}");
    }
    assert_eq!(fields["worklog"]["worklogs"][0]["timeSpentSeconds"], 3600);
    let plain = issues
        .iter()
        .find(|i| i["fields"]["summary"] == "[META-2] No web links")
        .unwrap();
    assert!(plain.get("changelog").is_none());
    assert!(plain["fields"].get("worklog").is_none());

    let project: Value = serde_json::from_slice(
        &artifact(
            app,
            server,
            &["board", "export", board, "--format", "openproject"],
        )
        .await,
    )
    .unwrap();
    let elements = project["_embedded"]["elements"].as_array().unwrap();
    let task = elements
        .iter()
        .find(|e| e["subject"] == fields["summary"])
        .unwrap();
    assert_eq!(task["_links"]["priority"], json!({"title":"High"}));
    assert!(
        elements
            .iter()
            .any(|e| e.pointer("/_links/priority").is_none())
    );
    assert_eq!(
        task["_embedded"]["timeEntries"],
        json!([{
            "_type":"TimeEntry","hours":"PT1H","spentOn":"2026-12-15","comment":{"raw":"Worked"}
        }])
    );
    assert!(
        elements
            .iter()
            .any(|e| e.pointer("/_embedded/timeEntries").is_none())
    );
}

async fn verify_project_imports(app: &LiveApp, server: &str, directory: &Path) {
    let jira: Value = serde_json::from_str(include_str!(
        "../fixtures/requests/imports/v13.65/jira-project.json"
    ))
    .unwrap();
    let mut lists: Value = serde_json::from_str(include_str!(
        "../fixtures/requests/imports/v13.65/mslistsapi.json"
    ))
    .unwrap();
    lists["siteUrl"] = json!("https://sample.sharepoint.com/sites/Imported");
    lists["id"] = json!("02abb988-40fe-4cbf-94c1-22222abcde13");
    for (source, input) in [("jira", jira), ("mslistsapi", lists)] {
        let path = directory.join(format!("{source}-metadata.json"));
        fs::write(&path, input.to_string()).unwrap();
        let imported = run(
            app,
            server,
            &[
                "board",
                "import",
                path.to_str().unwrap(),
                "--source",
                source,
            ],
        )
        .await
        .unwrap();
        let board = imported["board_id"].as_str().unwrap();
        let detail = run(app, server, &["board", "get", board]).await.unwrap();
        assert!(detail["revision"].is_string());
        let native: Value = serde_json::from_slice(
            &artifact(app, server, &["board", "export", board, "--format", "json"]).await,
        )
        .unwrap();
        if source == "jira" {
            let identity = &detail["jira_project_identity"];
            assert_eq!(identity["key"], "META");
            assert_eq!(identity["issue_types"][0]["scope"]["project"]["id"], "108");
            assert_eq!(identity["roles"][0]["role_configurable"], true);
            assert_eq!(
                detail["jira_project_statuses"][0]["issue_type_name"],
                "Task"
            );
            assert!(detail["import_sync_source"].is_null());
            let export: Value = serde_json::from_slice(
                &artifact(app, server, &["board", "export", board, "--format", "jira"]).await,
            )
            .unwrap();
            assert_eq!(
                native["jiraProjectIdentity"],
                input["board"]["projectIdentity"]
            );
            assert_eq!(
                export["board"]["projectIdentity"],
                native["jiraProjectIdentity"]
            );
            for document in [&export, &native] {
                assert_eq!(
                    document["jiraProjectStatuses"],
                    input["jiraProjectStatuses"]
                );
            }
            let issues = export["issues"].as_array().unwrap();
            verify_jira_metadata(app, server, board, &input, &detail, &native, &export).await;
            assert!(
                issues
                    .iter()
                    .any(|issue| issue["remotelinks"] == input["issues"][0]["remotelinks"])
            );
            assert!(
                issues
                    .iter()
                    .any(|issue| issue.get("remotelinks").is_none())
            );
            let cards = native["cards"].as_array().unwrap();
            assert_eq!(cards.len(), 2);
            for card in cards {
                let id = card["_id"].as_str().unwrap();
                let list = card["listId"].as_str().unwrap();
                let links = if card["title"] == "[META-1] Imported issue" {
                    json!([{"url":"https://example.org/document","title":"Document","summary":"Read me","relationship":"links to"}])
                } else {
                    assert_eq!(card["title"], "[META-2] No web links");
                    assert!(card.get("jiraRemoteLinks").is_none());
                    Value::Null
                };
                assert_eq!(card["jiraRemoteLinks"], links);
                if links.is_null() {
                    assert!(card.get("jiraIssueHistory").is_none());
                } else {
                    assert_eq!(
                        card["jiraIssueHistory"][0]["changes"],
                        input["issues"][0]["changelog"]["histories"][0]["items"]
                    );
                }
                for args in [
                    vec!["card", "get", id],
                    vec!["card", "get", id, "--board", board, "--list", list],
                ] {
                    let stored = run(app, server, &args).await.unwrap();
                    assert!(stored["revision"].is_string());
                    assert_eq!(stored["jira_remote_links"], links);
                    let history = &stored["jira_issue_history"];
                    if links.is_null() {
                        assert_eq!(stored.get("jira_issue_history"), Some(&Value::Null));
                    } else {
                        assert_eq!(history[0]["author"], "Reporter");
                        assert_eq!(history[0]["changes"][0]["from_string"], "Open");
                        assert_eq!(history[0]["changes"][0]["field_type"], "jira");
                        assert_eq!(history[1]["id"], "13");
                        assert!(history[1]["created"].is_null());
                    }
                }
            }
        } else {
            assert!(detail["jira_project_identity"].is_null());
            assert!(detail["jira_project_statuses"].is_null());
            assert_eq!(
                detail["import_sync_source"],
                json!({
                    "type":source, "url":input["siteUrl"], "project_key":input["id"]
                })
            );
            assert_eq!(
                native["importSyncSource"],
                json!({
                    "type":source, "url":input["siteUrl"], "projectKey":input["id"]
                })
            );
        }
        run(app, server, &["board", "delete", board, "--yes"])
            .await
            .unwrap();
    }
}

#[tokio::test]
#[ignore = "destructive: requires a fresh isolated Wekan v13.65 stack and WEKAN_CATALOG_E2E_URL"]
async fn every_native_import_export_and_chart_format_matches_wekan_v13_65() {
    let server =
        env::var("WEKAN_CATALOG_E2E_URL").expect("set WEKAN_CATALOG_E2E_URL to an isolated stack");
    // Mass export selects the caller's memberships even when boards are public.
    // Its native authToken alternative does not make authentication optional.
    let anonymous = reqwest::Client::new()
        .get(format!(
            "{}/api/export-all-boards/wekan",
            server.trim_end_matches('/')
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(anonymous.status(), 401);
    assert_eq!(
        anonymous.json::<Value>().await.unwrap(),
        json!({"error":"Unauthorized"})
    );
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let directory = TestDirectory::new("native-catalog");
    let app = App::with_profile_store(
        ServerSelection::new(Some(server.clone()), Some("default".into()), false),
        CapturingStore::default(),
        FixedPassword(SecretString::from(format!("Catalog-{nonce}!"))),
        FileProfileStore::at(directory.path().to_owned()),
    );
    let user = run(
        &app,
        &server,
        &[
            "auth",
            "register",
            "--username",
            &format!("catalog_{nonce}"),
            "--password-stdin",
        ],
    )
    .await
    .unwrap();
    verify_project_imports(&app, &server, directory.path()).await;
    let made = run(
        &app,
        &server,
        &["board", "create", "--title", "Catalog board"],
    )
    .await
    .unwrap();
    let board = made["board_id"].as_str().unwrap();
    let lane = made["default_swimlane_id"].as_str().unwrap();
    let made_list = run(
        &app,
        &server,
        &["list", "create", "--board", board, "--title", "Todo"],
    )
    .await
    .unwrap();
    let list = made_list["list_id"].as_str().unwrap();
    let made_card = run(
        &app,
        &server,
        &[
            "card",
            "create",
            "--board",
            board,
            "--list",
            list,
            "--swimlane-id",
            lane,
            "--title",
            "Catalog card",
        ],
    )
    .await
    .unwrap();
    let card = made_card["card_id"].as_str().unwrap();
    for auth in [None, Some("--auth-token-query")] {
        let mut args = vec!["board", "export-all", "--board", board, "--format", "wekan"];
        if let Some(auth) = auth {
            args.push(auth);
        }
        let files = archive(&artifact(&app, &server, &args).await);
        assert_eq!(files.len(), 1);
        let document: Value = serde_json::from_slice(files.values().next().unwrap()).unwrap();
        assert_eq!(document["_id"], board);
        assert!(
            document["cards"]
                .as_array()
                .unwrap()
                .iter()
                .any(|value| value["_id"] == card)
        );
    }
    run(
        &app,
        &server,
        &[
            "card",
            "update",
            card,
            "--board",
            board,
            "--list",
            list,
            "--due-at",
            "2026-11-01T12:00:00Z",
        ],
    )
    .await
    .unwrap();

    let formats = choices(&["board", "export"], "format");
    assert_eq!(formats.len(), 75);
    let mut exported = BTreeMap::new();
    for format in formats {
        let bytes = artifact(
            &app,
            &server,
            &["board", "export", board, "--format", &format],
        )
        .await;
        if bytes.starts_with(b"PK") {
            archive(&bytes);
        }
        if format == "pdf" {
            assert!(bytes.starts_with(b"%PDF-"));
            assert!(bytes.windows(5).any(|w| w == b"%%EOF"));
        }
        if format == "ics" {
            let text = std::str::from_utf8(&bytes).unwrap();
            assert!(text.contains("BEGIN:VEVENT"));
            assert!(text.contains("Catalog card"));
        }
        let file = directory.path().join(format!("export-{format}.artifact"));
        fs::write(&file, bytes).unwrap();
        exported.insert(format, file);
    }
    let mass_formats = choices(&["board", "export-all"], "format");
    assert_eq!(mass_formats.len(), 71);
    for (index, format) in mass_formats.into_iter().enumerate() {
        if matches!(format.as_str(), "csv" | "scsv" | "tsv") {
            // Verify exported rows as an ordinary board member.
            let token = app
                .credential_store()
                .credential
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .3
                .clone();
            let canonical = ServerUrl::parse(&server).unwrap().as_str().to_owned();
            let (_actor_dir, actor, _) = register_live_board_role(
                &server,
                &canonical,
                &token,
                board,
                nonce + 100 + index as u128,
                "normal",
            )
            .await;
            let bytes = artifact(
                &actor,
                &server,
                &["board", "export-all", "--board", board, "--format", &format],
            )
            .await;
            let files = archive(&bytes);
            assert_eq!(files.len(), 1);
            let report = std::str::from_utf8(files.values().next().unwrap()).unwrap();
            assert!(report.contains("Catalog card"), "{format}: {report}");
            continue;
        }
        let bytes = artifact(
            &app,
            &server,
            &["board", "export-all", "--board", board, "--format", &format],
        )
        .await;
        let files = archive(&bytes);
        if format == "excel" {
            assert!(files.contains_key("xl/workbook.xml"));
        } else {
            assert_eq!(
                files.len(),
                1,
                "one selected board in {format}: {:?}",
                files.keys()
            );
        }
    }

    let sources = choices(&["board", "import"], "source");
    assert_eq!(sources.len(), 106);
    assert_eq!(sources, choices(&["board", "import-upload"], "source"));
    for source in sources {
        let format = match source.as_str() {
            "wekan" => "json",
            "excel" => "xlsx",
            "mail" => "mbox",
            "ical" => "ics",
            "evernote" => "enex",
            other => other,
        };
        let extension = match source.as_str() {
            "googletakeout" | "slack" | "sandstormwekan" | "sandstormwordpress"
            | "sandstormgogs" | "substack" => "zip",
            "whatsapp" => "txt",
            _ => "json",
        };
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/requests/imports/v13.65")
            .join(format!("{source}.{extension}"));
        let file = exported.get(format).unwrap_or(&fixture);
        let mut args = vec![
            "board",
            "import",
            file.to_str().unwrap(),
            "--source",
            &source,
        ];
        if matches!(
            source.as_str(),
            "vikunja" | "fizzy" | "rocketchat" | "onenote" | "outlook"
        ) {
            args.extend(["--input-format", "zip"]);
        }
        let uploaded = run(
            &app,
            &server,
            &[
                "board",
                "import-upload",
                file.to_str().unwrap(),
                "--source",
                &source,
            ],
        )
        .await
        .unwrap();
        assert_eq!(
            uploaded["size"].as_u64(),
            Some(fs::metadata(file).unwrap().len())
        );
        assert_eq!(uploaded["upload_id"].as_str().unwrap().len(), 32);
        if matches!(source.as_str(), "telegram" | "discord") {
            // ZIP and plain JSON are both valid for these sources.
            let zip = fixture.with_extension("zip");
            let archive = zip.to_str().unwrap();
            let staged = run(
                &app,
                &server,
                &["board", "import-upload", archive, "--source", &source],
            )
            .await
            .unwrap();
            assert_eq!(
                staged["size"].as_u64(),
                Some(fs::metadata(&zip).unwrap().len())
            );
            let archive_result = run(
                &app,
                &server,
                &["board", "import", archive, "--source", &source],
            )
            .await
            .unwrap();
            let imported = archive_result["board_id"].as_str().unwrap();
            let cards = run(&app, &server, &["card", "list", "--board", imported])
                .await
                .unwrap();
            assert!(!cards["cards"].as_array().unwrap().is_empty());
            run(&app, &server, &["board", "delete", imported, "--yes"])
                .await
                .unwrap();
        }
        let result = run(&app, &server, &args).await;
        let result = result.unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let imported = result["board_id"].as_str().unwrap();
        let detail = run(&app, &server, &["board", "get", imported])
            .await
            .unwrap();
        assert_eq!(detail["board_id"], imported);
        let saved = run(&app, &server, &["card", "list", "--board", imported])
            .await
            .unwrap();
        let lists = run(&app, &server, &["list", "list", "--board", imported])
            .await
            .unwrap();
        assert!(
            !lists["lists"].as_array().unwrap().is_empty(),
            "{source}: {lists}"
        );
        assert!(
            saved["cards"].as_array().unwrap().iter().any(|c| {
                let title = c["title"].as_str().unwrap();
                title
                    == match source.as_str() {
                        "ical" => "Catalog card (due)",
                        "slack" | "rocketchat" => "#catalog-card",
                        "sandstormsandchat" => "Catalog board",
                        "htmlsite" => "index",
                        _ => "Catalog card",
                    }
            }),
            "{source}: {saved}"
        );
        run(&app, &server, &["board", "delete", imported, "--yes"])
            .await
            .unwrap();
    }

    // Source-normalized native Scrum metadata, including snapshots and daily history.
    let mut transfer: Value = serde_json::from_str(include_str!(
        "../fixtures/responses/exports/v13.65/scrum-transfer.json"
    ))
    .unwrap();
    let mut serialized = serde_json::to_string(&transfer).unwrap();
    for (from, to) in [
        ("card1", card),
        ("card2", card),
        ("list1", list),
        ("lane1", lane),
        ("user1", user["user_id"].as_str().unwrap()),
    ] {
        serialized = serialized.replace(&format!("\"{from}\""), &format!("\"{to}\""));
    }
    transfer = serde_json::from_str(&serialized).unwrap();
    transfer["settings"]["enabled"] = json!(true);
    // Avoid duplicate rows when the fixture's second snapshot card maps to the one live card.
    for sprint in transfer["sprints"].as_array_mut().unwrap() {
        for key in ["startSnapshot", "closeSnapshot"] {
            if let Some(snapshot) = sprint.get_mut(key) {
                snapshot["cards"].as_array_mut().unwrap().truncate(1);
                snapshot["missingEstimates"] = json!(0);
            }
        }
    }
    for observation in transfer["dailyObservations"].as_array_mut().unwrap() {
        observation["snapshot"]["cards"]
            .as_array_mut()
            .unwrap()
            .truncate(1);
        observation["snapshot"]["missingEstimates"] = json!(0);
    }
    fixture_command(
        "mongodb",
        "mongosh",
        r#"
      const w=db.getSiblingDB('wekan'),t=p.transfer;
      function dates(value){if(Array.isArray(value))return value.map(dates);if(value&&typeof value==='object')return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,dates(v)]));return typeof value==='string'&&/^\d{4}-\d\d-\d\dT/.test(value)?new Date(value):value;}
      w.boards.updateOne({_id:p.board},{$set:{scrum:t.settings}});
      for(const [collection,rows] of [['cards',t.cards],['lists',t.lists],['swimlanes',t.swimlanes]])for(const row of rows)w[collection].updateOne({_id:row._id},{$set:{scrum:row.scrum}});
      for(const [collection,rows] of [['scrumSprints',t.sprints],['scrumReleases',t.releases],['scrumEvents',t.events]])for(const row of rows)w[collection].insertOne({...dates(row),boardId:p.board,revision:1});
      for(const row of t.dailyObservations)w.scrumDailySnapshots.insertOne({...dates(row),boardId:p.board});
      print('{}');"#,
        &json!({"board":board,"transfer":transfer}),
    );
    let rich = artifact(
        &app,
        &server,
        &["board", "export", board, "--format", "json"],
    )
    .await;
    let rich: Value = serde_json::from_slice(&rich).unwrap();
    assert_eq!(rich["scrumTransfer"]["format"], "wekan-scrum-2");
    assert_eq!(
        rich["scrumTransfer"]["sprints"].as_array().unwrap().len(),
        2
    );
    assert_eq!(
        rich["scrumTransfer"]["dailyObservations"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let charts = choices(&["board", "chart", "export"], "chart");
    assert_eq!(charts.len(), 33);
    for chart in charts {
        for format in ["pdf", "xlsx"] {
            let bytes = artifact(
                &app,
                &server,
                &[
                    "board", "chart", "export", &chart, "--board", board, "--format", format,
                    "--sprint", "sprint1",
                ],
            )
            .await;
            if format == "xlsx" {
                assert!(archive(&bytes).contains_key("xl/workbook.xml"));
            } else {
                assert!(bytes.starts_with(b"%PDF-"));
                assert!(bytes.windows(5).any(|w| w == b"%%EOF"));
            }
        }
    }
    run(&app, &server, &["board", "delete", board, "--yes"])
        .await
        .unwrap();
}
