use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wekan_cli::client::{
    admin::login_providers::{OauthProviderSettings, PasswordlessSettings},
    admin::problems::{ProblemAcknowledgment, ProblemPage, ProblemsOverview},
    attachments::recovery::{
        DeletedAttachment, RestoreAttachmentResponse, SoftDeleteAttachmentResponse,
    },
    boards::presentation::{BoardCardFieldOrder, BoardViewSettings},
    cards::bot_runs::BotRunReport,
    integrations::inbound_email::{BounceReceipt, InboundEmailReceipt},
};

fn strict<T: DeserializeOwned>(value: Value, required: &[&str], nested: &[&str]) {
    serde_json::from_value::<T>(value.clone())
        .unwrap_or_else(|e| panic!("valid native fixture: {e}"));
    for pointer in std::iter::once("").chain(nested.iter().copied()) {
        let mut unknown = value.clone();
        unknown
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("unmappedField".into(), json!(true));
        assert!(
            serde_json::from_value::<T>(unknown).is_err(),
            "unknown at {pointer}"
        );
    }
    for field in required {
        let mut missing = value.clone();
        missing.as_object_mut().unwrap().remove(*field);
        assert!(
            serde_json::from_value::<T>(missing).is_err(),
            "missing {field}"
        );
        let mut invalid = value.clone();
        invalid[*field] = json!({"invalidType":true});
        assert!(
            serde_json::from_value::<T>(invalid).is_err(),
            "type of {field}"
        );
    }
}

#[test]
fn stored_card_sync_data_is_optional_and_strict() {
    use wekan_cli::client::cards::CardDocument;
    let mut card = super::responses::complete_card_response();
    strict::<CardDocument>(card.clone(), &[], &[]);
    let since = "2026-12-11T16:45:00.000Z";
    card["syncLastSource"] = json!({
        "jiraStatus":"Open","jiraResolution":null,"jiraVotes":3,"jiraStatusCategory":"new",
        "progress":null,"pastSprints":["old"],"scheduleManually":false,"type":"Task",
        "openProjectCustomFields":[{"_id":"cf","value":"42"}]
    });
    card["openProjectTimeEntries"] = json!([{"id":"4","hours":1.5}]);
    card["openProjectTimeEntriesOmitted"] = json!(0);
    card["jiraSyncedMemberIds"] = json!(["member"]);
    card["syncTodoistOccurrence"] = json!({"since":since,"date":"2026-12-11"});
    card["googleTaskParentBaseline"] = json!({"since":since,"parent":""});
    card["googleTaskOrderBaseline"] = json!({"since":since,"signature":"order"});
    card["jiraLabelBaseline"] = json!({"since":since,"localIds":["x"],"remote":[{"id":"x","name":"Priority"}],"optionIds":{"versions":["4"]}});
    card["plankaLabelBaseline"] =
        json!({"since":since,"localIds":[],"remote":[{"id":"y","localId":"z","name":"Test"}]});
    card["msTodoLabelBaseline"] =
        json!({"since":since,"localNames":[],"categories":[],"importance":"normal"});
    strict::<CardDocument>(
        card.clone(),
        &[],
        &[
            "/syncLastSource",
            "/syncLastSource/openProjectCustomFields/0",
            "/openProjectTimeEntries/0",
            "/syncTodoistOccurrence",
            "/googleTaskParentBaseline",
            "/googleTaskOrderBaseline",
            "/jiraLabelBaseline",
            "/jiraLabelBaseline/optionIds",
            "/jiraLabelBaseline/remote/0",
            "/plankaLabelBaseline",
            "/plankaLabelBaseline/remote/0",
            "/msTodoLabelBaseline",
        ],
    );
    for (pointer, value) in [
        ("/syncLastSource/jiraStatus", json!(7)),
        ("/syncLastSource/jiraStatusCategory", json!("future")),
        ("/syncLastSource/jiraVotes", json!(1.5)),
        ("/syncLastSource/progress", json!("50")),
        ("/syncLastSource/pastSprints", json!([7])),
        (
            "/syncLastSource/openProjectCustomFields",
            json!([{"_id":"x"}]),
        ),
        ("/jiraSyncedMemberIds", json!([null])),
        ("/openProjectTimeEntriesOmitted", json!(-1)),
        ("/openProjectTimeEntries/0/hours", json!("1h")),
        ("/openProjectTimeEntries", json!([["1", 3]])),
        ("/plankaLabelBaseline/since", json!("yesterday")),
        ("/msTodoLabelBaseline/importance", json!("middle")),
    ] {
        let mut bad = card.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        assert!(
            serde_json::from_value::<CardDocument>(bad).is_err(),
            "{pointer}"
        );
    }
}

