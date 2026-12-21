use crate::support::wekan;
use predicates::prelude::*;

#[test]
fn help_is_text_on_stdout() {
    wekan()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage: wekan"))
        .stdout(predicate::str::contains("auth"))
        .stderr(predicate::str::is_empty());
}

#[test]
fn help_subcommand_reaches_nested_commands() {
    for path in [&["card", "list"][..], &["checklist", "item", "get"][..]] {
        let help = wekan().arg("help").args(path).output().unwrap();
        let direct = wekan().args(path).arg("--help").output().unwrap();
        assert!(help.status.success() && direct.status.success());
        assert_eq!(help.stdout, direct.stdout);
        assert!(help.stderr.is_empty());
    }
}

#[tokio::test]
async fn large_collection_output_preserves_the_envelope_and_reports_write_failures() {
    use wekan_cli::{
        command_result::{BoardCommentSummary, BoardComments, CommandSuccess},
        exit_code::StableExitCode,
        output::{OutputFormat, render_success, write_success},
    };
    let collection = || {
        CommandSuccess::BoardComments(BoardComments {
            board_id: "b".into(),
            comments: vec![BoardCommentSummary {
                comment_id: "m".into(),
                text: "a\né\u{85}".repeat(4096),
                author_id: "u".into(),
                card_id: "c".into(),
                created_at: None,
                modified_at: None,
                parent_id: String::new(),
            }],
        })
    };
    let expected = render_success(OutputFormat::Json, &collection()) + "\n";
    let mut bytes = Vec::new();
    write_success(
        OutputFormat::Json,
        collection(),
        &mut bytes,
        &mut Vec::new(),
    )
    .await
    .unwrap();
    assert_eq!(bytes, expected.as_bytes());

    let mut limited = [0u8; 128];
    let error = write_success(
        OutputFormat::Json,
        collection(),
        &mut limited.as_mut_slice(),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert_eq!(error.exit_code(), StableExitCode::Transport);
}

#[test]
fn parser_errors_honor_output_overrides_across_command_levels() {
    let success = wekan()
        .args(["--output", "human", "profile", "list", "--output=json"])
        .assert()
        .success()
        .stderr(predicate::str::is_empty())
        .get_output()
        .clone();
    let envelope: serde_json::Value = serde_json::from_slice(&success.stdout).unwrap();
    assert_eq!(envelope["ok"], true);

    for output in ["--output=json", "--output"] {
        let mut command = wekan();
        command.args(["--output", "human", "profile", "show", output]);
        if output == "--output" {
            command.arg("json");
        }
        let result = command.assert().code(2).get_output().clone();
        assert!(result.stdout.is_empty());
        let error: serde_json::Value = serde_json::from_slice(&result.stderr).unwrap();
        assert_eq!(error["ok"], false);
        assert_eq!(error["error"]["code"], "invalid_input");
    }

    wekan()
        .args(["--output=json", "profile", "show", "--output", "human"])
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::starts_with("Error [invalid_input]:"));

    // A positional argument after -- cannot select an output format.
    wekan()
        .args(["profile", "show", "--", "--output=json"])
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::starts_with("Error [invalid_input]:"));

    let result = wekan()
        .args([
            "--output=json",
            "user",
            "cards",
            "--from",
            "--output=human",
            "--unknown",
        ])
        .assert()
        .code(2)
        .get_output()
        .clone();
    assert!(result.stdout.is_empty());
    let error: serde_json::Value = serde_json::from_slice(&result.stderr).unwrap();
    assert_eq!(error["error"]["code"], "invalid_input");
}

#[test]
fn malformed_output_preserves_later_options_and_the_separator() {
    let json = wekan()
        .args(["board", "get", "--output", "--output", "json"])
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .get_output()
        .clone();
    let error: serde_json::Value = serde_json::from_slice(&json.stderr).unwrap();
    let message = error["error"]["message"].as_str().unwrap();
    assert!(!message.starts_with("error:"));
    assert_eq!(message, message.trim_end());
    wekan()
        .args(["board", "get", "--output", "--", "--output=json"])
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::starts_with(format!(
            "Error [invalid_input]: {message}"
        )));
}

#[test]
fn usage_errors_describe_the_supported_alternatives() {
    for (args, alternatives) in [
        (vec!["auth", "login"], vec!["--username", "--email"]),
        (vec!["auth", "register"], vec!["--username", "--email"]),
        (
            vec!["user", "token", "delete", "u"],
            vec!["--token-stdin", "--all"],
        ),
        (
            vec!["board", "import-zip", "test.zip"],
            vec!["--board", "--new-board"],
        ),
        (
            vec!["card", "effort", "c", "--board", "b", "--assignee", "u"],
            vec!["--estimated", "--remaining", "--clear"],
        ),
    ] {
        let output = wekan().args(&args).assert().code(2).get_output().clone();
        let text = String::from_utf8(output.stderr).unwrap();
        assert!(!text.contains("]: error:"));
        let usage = text
            .lines()
            .find(|line| line.starts_with("Usage:"))
            .unwrap();
        assert!(
            usage.contains('|') && alternatives.iter().all(|flag| usage.contains(flag)),
            "{usage}"
        );
    }
}

