use serde_json::json;
use wekan_cli::client::{
    BoardColor, BoardPermission, ClientError, CreateBoardRequest, CreateCardRequest,
    CreateCommentRequest, CreateListRequest, CreateSwimlaneRequest, UpdateCardRequest,
    UpdateListRequest, UpdateSwimlaneRequest, UserAction, UserActionResult,
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path, query_param},
};

use secrecy::SecretString;
use wekan_cli::client::LoginRequest;
use wekan_cli::client::users::{PasswordDigestError, UserPassword};

use super::{
    client, client_from_url, create_board_request, create_user_request, login_request,
    logout_request, logout_token, register_request, status_token, user_card_query, user_token,
};

#[test]
fn password_digest_validation_preserves_wire_values_and_returns_focused_errors() {
    for digest in ["a".repeat(64), "g".repeat(64), "\u{1f600}".repeat(32)] {
        let wire = json!({"digest": digest, "algorithm": "sha-256"});
        let password =
            UserPassword::from_digest_json(&SecretString::from(wire.to_string())).unwrap();
        assert_eq!(serde_json::to_value(&password).unwrap(), wire);
    }
    for (input, expected) in [
        ("sensitive", PasswordDigestError::InvalidObject),
        (
            r#"{"digest":"sensitive"}"#,
            PasswordDigestError::InvalidObject,
        ),
        (
            r#"{"digest":"sensitive","algorithm":"sha-256"}"#,
            PasswordDigestError::InvalidDigest,
        ),
        (
            r#"{"digest":"sensitive","algorithm":"other"}"#,
            PasswordDigestError::InvalidDigest,
        ),
    ] {
        let error =
            UserPassword::from_digest_json(&SecretString::from(input.to_owned())).unwrap_err();
        assert_eq!(error, expected);
        let diagnostic = format!("{error:?}: {error}");
        assert!(!diagnostic.contains("sensitive"));
        assert!(!diagnostic.contains("stdin"));
    }
}