#[test]
fn legal_acceptances_and_inactivity_dates_are_typed() {
    use wekan_cli::client::users::{LegalAcceptance, UserRecord};
    let date = "2026-10-02T00:00:00Z";
    let accepted = json!({"version":1,"at":date});
    strict::<LegalAcceptance>(accepted.clone(), &["version", "at"], &[]);
    strict::<UserRecord>(json!({"_id":"u"}), &["_id"], &[]);
    strict::<UserRecord>(
        json!({"_id":"u","legalAcceptances":{"terms":accepted,"privacy":accepted},"loginDisabledAt":date}),
        &["_id"],
        &[
            "/legalAcceptances",
            "/legalAcceptances/terms",
            "/legalAcceptances/privacy",
        ],
    );
    for invalid in [
        json!({"version":"1","at":date}),
        json!({"version":0,"at":date}),
        json!({"version":1,"at":"not-a-date"}),
    ] {
        assert!(
            serde_json::from_value::<UserRecord>(
                json!({"_id":"u","legalAcceptances":{"terms":invalid}})
            )
            .is_err()
        );
    }
    for invalid in [json!(false), json!("not-a-date"), Value::Null] {
        assert!(
            serde_json::from_value::<UserRecord>(json!({"_id":"u","loginDisabledAt":invalid}))
                .is_err()
        );
    }
}

#[test]
fn imported_metadata_and_stored_effort_reject_unmapped_or_invalid_values() {
    use wekan_cli::client::{
        cards::StoredAssigneeEffort,
        metadata::{CardSyncLastSource, JiraProjectCategory, OpenProjectJournal},
    };
    strict::<JiraProjectCategory>(
        json!({"name":"Team","description":"Operations","id":"1"}),
        &["name"],
        &[],
    );
    strict::<OpenProjectJournal>(
        json!({"id":"1","author":"a","comment":"Done","details":["Closed"]}),
        &["details"],
        &[],
    );
    strict::<CardSyncLastSource>(json!({"dueDate":"2026-10-01","reminderDate":""}), &[], &[]);
    strict::<CardSyncLastSource>(json!({"descriptionHash":"a1".repeat(32)}), &[], &[]);
    for hash in [
        Value::Null,
        json!(42),
        json!("a".repeat(63)),
        json!("F".repeat(64)),
        json!("g".repeat(64)),
    ] {
        assert!(
            serde_json::from_value::<CardSyncLastSource>(json!({"descriptionHash":hash})).is_err()
        );
    }
    assert!(serde_json::from_value::<CardSyncLastSource>(json!({"dueDate":1})).is_err());
    assert!(
        serde_json::from_value::<OpenProjectJournal>(json!({"details":[{"raw":"Closed"}]}))
            .is_err()
    );
    let row = json!({"userId":"u","estimatedHours":2,"remainingHours":1});
    strict::<StoredAssigneeEffort>(json!({"75":row}), &[], &["/75"]);
    serde_json::from_value::<StoredAssigneeEffort>(json!({})).unwrap();
    assert!(serde_json::from_value::<StoredAssigneeEffort>(json!({"76":row})).is_err());
    for key in ["userId", "estimatedHours", "remainingHours"] {
        let mut missing = row.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(serde_json::from_value::<StoredAssigneeEffort>(json!({"75":missing})).is_err());
        missing[key] = json!(false);
        assert!(serde_json::from_value::<StoredAssigneeEffort>(json!({"75":missing})).is_err());
    }
}