#[test]
fn identity_help_distinguishes_login_from_registration() {
    for (action, guidance) in [
        (
            "login",
            "Supply either --username or --email, but not both.",
        ),
        ("register", "Supply --username, --email or both."),
    ] {
        wekan()
            .args(["auth", action, "--help"])
            .assert()
            .success()
            .stdout(predicate::str::contains(guidance));
    }
}

#[test]
fn partial_arguments_identify_the_compatible_options() {
    fn requirements(args: &[&str]) -> String {
        let output = wekan().args(args).assert().code(2).get_output().clone();
        let text = String::from_utf8(output.stderr).unwrap();
        text.split_once("Usage:").unwrap().0.to_owned()
    }
    let effort = ["card", "effort", "c", "--board", "b", "--assignee", "u"];
    let required = requirements(&effort);
    assert!(required.contains("--estimated and --remaining together"));
    assert!(required.contains("--clear alone"));
    for (given, missing) in [
        ("--remaining", "--estimated"),
        ("--estimated", "--remaining"),
    ] {
        let required = requirements(&[&effort[..], &[given, "1"]].concat());
        assert!(required.contains(missing), "{required}");
        assert!(!required.contains("--clear"), "{required}");
    }
    let required = requirements(&["board", "import-zip", "file.zip", "--members-mode", "me"]);
    assert!(required.contains("--new-board"), "{required}");
    assert!(!required.contains("--board "), "{required}");
    for option in ["--swimlane", "--list", "--card", "--checklist"] {
        let required = requirements(&["board", "import-zip", "file.zip", option, "id"]);
        assert!(required.contains("--board "), "{required}");
        assert!(!required.contains("--new-board"), "{required}");
        wekan()
            .args([
                "board",
                "import-zip",
                "file.zip",
                option,
                "id",
                "--members-mode",
                "me",
            ])
            .assert()
            .code(2)
            .stderr(predicate::str::contains("cannot be used with"));
    }
}

#[test]
fn mapping_files_do_not_suggest_stdin_for_directories() {
    use super::support::{TestDirectory, add_profile, no_target_cli};
    let dir = TestDirectory::new("mapping-directory");
    add_profile(&dir, "default", "http://localhost:9");
    for args in [
        vec!["board", "import", "-"],
        vec!["board", "import-trello", "-", "--format", "json"],
    ] {
        no_target_cli(&dir)
            .args(args)
            .arg("--members-mapping-file")
            .arg(&dir.0)
            .assert()
            .code(2)
            .stdout(predicate::str::is_empty())
            .stderr(predicate::str::contains(
                "--members-mapping-file must be a regular file",
            ))
            .stderr(predicate::str::contains("stdin").not());
    }
}

#[test]
fn missing_files_name_the_correct_input_and_share_one_exit_status() {
    use super::support::{TestDirectory, add_profile, no_target_cli};
    let dir = TestDirectory::new("input-errors");
    add_profile(&dir, "default", "http://localhost:9");
    let missing = dir.0.join("absent");
    let file = missing.to_str().unwrap();
    for (args, label) in [
        (
            vec![
                "api",
                "request",
                "POST",
                "/api/upload",
                "--body-file",
                file,
                "--no-auth",
                "--yes",
            ],
            "body file",
        ),
        (
            vec![
                "card", "bot-run", "report", "r", "--board", "b", "--card", "c", "--file", file,
            ],
            "bot report",
        ),
        (
            vec!["integration", "inbound-email", "submit", "--file", file],
            "inbound email body",
        ),
        (
            vec![
                "integration",
                "inbound-email",
                "bounce",
                "postmark",
                "--file",
                file,
                "--headers-file",
                file,
            ],
            "--headers-file",
        ),
        (
            vec!["board", "import", "-", "--attachment-auth-file", file],
            "--attachment-auth-file",
        ),
        (
            vec!["board", "import", "-", "--members-mapping-file", file],
            "--members-mapping-file",
        ),
        (
            vec![
                "board",
                "import-trello",
                "-",
                "--format",
                "json",
                "--members-mapping-file",
                file,
            ],
            "--members-mapping-file",
        ),
    ] {
        let output = no_target_cli(&dir)
            .arg("--output=json")
            .args(&args)
            .assert()
            .code(4)
            .stdout(predicate::str::is_empty())
            .get_output()
            .clone();
        let error: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(error["error"]["code"], "file_io_error");
        let message = error["error"]["message"].as_str().unwrap();
        assert!(message.contains(label), "{args:?}: {message}");
        assert!(!message.contains("storage credential"));
    }
}