#[tokio::test]
async fn nullable_card_creation_and_partial_list_updates_preserve_wire_forms() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/boards/board-1/lists/list-1/cards"))
        .and(body_json(
            json!({"title":null,"description":"","swimlaneId":"lane-1","dueAt":1.5}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id":"card-1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/boards/board-1/lists/list-1"))
        .and(body_json(
            json!({"starred":null,"wipLimit":{"enabled":true}}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id":"list-1"})))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    client
        .create_card(
            "board-1",
            "list-1",
            &CreateCardRequest {
                parent_id: None,
                title: Some(None),
                description: Some(Some(String::new())),
                linked_id: None,
                swimlane_id: "lane-1".to_owned(),
                members: None,
                assignees: None,
                received_at: None,
                start_at: None,
                end_at: None,
                due_at: Some(wekan_cli::client::cards::CardDateInput::EpochMilliseconds(
                    serde_json::Number::from_f64(1.5).unwrap(),
                )),
            },
            &user_token(),
        )
        .await
        .unwrap();
    client
        .update_list(
            "board-1",
            "list-1",
            &UpdateListRequest {
                swimlane_id: None,
                title: None,
                color: None,
                starred: Some(None),
                wip_limit: Some(wekan_cli::client::lists::ListWipLimitInput {
                    enabled: Some(true),
                    ..Default::default()
                }),
            },
            &"123".parse().unwrap(),
            &user_token(),
        )
        .await
        .unwrap();
}

#[test]
fn list_binding_preserves_omission_assignment_and_clear() {
    for (swimlane_id, wire) in [
        (None, json!({})),
        (Some(Some("lane".to_owned())), json!({"swimlaneId":"lane"})),
        (Some(None), json!({"swimlaneId":null})),
    ] {
        let request = UpdateListRequest {
            swimlane_id,
            title: None,
            color: None,
            starred: None,
            wip_limit: None,
        };
        assert_eq!(serde_json::to_value(request).unwrap(), wire);
    }
}

#[test]
fn bulk_card_edits_preserve_clears_without_touching_omitted_fields() {
    use wekan_cli::client::cards::bulk::BulkCardUpdate;

    let mut edit = json!({
        "cardId":"card-1", "revision":"123",
        "fields":{"title":"Ready","description":null,"dueAt":null,"receivedAt":null,
                  "startAt":null,"endAt":null,"members":null,"assignees":null},
        "customFields":[{"_id":"customer","value":null}]
    });
    let request: BulkCardUpdate = serde_json::from_value(edit.clone()).unwrap();
    assert_eq!(serde_json::to_value(request).unwrap(), edit);
    for invalid in [
        json!({"title":null}),
        json!({"dueAt":true}),
        json!({"members":1}),
        json!({"customFields":null}),
        json!({"unknown":true}),
    ] {
        edit["fields"] = invalid;
        assert!(serde_json::from_value::<BulkCardUpdate>(edit.clone()).is_err());
    }
}

#[test]
fn card_update_serializes_null_label_elements() {
    let request = UpdateCardRequest {
        label_ids: Some(vec![None, Some("label-1".to_owned())]),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({"labelIds":[null,"label-1"]})
    );
}

#[tokio::test]
async fn archive_restore_use_bodyless_authenticated_encoded_post_requests() {
    let server = MockServer::start().await;
    for (action, body) in [
        (
            "archive",
            json!({"_id":"card/1", "archived":true, "archivedAt":"2030-01-02T03:04:05.000Z"}),
        ),
        ("unarchive", json!({"_id":"card/1", "archived":false})),
    ] {
        Mock::given(method("POST"))
            .and(path(format!(
                "/prefix/api/boards/board%2F1/lists/list%2F1/cards/card%2F1/{action}"
            )))
            .and(header("authorization", "Bearer user-token"))
            .and(header("accept", "application/json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = client_from_url(&format!("{}/prefix/", server.uri()));
    let archived = client
        .archive_card("board/1", "list/1", "card/1", &user_token())
        .await
        .unwrap();
    assert!(archived.archived);
    assert_eq!(archived.archived_at, "2030-01-02T03:04:05.000Z");
    let restored = client
        .restore_card("board/1", "list/1", "card/1", &user_token())
        .await
        .unwrap();
    assert!(!restored.archived);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert!(requests.iter().all(|request| request.body.is_empty()));
}

#[tokio::test]
async fn archive_restore_do_not_retry_or_follow_redirects() {
    for archive in [true, false] {
        for status in [307, 429, 500] {
            let server = MockServer::start().await;
            let action = if archive { "archive" } else { "unarchive" };
            Mock::given(method("POST"))
                .and(path(format!(
                    "/api/boards/board-1/lists/list-1/cards/card-1/{action}"
                )))
                .respond_with(
                    ResponseTemplate::new(status)
                        .insert_header("location", "/redirected")
                        .insert_header("retry-after", "0"),
                )
                .expect(1)
                .mount(&server)
                .await;
            let result = if archive {
                client(&server)
                    .archive_card("board-1", "list-1", "card-1", &user_token())
                    .await
                    .map(|_| ())
            } else {
                client(&server)
                    .restore_card("board-1", "list-1", "card-1", &user_token())
                    .await
                    .map(|_| ())
            };
            if status == 307 {
                assert!(matches!(
                    result,
                    Err(ClientError::UnexpectedRedirect { .. })
                ));
            } else {
                assert!(matches!(result, Err(ClientError::Server { .. })));
            }
            assert_eq!(server.received_requests().await.unwrap().len(), 1);
        }
    }
}

#[tokio::test]
async fn board_lifecycle_uses_verified_paths_and_bodies() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/boards"))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/boards_count"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "instance": 0,
            "private": 2,
            "public": 1
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/boards/board%2F1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "revision":"123","_id": "board/1",
            "title": "Delivery",
            "members": [{
                "userId": "user-1",
                "isAdmin": true,
                "isActive": true
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/boards"))
        .and(body_json(json!({
            "title": "Delivery",
            "permission": "public",
            "color": "cleanlight"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "_id": "board-1",
            "defaultSwimlaneId": "swimlane-1"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/boards"))
        .and(body_json(json!({
            "title": "Default board",
            "permission": "private",
            "color": "belize"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "_id": "board-2",
            "defaultSwimlaneId": "swimlane-2"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/boards/board%2F1/title"))
        .and(body_json(json!({"title": "Renamed"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "_id": "board/1",
            "title": "Renamed"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/boards/board%2F1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "board/1"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    client.public_boards(&user_token()).await.unwrap();
    client.board_counts(&user_token()).await.unwrap();
    client.board("board/1", &user_token()).await.unwrap();
    client
        .create_board(&create_board_request(), &user_token())
        .await
        .unwrap();
    client
        .create_board(
            &CreateBoardRequest {
                title: "Default board".to_owned(),
                permission: BoardPermission::Private,
                color: BoardColor::Belize,
            },
            &user_token(),
        )
        .await
        .unwrap();
    client
        .rename_board("board/1", "Renamed", &"123".parse().unwrap(), &user_token())
        .await
        .unwrap();
    client.delete_board("board/1", &user_token()).await.unwrap();
}

#[tokio::test]
async fn list_lifecycle_uses_verified_paths_and_bodies() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/boards/board%2F1/lists"))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/boards/board%2F1/lists/list%2F1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "revision":"123","_id": "list/1",
            "title": "Todo",
            "archived": false,
            "boardId": "board/1",
            "createdAt": "2026-08-28T00:00:00Z",
            "modifiedAt": "2026-08-28T00:00:00Z",
            "type": "list"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/boards/board%2F1/lists"))
        .and(body_json(json!({
            "title": "Todo",
            "swimlaneId": "swimlane/1"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "list-1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/boards/board%2F1/lists/list%2F1"))
        .and(body_json(json!({
            "title": "Doing",
            "color": "#12aBcF",
            "starred": false,
            "wipLimit": {"value": 2, "enabled": true, "soft": false}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "list/1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/boards/board%2F1/lists/list%2F1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "list/1"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    client.board_lists("board/1", &user_token()).await.unwrap();
    client
        .list("board/1", "list/1", &user_token())
        .await
        .unwrap();
    client
        .create_list(
            "board/1",
            &CreateListRequest {
                title: "Todo".to_owned(),
                swimlane_id: Some("swimlane/1".to_owned()),
            },
            &user_token(),
        )
        .await
        .unwrap();
    client
        .update_list(
            "board/1",
            "list/1",
            &UpdateListRequest {
                swimlane_id: None,
                title: Some("Doing".to_owned()),
                color: Some("#12aBcF".to_owned()),
                starred: Some(Some(false)),
                wip_limit: Some(wekan_cli::client::lists::ListWipLimitInput {
                    value: Some(2.into()),
                    enabled: Some(true),
                    soft: Some(false),
                }),
            },
            &"123".parse().unwrap(),
            &user_token(),
        )
        .await
        .unwrap();
    client
        .delete_list("board/1", "list/1", &user_token())
        .await
        .unwrap();
}

#[tokio::test]
async fn list_mutations_are_not_retried_and_redirects_are_not_followed() {
    let failure_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/boards/board-1/lists"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&failure_server)
        .await;
    assert!(matches!(
        client(&failure_server)
            .create_list(
                "board-1",
                &CreateListRequest {
                    title: "Todo".to_owned(),
                    swimlane_id: None,
                },
                &user_token()
            )
            .await,
        Err(ClientError::Server { .. })
    ));

    let redirect_server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/boards/board-1/lists/list-1"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-list"))
        .expect(1)
        .mount(&redirect_server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/other-list"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&redirect_server)
        .await;
    assert!(matches!(
        client(&redirect_server)
            .delete_list("board-1", "list-1", &user_token())
            .await,
        Err(ClientError::UnexpectedRedirect { .. })
    ));
}

#[tokio::test]
async fn comment_lifecycle_uses_encoded_scoped_paths_and_exact_json_body() {
    let server = MockServer::start().await;
    let collection_path = "/api/boards/board%2F1/cards/card%2F1/comments";
    let comment_path = "/api/boards/board%2F1/cards/card%2F1/comments/comment%2F1";
    Mock::given(method("GET"))
        .and(path(collection_path))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(comment_path))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "_id": "comment/1",
            "boardId": "board/1",
            "cardId": "card/1",
            "text": "Hello",
            "createdAt": "2030-01-02T03:04:05Z",
            "modifiedAt": "2030-01-02T03:05:05Z",
            "userId": "user-1"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(collection_path))
        .and(body_json(json!({"comment": "Hello"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "comment-2"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(comment_path))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "card/1"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    client
        .card_comments("board/1", "card/1", &user_token())
        .await
        .unwrap();
    client
        .comment("board/1", "card/1", "comment/1", &user_token())
        .await
        .unwrap();
    client
        .create_comment(
            "board/1",
            "card/1",
            &CreateCommentRequest {
                parent_id: None,
                text: "Hello".to_owned(),
            },
            &user_token(),
        )
        .await
        .unwrap();
    client
        .delete_comment("board/1", "card/1", "comment/1", &user_token())
        .await
        .unwrap();
}

#[tokio::test]
async fn comment_mutations_are_not_retried_and_redirects_are_not_followed() {
    let failure_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/boards/board-1/cards/card-1/comments"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&failure_server)
        .await;
    assert!(matches!(
        client(&failure_server)
            .create_comment(
                "board-1",
                "card-1",
                &CreateCommentRequest {
                    parent_id: None,
                    text: "Hello".to_owned(),
                },
                &user_token()
            )
            .await,
        Err(ClientError::Server { .. })
    ));

    let redirect_server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/boards/board-1/cards/card-1/comments/comment-1"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-comment"))
        .expect(1)
        .mount(&redirect_server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/other-comment"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&redirect_server)
        .await;
    assert!(matches!(
        client(&redirect_server)
            .delete_comment("board-1", "card-1", "comment-1", &user_token())
            .await,
        Err(ClientError::UnexpectedRedirect { .. })
    ));
}

#[tokio::test]
async fn card_lifecycle_uses_encoded_scoped_paths_and_exact_json_bodies() {
    let server = MockServer::start().await;
    let collection_path = "/api/boards/board%2F1/lists/list%2F1/cards";
    let card_path = "/api/boards/board%2F1/lists/list%2F1/cards/card%2F1";
    Mock::given(method("GET"))
        .and(path(collection_path))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(card_path))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "revision":"123","_id": "card/1",
            "archived": false,
            "swimlaneId": "swimlane/1",
            "createdAt": "2030-01-02T03:04:05Z",
            "modifiedAt": "2030-01-02T03:04:05Z",
            "dateLastActivity": "2030-01-02T03:04:05Z",
            "userId": "user-1",
            "type": "cardType-card",
            "showActivities": false
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(collection_path))
        .and(body_json(json!({
            "title": "Todo",
            "swimlaneId": "swimlane/1",
            "description": "Details",
            "members": ["member-1", "member-2"],
            "assignees": ["assignee-1"],
            "receivedAt": "2030-01-01T00:00:00Z",
            "startAt": "2030-01-02T00:00:00Z",
            "dueAt": "2030-01-03T00:00:00Z",
            "endAt": "2030-01-04T00:00:00Z"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "card-1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(collection_path))
        .and(body_json(json!({
            "title": "Minimal",
            "swimlaneId": "swimlane/1"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "card-2"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(card_path))
        .and(body_json(json!({
            "title": "Doing",
            "sort": 0,
            "parentId": "parent-1",
            "description": "Updated",
            "color": "silver",
            "labelIds": [],
            "requestedBy": "Requester",
            "assignedBy": "Dispatcher",
            "receivedAt": "",
            "startAt": "2030-02-02T00:00:00Z",
            "dueAt": "",
            "endAt": "2030-02-04T00:00:00Z",
            "spentTime": 2.5,
            "isOverTime": false,
            "members": [],
            "assignees": ["assignee-2"],
            "dueComplete": false
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "card/1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(card_path))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "card/1"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    client
        .board_list_cards("board/1", "list/1", &user_token())
        .await
        .unwrap();
    client
        .card("board/1", "list/1", "card/1", &user_token())
        .await
        .unwrap();
    client
        .create_card(
            "board/1",
            "list/1",
            &CreateCardRequest {
                parent_id: None,
                title: Some(Some("Todo".to_owned())),
                linked_id: None,
                swimlane_id: "swimlane/1".to_owned(),
                description: Some(Some("Details".to_owned())),
                members: Some(vec!["member-1".to_owned(), "member-2".to_owned()]),
                assignees: Some(vec!["assignee-1".to_owned()]),
                received_at: Some("2030-01-01T00:00:00Z".to_owned().into()),
                start_at: Some("2030-01-02T00:00:00Z".to_owned().into()),
                due_at: Some("2030-01-03T00:00:00Z".to_owned().into()),
                end_at: Some("2030-01-04T00:00:00Z".to_owned().into()),
            },
            &user_token(),
        )
        .await
        .unwrap();
    client
        .create_card(
            "board/1",
            "list/1",
            &CreateCardRequest {
                parent_id: None,
                title: Some(Some("Minimal".to_owned())),
                linked_id: None,
                swimlane_id: "swimlane/1".to_owned(),
                description: None,
                members: None,
                assignees: None,
                received_at: None,
                start_at: None,
                due_at: None,
                end_at: None,
            },
            &user_token(),
        )
        .await
        .unwrap();
    client
        .update_card(
            "board/1",
            "list/1",
            "card/1",
            &UpdateCardRequest {
                title: Some("Doing".to_owned()),
                sort: Some(serde_json::Number::from(0)),
                parent_id: Some("parent-1".to_owned()),
                description: Some(Some("Updated".to_owned())),
                color: Some("silver".to_owned()),
                label_ids: Some(vec![]),
                requested_by: Some("Requester".to_owned()),
                assigned_by: Some("Dispatcher".to_owned()),
                received_at: Some(Some(String::new().into())),
                start_at: Some(Some("2030-02-02T00:00:00Z".to_owned().into())),
                due_at: Some(Some(String::new().into())),
                end_at: Some(Some("2030-02-04T00:00:00Z".to_owned().into())),
                spent_time: Some(serde_json::Number::from_f64(2.5).unwrap()),
                is_over_time: Some(false),
                members: Some(Some(vec![])),
                assignees: Some(Some(vec!["assignee-2".to_owned()])),
                due_complete: Some(false),
                ..UpdateCardRequest::default()
            },
            &"123".parse().unwrap(),
            &user_token(),
        )
        .await
        .unwrap();
    client
        .delete_card("board/1", "list/1", "card/1", &user_token())
        .await
        .unwrap();
}

#[test]
fn structured_inputs_preserve_null_values_and_omitted_fields() {
    use wekan_cli::client::cards::{
        CardCustomFieldInput, CardLocationInput, CardPokerInput, CardVoteInput,
    };

    for value in [
        json!({}),
        json!({"end":null}),
        json!({"question":"Ship?","public":false}),
    ] {
        let input: CardVoteInput = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(input).unwrap(), value);
    }
    for value in [
        json!({}),
        json!({"question":null,"one":null,"end":null,"allowNonBoardMembers":null,"estimation":null}),
        json!({"question":false,"oneHundred":["user-1"],"estimation":0}),
    ] {
        let input: CardPokerInput = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(input).unwrap(), value);
    }
    for value in [
        json!({}),
        json!({"_id":null,"value":null}),
        json!({"value":["a",null,"b"]}),
    ] {
        let input: CardCustomFieldInput = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(input).unwrap(), value);
    }
    for value in [
        json!({}),
        json!({"_id":null,"name":null,"address":null,"latitude":null,"longitude":null}),
        json!({"latitude":0,"longitude":1.25}),
    ] {
        let input: CardLocationInput = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(input).unwrap(), value);
    }
}

#[tokio::test]
async fn card_mutations_are_not_retried_and_redirects_are_not_followed() {
    let failure_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/boards/board-1/lists/list-1/cards"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&failure_server)
        .await;
    assert!(matches!(
        client(&failure_server)
            .create_card(
                "board-1",
                "list-1",
                &CreateCardRequest {
                    parent_id: None,
                    title: Some(Some("Todo".to_owned())),
                    linked_id: None,
                    swimlane_id: "swimlane-1".to_owned(),
                    description: None,
                    members: None,
                    assignees: None,
                    received_at: None,
                    start_at: None,
                    due_at: None,
                    end_at: None,
                },
                &user_token()
            )
            .await,
        Err(ClientError::Server { .. })
    ));

    let redirect_server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/boards/board-1/lists/list-1/cards/card-1"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-card"))
        .expect(1)
        .mount(&redirect_server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/other-card"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&redirect_server)
        .await;
    assert!(matches!(
        client(&redirect_server)
            .delete_card("board-1", "list-1", "card-1", &user_token())
            .await,
        Err(ClientError::UnexpectedRedirect { .. })
    ));
}

#[tokio::test]
async fn swimlane_lifecycle_uses_verified_paths_and_bodies() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/boards/board%2F1/swimlanes"))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/boards/board%2F1/swimlanes/swimlane%2F1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "revision":"123","_id": "swimlane/1",
            "title": "Delivery",
            "archived": false,
            "boardId": "board/1",
            "createdAt": "2026-08-28T00:00:00Z",
            "modifiedAt": "2026-08-28T00:00:00Z",
            "type": "swimlane"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/boards/board%2F1/swimlanes"))
        .and(body_json(json!({"title": "Delivery", "sort": 2.5})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "swimlane-1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/boards/board%2F1/swimlanes"))
        .and(body_json(json!({"title": "Append"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "swimlane-2"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/boards/board%2F1/swimlanes/swimlane%2F1"))
        .and(body_json(json!({"title": "Operations"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "swimlane/1"})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/boards/board%2F1/swimlanes/swimlane%2F1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id": "swimlane/1"})))
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    client
        .board_swimlanes("board/1", &user_token())
        .await
        .unwrap();
    client
        .swimlane("board/1", "swimlane/1", &user_token())
        .await
        .unwrap();
    client
        .create_swimlane(
            "board/1",
            &CreateSwimlaneRequest {
                title: "Delivery".to_owned(),
                sort: Some(serde_json::Number::from_f64(2.5).unwrap()),
            },
            &user_token(),
        )
        .await
        .unwrap();
    client
        .create_swimlane(
            "board/1",
            &CreateSwimlaneRequest {
                title: "Append".to_owned(),
                sort: None,
            },
            &user_token(),
        )
        .await
        .unwrap();
    client
        .update_swimlane(
            "board/1",
            "swimlane/1",
            &UpdateSwimlaneRequest {
                title: "Operations".to_owned(),
            },
            &"123".parse().unwrap(),
            &user_token(),
        )
        .await
        .unwrap();
    client
        .delete_swimlane("board/1", "swimlane/1", &user_token())
        .await
        .unwrap();
}

#[tokio::test]
async fn swimlane_mutations_are_not_retried_and_redirects_are_not_followed() {
    let failure_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/boards/board-1/swimlanes"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&failure_server)
        .await;
    assert!(matches!(
        client(&failure_server)
            .create_swimlane(
                "board-1",
                &CreateSwimlaneRequest {
                    title: "Delivery".to_owned(),
                    sort: None,
                },
                &user_token()
            )
            .await,
        Err(ClientError::Server { .. })
    ));

    let redirect_server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/boards/board-1/swimlanes/swimlane-1"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-swimlane"))
        .expect(1)
        .mount(&redirect_server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/other-swimlane"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&redirect_server)
        .await;
    assert!(matches!(
        client(&redirect_server)
            .delete_swimlane("board-1", "swimlane-1", &user_token())
            .await,
        Err(ClientError::UnexpectedRedirect { .. })
    ));
}

#[tokio::test]
async fn user_cards_sends_all_verified_filters() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user/cards"))
        .and(query_param("due", "true"))
        .and(query_param("from", "2026-08-01T00:00:00Z"))
        .and(query_param("to", "2026-08-31T23:59:59Z"))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .user_cards(&user_card_query(), &user_token())
        .await
        .unwrap();
}

#[tokio::test]
async fn user_reads_use_the_expected_paths_and_percent_encode_selectors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/users"))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/users/alice%2Fops"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "_id": "user-1" })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/users/user-1/boards"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    client.users(&user_token()).await.unwrap();
    client.user("alice/ops", &user_token()).await.unwrap();
    client.user_boards("user-1", &user_token()).await.unwrap();
}

#[tokio::test]
async fn create_user_sends_the_expected_authenticated_body_once() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/users"))
        .and(header("accept", "application/json"))
        .and(header("authorization", "Bearer user-token"))
        .and(body_json(json!({
            "username": "alice",
            "email": "alice@example.com",
            "password": "new-user-password"
        })))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    assert!(matches!(
        client(&server)
            .create_user(&create_user_request(), &user_token())
            .await,
        Err(ClientError::Server { .. })
    ));
}

#[tokio::test]
async fn user_actions_use_explicit_put_wire_values() {
    let server = MockServer::start().await;
    for (user_id, action, response) in [
        (
            "owner",
            "takeOwnership",
            json!([{ "_id": "board-1", "title": "Board" }]),
        ),
        (
            "disabled",
            "disableLogin",
            json!({ "_id": "disabled", "loginDisabled": true }),
        ),
        ("enabled", "enableLogin", json!({ "_id": "enabled" })),
    ] {
        Mock::given(method("PUT"))
            .and(path(format!("/api/users/{user_id}")))
            .and(header("authorization", "Bearer user-token"))
            .and(body_json(json!({ "action": action })))
            .respond_with(ResponseTemplate::new(200).set_body_json(response))
            .expect(1)
            .mount(&server)
            .await;
    }

    let client = client(&server);
    client
        .user_action("owner", UserAction::TakeOwnership, &user_token())
        .await
        .unwrap();
    client
        .user_action("disabled", UserAction::DisableLogin, &user_token())
        .await
        .unwrap();
    let UserActionResult::LoginChanged(enabled) = client
        .user_action("enabled", UserAction::EnableLogin, &user_token())
        .await
        .unwrap()
    else {
        panic!("expected enable-login user response")
    };
    assert_eq!(enabled.login_disabled, None);
}

#[tokio::test]
async fn user_delete_is_not_retried_and_redirects_are_not_followed() {
    let failure_server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/users/user-1"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&failure_server)
        .await;
    assert!(matches!(
        client(&failure_server)
            .delete_user("user-1", &user_token())
            .await,
        Err(ClientError::Server { .. })
    ));

    let redirect_server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/users/user-1"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-user"))
        .expect(1)
        .mount(&redirect_server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/other-user"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&redirect_server)
        .await;
    assert!(matches!(
        client(&redirect_server)
            .delete_user("user-1", &user_token())
            .await,
        Err(ClientError::UnexpectedRedirect { .. })
    ));
}

#[tokio::test]
async fn current_token_logout_uses_the_authenticated_json_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/logout"))
        .and(header("accept", "application/json"))
        .and(header("content-type", "application/json"))
        .and(header("authorization", "Bearer logout-token"))
        .and(header(
            "user-agent",
            concat!("wekan-cli/", env!("CARGO_PKG_VERSION")),
        ))
        .and(body_json(json!({ "all": false })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "message": "You've been logged out!"
        })))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .logout(&logout_request(false), &logout_token())
        .await
        .expect("current-token logout should succeed");
}

#[tokio::test]
async fn all_tokens_logout_sets_the_all_request_field() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/logout"))
        .and(body_json(json!({ "all": true })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "message": "All login tokens have been invalidated."
        })))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .logout(&logout_request(true), &logout_token())
        .await
        .expect("all-token logout should succeed");
}

#[tokio::test]
async fn logout_redirects_are_not_followed_or_replayed() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/logout"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-logout"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/other-logout"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let error = client(&server)
        .logout(&logout_request(false), &logout_token())
        .await
        .unwrap_err();
    assert!(matches!(error, ClientError::UnexpectedRedirect { .. }));
}

#[tokio::test]
async fn logout_server_failures_are_not_retried() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/logout"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    let error = client(&server)
        .logout(&logout_request(false), &logout_token())
        .await
        .unwrap_err();
    assert!(matches!(error, ClientError::Server { .. }));
}

#[tokio::test]
async fn authentication_status_uses_the_current_user_endpoint_and_bearer_header() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user"))
        .and(header("accept", "application/json"))
        .and(header("authorization", "Bearer status-token"))
        .and(header(
            "user-agent",
            concat!("wekan-cli/", env!("CARGO_PKG_VERSION")),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "_id": "user-1"
        })))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .current_user(&status_token())
        .await
        .expect("the current-user response should decode");
}

#[tokio::test]
async fn authentication_status_redirects_are_not_followed() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-user"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/other-user"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let error = client(&server)
        .current_user(&status_token())
        .await
        .unwrap_err();
    assert!(matches!(error, ClientError::UnexpectedRedirect { .. }));
}

#[tokio::test]
async fn authentication_status_server_failures_are_not_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    let error = client(&server)
        .current_user(&status_token())
        .await
        .unwrap_err();
    assert!(matches!(error, ClientError::Server { .. }));
}

#[tokio::test]
async fn login_with_username_uses_the_correct_wire_request_and_omits_code() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/login"))
        .and(header("accept", "application/json"))
        .and(header("content-type", "application/json"))
        .and(header(
            "user-agent",
            concat!("wekan-cli/", env!("CARGO_PKG_VERSION")),
        ))
        .and(body_json(json!({
            "username": "alice",
            "password": "correct horse battery staple"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "user-1",
            "token": "server-token",
            "tokenExpires": "2030-01-02T03:04:05Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .login(&login_request())
        .await
        .expect("the matching login response should decode");
}

#[tokio::test]
async fn login_with_email_and_two_factor_code_uses_the_correct_wire_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/login"))
        .and(body_json(json!({
            "email": "alice@example.com",
            "password": "test-password",
            "code": "123456"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "user-1",
            "token": "server-token",
            "tokenExpires": "2030-01-02T03:04:05Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .login(&LoginRequest {
            username: None,
            email: Some("alice@example.com".to_owned()),
            password: SecretString::from("test-password".to_owned()),
            code: Some(SecretString::from("123456".to_owned())),
        })
        .await
        .expect("email and two-factor login should decode");
}

#[tokio::test]
async fn login_redirects_are_not_followed_or_replayed() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/login"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-login"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/other-login"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let error = client(&server).login(&login_request()).await.unwrap_err();
    assert!(matches!(error, ClientError::UnexpectedRedirect { .. }));
}

#[tokio::test]
async fn login_server_failures_are_not_retried() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/login"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    let error = client(&server).login(&login_request()).await.unwrap_err();
    assert!(matches!(error, ClientError::Server { .. }));
}

#[tokio::test]
async fn registration_uses_the_correct_wire_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/register"))
        .and(header("accept", "application/json"))
        .and(header("content-type", "application/json"))
        .and(header(
            "user-agent",
            concat!("wekan-cli/", env!("CARGO_PKG_VERSION")),
        ))
        .and(body_json(json!({
            "username": "alice",
            "password": "correct horse battery staple"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "user-1",
            "token": "server-token",
            "tokenExpires": "2030-01-02T03:04:05Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .register(&register_request())
        .await
        .expect("the matching registration response should decode");
}

#[tokio::test]
async fn registration_redirects_are_not_followed_or_replayed() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/register"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/other-register"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/other-register"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let error = client(&server)
        .register(&register_request())
        .await
        .unwrap_err();
    assert!(matches!(error, ClientError::UnexpectedRedirect { .. }));
}

#[tokio::test]
async fn registration_server_failures_are_not_retried() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/users/register"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    let error = client(&server)
        .register(&register_request())
        .await
        .unwrap_err();
    assert!(matches!(error, ClientError::Server { .. }));
}

#[test]
fn card_move_reason_is_native_sparse_text() {
    assert_eq!(
        serde_json::to_value(UpdateCardRequest {
            move_reason: Some("  Move reason  ".into()),
            ..Default::default()
        })
        .unwrap(),
        json!({"moveReason":"  Move reason  "})
    );
    assert!(
        serde_json::to_value(UpdateCardRequest::default())
            .unwrap()
            .get("moveReason")
            .is_none()
    );
}