#[test]
fn synced_start_dates_and_completion_are_independently_optional_and_typed() {
    use wekan_cli::client::metadata::CardSyncLastSource;
    strict::<CardSyncLastSource>(json!({}), &[], &[]);
    for (field, valid, wrong) in [
        ("startDate", json!(""), json!(1)),
        ("startDateMapping", json!("customfield_105"), json!(false)),
        ("dueComplete", json!(false), json!("false")),
    ] {
        strict::<CardSyncLastSource>(json!({field:valid}), &[], &[]);
        for bad in [wrong, Value::Null] {
            assert!(
                serde_json::from_value::<CardSyncLastSource>(json!({field:bad})).is_err(),
                "{field}"
            );
        }
    }
}

#[test]
fn comment_delivery_is_optional_and_rejects_unmapped_or_invalid_metadata() {
    use wekan_cli::client::CommentDocument;
    let date = "2028-04-01T09:00:00.000Z";
    let mut comment = json!({
        "_id":"comment","cardId":"card","boardId":"board","text":"Saved",
        "createdAt":date,"modifiedAt":date,"userId":"author"
    });
    strict::<CommentDocument>(comment.clone(), &[], &[]);
    for private in [
        "jiraCommentSentBaseline",
        "webhookResponsePending",
        "webhookResponseRevision",
    ] {
        let mut invalid = comment.clone();
        invalid[private] = json!("private");
        assert!(serde_json::from_value::<CommentDocument>(invalid).is_err());
    }
    for field in [
        "openProjectCommentSendStartedAt",
        "jiraCommentSendStartedAt",
        "plankaCommentSendStartedAt",
        "todoistSendStartedAt",
        "openProjectSentCommentId",
        "jiraCommentDeliveryId",
        "jiraSentCommentId",
        "plankaSentCommentId",
    ] {
        let mut delivery = comment.clone();
        delivery[field] = if field.ends_with("At") {
            json!(date)
        } else {
            json!("remote")
        };
        strict::<CommentDocument>(delivery.clone(), &[], &[]);
        for bad in [json!(false), Value::Null] {
            delivery[field] = bad;
            assert!(
                serde_json::from_value::<CommentDocument>(delivery.clone()).is_err(),
                "{field}"
            );
        }
        if field.ends_with("At") {
            delivery[field] = json!("invalid date");
            assert!(
                serde_json::from_value::<CommentDocument>(delivery).is_err(),
                "{field}"
            );
        }
    }
    comment["plankaCommentSentBaseline"] =
        json!({"sourceKey":"planka","cardId":"42","text":"Saved"});
    strict::<CommentDocument>(comment.clone(), &[], &["/plankaCommentSentBaseline"]);
    for field in ["sourceKey", "cardId", "text"] {
        let mut invalid = comment.clone();
        invalid["plankaCommentSentBaseline"]
            .as_object_mut()
            .unwrap()
            .remove(field);
        assert!(serde_json::from_value::<CommentDocument>(invalid.clone()).is_err());
        invalid["plankaCommentSentBaseline"][field] = json!(true);
        assert!(serde_json::from_value::<CommentDocument>(invalid).is_err());
    }
    for bad in [Value::Null, json!(["planka", "42", "Saved"])] {
        comment["plankaCommentSentBaseline"] = bad;
        assert!(serde_json::from_value::<CommentDocument>(comment.clone()).is_err());
    }
}