#[test]
fn anonymous_probes_explain_how_to_supply_a_server() {
    for args in [
        vec!["auth", "preflight", "login"],
        vec!["system", "schema-upgrade-status"],
    ] {
        wekan()
            .args(args)
            .assert()
            .code(3)
            .stderr(predicate::str::contains("--server"))
            .stderr(predicate::str::contains("logout").not());
    }
}

#[test]
fn yes_is_command_local_to_destructive_commands() {
    for arguments in [
        vec!["--yes", "auth", "status"],
        vec![
            "--server",
            "https://wekan.example",
            "auth",
            "login",
            "--username",
            "alice",
            "--yes",
        ],
        vec![
            "--server",
            "https://wekan.example",
            "auth",
            "register",
            "--username",
            "alice",
            "--yes",
        ],
        vec![
            "--server",
            "https://wekan.example",
            "auth",
            "status",
            "--yes",
        ],
        vec!["profile", "add", "work", "https://wekan.example", "--yes"],
        vec!["profile", "list", "--yes"],
        vec!["profile", "show", "work", "--yes"],
        vec!["profile", "use", "work", "--yes"],
        vec![
            "profile",
            "update",
            "work",
            "https://wekan.example",
            "--yes",
        ],
    ] {
        wekan()
            .args(arguments)
            .assert()
            .code(2)
            .stdout(predicate::str::is_empty())
            .stderr(predicate::str::contains("unexpected argument '--yes'"));
    }

    wekan()
        .args(["profile", "remove", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--force"))
        .stdout(predicate::str::contains("--yes"));
}

#[test]
fn board_collections_and_card_history_use_stable_cli_field_names() {
    use serde_json::json;
    use wekan_cli::{
        client::{
            boards::members::DirectoryMember,
            cards::{BoardCardSummary, HistoryEntry},
            comments::BoardComment,
        },
        command_result as result,
    };

    let card: BoardCardSummary = serde_json::from_value(json!({
        "_id":"c", "userId":"u", "listId":"l", "swimlaneId":"s",
        "commentsCount":1, "lastCommentAt":null, "attachmentsCount":2, "checklistItemsTotal":3,
        "checklistItemsFinished":1, "assignees":[null, "u"],
        "customFields": [
            {"_id":"notes", "value":"draft"},
            {"_id":"estimate", "value":2.5},
            {"_id":"approved", "value":false},
            {"_id":"choices", "value":["a", null, "b"]},
            {"_id":"unset", "value":null}
        ]
    }))
    .unwrap();
    let card = serde_json::to_value(result::BoardCardSummary::from(card)).unwrap();
    assert_eq!(card["card_id"], "c");
    assert_eq!(card["user_id"], "u");
    assert_eq!(card["list_id"], "l");
    assert_eq!(card["swimlane_id"], "s");
    assert_eq!(card["comments_count"], 1);
    assert_eq!(card["attachments_count"], 2);
    assert_eq!(card["checklist_items_total"], 3);
    assert_eq!(card["checklist_items_finished"], 1);
    assert_eq!(card["assignees"], json!([null, "u"]));
    assert_eq!(
        card["custom_fields"],
        json!([
            {"custom_field_id":"notes", "value":"draft"},
            {"custom_field_id":"estimate", "value":2.5},
            {"custom_field_id":"approved", "value":false},
            {"custom_field_id":"choices", "value":["a", null, "b"]},
            {"custom_field_id":"unset", "value":null}
        ])
    );
    assert!(card.get("_id").is_none());

    let comment: BoardComment = serde_json::from_value(json!({
        "_id":"m","createdAt":null,"modifiedAt":null,"comment":"Reply","authorId":"u","cardId":"c","parentId":"root"
    }))
    .unwrap();
    assert_eq!(
        serde_json::to_value(result::BoardCommentSummary::from(comment)).unwrap(),
        json!({
            "comment_id":"m", "text":"Reply", "author_id":"u", "card_id":"c",
            "created_at":null, "modified_at":null, "parent_id":"root"
        })
    );

    let member: DirectoryMember = serde_json::from_value(json!({
        "userId":"u","username":"a","fullname":null,"initials":"A","role":"member","isActive":true
    }))
    .unwrap();
    assert_eq!(
        serde_json::to_value(result::BoardDirectoryMember::from(member)).unwrap(),
        json!({
            "user_id":"u","username":"a","fullname":null,"initials":"A","role":"member","is_active":true
        })
    );

    let entry: HistoryEntry = serde_json::from_value(json!({
        "date":"2026-12-01T00:00:00Z","userId":"u","oldValue":"l","newValue":null
    }))
    .unwrap();
    assert_eq!(
        serde_json::to_value(result::CardHistoryEntry::from(entry)).unwrap(),
        json!({
            "date":"2026-12-01T00:00:00Z","user_id":"u","old_value":"l","new_value":null
        })
    );
}
