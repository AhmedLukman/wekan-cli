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