#[test]
fn native_user_channels_and_webhook_delivery_reject_unmapped_fields() {
    use wekan_cli::client::{integrations::WebhookNotificationDelivery, users::channels::*};
    strict::<Passkey>(
        json!({"id":"key","publicKey":"public","counter":0,"transports":["usb"],"name":"Key","createdAt":"2026-10-01T00:00:00Z"}),
        &[
            "id",
            "publicKey",
            "counter",
            "transports",
            "name",
            "createdAt",
        ],
        &[],
    );
    strict::<SqrlIdentity>(
        json!({"idk":"public","suk":"public","vuk":"public","disabled":false,"addedAt":"2026-10-01T00:00:00Z"}),
        &["idk", "disabled", "addedAt"],
        &[],
    );
    strict::<PushSubscription>(
        json!({"endpoint":"https://fcm.googleapis.com/fcm/send/private","keys":{"p256dh":"public","auth":"private"},"createdAt":"2026-10-01T00:00:00Z"}),
        &["endpoint", "keys", "createdAt"],
        &["/keys"],
    );
    strict::<NtfySettings>(
        json!({"enabled":false,"url":"https://ntfy.sh/private","token":"private"}),
        &["enabled", "url", "token"],
        &[],
    );
    strict::<PendingNotification>(
        json!({"_id":"receipt","version":1,"userId":"u","activityId":"a"}),
        &["_id", "version", "userId", "activityId"],
        &[],
    );
    strict::<WebhookNotificationDelivery>(
        json!({"webhook":{"text":false,"dailyTime":"09:30","intervalMinutes":60}}),
        &[],
        &["/webhook"],
    );
    for bad in [
        json!({"webhook":{"text":"false"}}),
        json!({"webhook":{"intervalMinutes":"60"}}),
        json!({"email":{}}),
    ] {
        assert!(serde_json::from_value::<WebhookNotificationDelivery>(bad).is_err());
    }
    let subscription: PushSubscription = serde_json::from_value(json!({"endpoint":"secret-endpoint","keys":{"p256dh":"public-key","auth":"secret-auth"},"createdAt":"2026-10-01T00:00:00Z"})).unwrap();
    let output = format!(
        "{subscription:?}{}",
        serde_json::to_string(&subscription).unwrap()
    );
    assert!(!output.contains("secret-endpoint"));
    assert!(!output.contains("secret-auth"));
    assert!(serde_json::from_value::<Passkey>(json!({"id":"key","publicKey":"public","counter":0,"transports":[],"name":"Key","createdAt":"invalid-date"})).is_err());
    assert!(
        serde_json::from_value::<SqrlIdentity>(
            json!({"idk":"public","disabled":false,"addedAt":"invalid-date"})
        )
        .is_err()
    );
    assert!(serde_json::from_value::<PushSubscription>(json!({"endpoint":"private","keys":{"p256dh":"public","auth":"private"},"createdAt":"invalid-date"})).is_err());
}

#[test]
fn native_presentation_and_recovery_contracts_are_strict() {
    strict::<BoardViewSettings>(
        json!({"revision":"123","autoWidth":false,"defaultListWidth":220,"boardViewSettings":{"board":{"showOnPublic":true,"showOnPrivate":false}},"defaultPublicBoardView":"board","defaultPrivateBoardView":"board","boardViewOrder":["board"],"keys":["board"]}),
        &[
            "boardViewSettings",
            "defaultPublicBoardView",
            "defaultPrivateBoardView",
            "boardViewOrder",
            "keys",
        ],
        &["/boardViewSettings/board"],
    );
    strict::<BoardCardFieldOrder>(
        json!({"cardFieldOrder":["labels"],"keys":["labels"]}),
        &["cardFieldOrder", "keys"],
        &[],
    );
    strict::<DeletedAttachment>(
        json!({"attachmentId":"a","attachmentName":"file.bin","attachmentType":"application/octet-stream","boardId":"b","deletedAt":"2026-10-20T08:00:00Z"}),
        &[
            "attachmentId",
            "attachmentName",
            "attachmentType",
            "boardId",
            "deletedAt",
        ],
        &[],
    );
    strict::<SoftDeleteAttachmentResponse>(
        json!({"deleted":true,"batchId":"batch"}),
        &["deleted"],
        &[],
    );
    strict::<RestoreAttachmentResponse>(json!({"restored":true}), &["restored"], &[]);
}

#[test]
fn native_login_provider_contracts_reject_nested_unknowns() {
    let source = json!({"source":"default","value":null});
    let entry =
        json!({"enabled":source,"id":source,"secret":{"source":"default","hasValue":false}});
    let providers: serde_json::Map<_, _> =
        wekan_cli::client::admin::login_providers::OAUTH_PROVIDER_KEYS
            .iter()
            .map(|key| ((*key).to_owned(), entry.clone()))
            .collect();
    strict::<OauthProviderSettings>(
        json!({"providers":providers,"loginStyle":source,"mergeExistingUsers":source,"allowedEmailDomains":source,"passwordless":source}),
        &[
            "providers",
            "loginStyle",
            "mergeExistingUsers",
            "allowedEmailDomains",
            "passwordless",
        ],
        &[
            "/providers",
            "/providers/google",
            "/providers/google/enabled",
            "/providers/google/id",
            "/providers/google/secret",
            "/loginStyle",
            "/mergeExistingUsers",
            "/allowedEmailDomains",
            "/passwordless",
        ],
    );
    strict::<PasswordlessSettings>(
        json!({"passwordless":{"source":"database","value":"true"}}),
        &["passwordless"],
        &["/passwordless"],
    );
    // An unset default is undefined in authConfigSources and omitted by JSON.
    serde_json::from_value::<PasswordlessSettings>(json!({"passwordless":{"source":"default"}}))
        .unwrap();
}

#[test]
fn native_problem_contracts_reject_top_level_and_nested_unknown_fields() {
    strict::<ProblemsOverview>(
        json!({
            "anyInProgress":true,"inProgress":[{"kind":"migration","active":true,"message":"Running"}],
            "anyProblems":true,"problems":[{"id":"problem","severity":"high","title":"Problem","detail":"Details","count":2}],
            "newProblems":[{"stream":"tests","count":2,"top":[{"bleed":"test","source":"test","count":2,"at":"2026-10-01T00:00:00Z","who":"admin"}]}],"streams":["tests"]
        }),
        &[
            "anyInProgress",
            "inProgress",
            "anyProblems",
            "problems",
            "newProblems",
            "streams",
        ],
        &[
            "/inProgress/0",
            "/problems/0",
            "/newProblems/0",
            "/newProblems/0/top/0",
        ],
    );
    strict::<ProblemPage>(
        json!({
            "stream":"tests","total":1,"limit":50,"skip":0,
            "rows":[{"_id":"event","stream":"tests","at":"2026-10-01T00:00:00Z",
                "location":{"country":"KE","city":"Nairobi","latitude":-1.5,"longitude":36},
                "actors":{"actor":{"kind":"user","value":"alice","count":1,"at":"2026-10-01T00:00:00Z"}}}]
        }),
        &["stream", "total", "limit", "skip", "rows"],
        &["/rows/0", "/rows/0/location", "/rows/0/actors/actor"],
    );
    strict::<ProblemAcknowledgment>(json!({"acknowledged":"tests"}), &["acknowledged"], &[]);
}

#[test]
fn native_bot_and_mail_receipts_are_complete_typed_objects() {
    strict::<BotRunReport>(
        json!({"_id":"run","status":"awaiting_input"}),
        &["_id", "status"],
        &[],
    );
    strict::<InboundEmailReceipt>(json!({"_id":"card"}), &["_id"], &[]);
    serde_json::from_value::<InboundEmailReceipt>(json!({"_id":null})).unwrap();
    strict::<BounceReceipt>(json!({"ok":true,"recorded":1}), &["ok", "recorded"], &[]);
}

#[tokio::test]
async fn inbound_email_transport_preserves_provider_body_without_session_credentials() {
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_bytes, header, method, path},
    };
    let server = MockServer::start().await;
    let client = super::client_from_url(&format!("{}/wekan/", server.uri()));
    let body = b"{ \"signature\": \"original-provider-signature\" }\r\n";
    Mock::given(method("POST"))
        .and(path("/wekan/api/inbound-email"))
        .and(header("content-type", "application/json"))
        .and(body_bytes(body.as_slice()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id":"card"})))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(
        client
            .submit_inbound_email(
                body.to_vec(),
                "application/json",
                reqwest::header::HeaderMap::new(),
            )
            .await
            .unwrap()
            .resource_id
            .as_deref(),
        Some("card")
    );
    let requests = server.received_requests().await.unwrap();
    assert!(!requests[0].headers.contains_key("authorization"));
}

#[tokio::test]
async fn raw_uploads_preserve_file_bytes_and_transport_specific_mime_defaults() {
    use secrecy::SecretString;
    use wekan_cli::client::attachments::{UploadAttachmentRequest, UploadBackgroundRequest};
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_bytes, header, method, path, query_param},
    };

    for background in [false, true] {
        for mime in [None, Some("application/json")] {
            let server = MockServer::start().await;
            let client = super::client_from_url(&format!("{}/wekan/", server.uri()));
            let operation = if background {
                "upload-background"
            } else {
                "upload"
            };
            let bytes = b"{\"content\":\"original bytes\"}\n";
            let mut mock = Mock::given(method("POST"))
                .and(path(format!("/wekan/api/attachment/{operation}")))
                .and(header("content-type", "application/octet-stream"))
                .and(header("authorization", "Bearer raw-upload-token"))
                .and(query_param("boardId", "b"))
                .and(query_param("fileName", "data.json"))
                .and(body_bytes(bytes.as_slice()));
            let expected_mime = mime.or(background.then_some("image/png"));
            if let Some(expected) = expected_mime {
                mock = mock.and(query_param("fileType", expected));
            }
            let mut response = json!({
                "success":true,"attachmentId":"a","fileName":"data.json",
                "fileSize":bytes.len(),"storageBackend":"fs","message":"uploaded"
            });
            if background {
                response["backgroundImageURL"] = json!("/background/a");
            } else {
                mock = mock
                    .and(query_param("swimlaneId", "s"))
                    .and(query_param("listId", "l"))
                    .and(query_param("cardId", "c"));
            }
            mock.respond_with(ResponseTemplate::new(200).set_body_json(response))
                .expect(1)
                .mount(&server)
                .await;
            let token = SecretString::from("raw-upload-token");
            if background {
                client
                    .upload_background_raw(
                        UploadBackgroundRequest {
                            board_id: "b".into(),
                            file_name: "data.json".into(),
                            file_data: bytes.to_vec(),
                            file_type: mime.map(str::to_owned),
                        },
                        &token,
                    )
                    .await
                    .unwrap();
            } else {
                client
                    .upload_attachment_raw(
                        UploadAttachmentRequest {
                            board_id: "b".into(),
                            swimlane_id: "s".into(),
                            list_id: "l".into(),
                            card_id: "c".into(),
                            file_name: "data.json".into(),
                            file_data: bytes.to_vec(),
                            file_type: mime.map(str::to_owned),
                        },
                        &token,
                    )
                    .await
                    .unwrap();
            }
            let requests = server.received_requests().await.unwrap();
            let mime_values: Vec<_> = requests[0]
                .url
                .query_pairs()
                .filter(|(key, _)| key == "fileType")
                .map(|(_, value)| value.into_owned())
                .collect();
            assert_eq!(
                mime_values,
                expected_mime
                    .into_iter()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn conditional_reads_and_batch_results_reject_unknown_fields() {
    use wekan_cli::client::{
        Revision,
        boards::{AssigneeEffortSettings, members::DirectoryMember},
        cards::{
            BoardCardChanges, EffortReceipt, EntryRequirementsError, HistoryEntry,
            bulk::BulkUpdateItem,
        },
        comments::BoardComment,
    };
    for invalid in [
        "",
        "0",
        "01",
        "-1",
        "1.0",
        " 1",
        "1 ",
        "1,2",
        "\"1\"",
        &"9".repeat(79),
    ] {
        assert!(invalid.parse::<Revision>().is_err());
    }
    let raw = "9".repeat(78);
    assert_eq!(
        serde_json::to_value(raw.parse::<Revision>().unwrap()).unwrap(),
        raw
    );
    assert!(serde_json::from_value::<Revision>(json!(12)).is_err());
    strict::<AssigneeEffortSettings>(
        json!({"enabled":true,"unit":"hours","writers":"self"}),
        &["enabled", "unit", "writers"],
        &[],
    );
    strict::<BoardCardChanges>(
        json!({"cards":[{
        "_id":"c","commentsCount":1,"lastCommentAt":null,"attachmentsCount":1,
        "checklistItemsTotal":2,"checklistItemsFinished":0,
        "assigneeEffort":{"unit":"hours","assignees":[{"userId":"u","estimated":2,"remaining":1}],
        "totals":{"estimated":2,"remaining":1}}
    }],"removedIds":["old"]}),
        &["cards", "removedIds"],
        &[
            "/cards/0",
            "/cards/0/assigneeEffort",
            "/cards/0/assigneeEffort/assignees/0",
            "/cards/0/assigneeEffort/totals",
        ],
    );
    strict::<HistoryEntry>(
        json!({"date":"2026-12-01T00:00:00Z","userId":"u","oldValue":null,"newValue":"l"}),
        &["date"],
        &[],
    );
    strict::<EffortReceipt>(json!({"_id":"c","userId":"u"}), &["_id", "userId"], &[]);
    let requirements = json!({
        "error":"Required card fields are missing",
        "code":"list-entry-requirements",
        "missingFields":[{"id":"dueAt","labelKey":"due-date"},{"id":"custom:f","name":"Text"}]
    });
    strict::<EntryRequirementsError>(
        requirements.clone(),
        &["error", "code", "missingFields"],
        &["/missingFields/0", "/missingFields/1"],
    );
    for field in ["id", "labelKey", "name"] {
        let mut invalid = requirements.clone();
        invalid["missingFields"][0][field] = Value::Null;
        assert!(serde_json::from_value::<EntryRequirementsError>(invalid).is_err());
    }
    strict::<BulkUpdateItem>(
        json!({"cardId":"c","status":422,"updated":false,"missingFields":requirements["missingFields"]}),
        &["cardId", "status", "updated"],
        &["/missingFields/0"],
    );
    strict::<DirectoryMember>(
        json!({"userId":"u","isActive":false,"role":null,"fullname":null,"username":null,"initials":null}),
        &[
            "userId", "isActive", "role", "username", "fullname", "initials",
        ],
        &[],
    );
    strict::<DirectoryMember>(
        json!({"userId":"u","isActive":true,"role":"board-admin","fullname":null,"username":"admin","initials":null}),
        &[
            "userId", "isActive", "role", "username", "fullname", "initials",
        ],
        &[],
    );
    strict::<BoardComment>(
        json!({"_id":"reply","createdAt":null,"modifiedAt":null,"comment":"Hello","parentId":"root","cardId":"c","authorId":"u"}),
        &[
            "_id",
            "comment",
            "parentId",
            "cardId",
            "authorId",
            "createdAt",
            "modifiedAt",
        ],
        &[],
    );
}
