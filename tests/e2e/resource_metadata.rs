use super::support::{
    attachment_fixtures::fixture_command,
    live::{LiveApp, run},
    *,
};
use serde_json::{Value, json};

#[tokio::test]
#[ignore = "requires an isolated Wekan v13.65 stack and WEKAN_METADATA_E2E_URL"]
async fn native_resource_fields_and_parent_creation() {
    let server = env::var("WEKAN_METADATA_E2E_URL").unwrap();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = TestDirectory::new("resource-metadata");
    let app = App::with_profile_store(
        ServerSelection::new(Some(server.clone()), Some("default".into()), false),
        CapturingStore::default(),
        FixedPassword(SecretString::from(format!("Metadata-{nonce}!"))),
        FileProfileStore::at(directory.path().to_owned()),
    );
    let user = run(
        &app,
        &server,
        &[
            "auth",
            "register",
            "--username",
            &format!("metadata_{nonce}"),
            "--password-stdin",
        ],
    )
    .await
    .unwrap();
    let board = run(
        &app,
        &server,
        &["board", "create", "--title", "Board fields"],
    )
    .await
    .unwrap();
    let board_id = board["board_id"].as_str().unwrap();
    let lane = board["default_swimlane_id"].as_str().unwrap();
    let list = run(
        &app,
        &server,
        &["list", "create", "--board", board_id, "--title", "Todo"],
    )
    .await
    .unwrap();
    let list_id = list["list_id"].as_str().unwrap();
    let create = [
        "card",
        "create",
        "--board",
        board_id,
        "--list",
        list_id,
        "--swimlane-id",
        lane,
    ];
    let parent = run(
        &app,
        &server,
        &[&create[..], &["--title", "Parent"]].concat(),
    )
    .await
    .unwrap();
    let parent_id = parent["card_id"].as_str().unwrap();
    let child = run(
        &app,
        &server,
        &[&create[..], &["--title", "Child", "--parent-id", parent_id]].concat(),
    )
    .await
    .unwrap();
    let child_id = child["card_id"].as_str().unwrap();
    let get = [
        "card", "get", child_id, "--board", board_id, "--list", list_id,
    ];
    let before = run(&app, &server, &get).await.unwrap();
    assert_eq!(before["parent_id"], parent_id);
    assert_eq!(before.get("parent_ids"), Some(&Value::Null));
    assert!(before["flow"].is_null());
    let updated = run(
        &app,
        &server,
        &[
            "card",
            "update",
            child_id,
            "--board",
            board_id,
            "--list",
            list_id,
            "--sort",
            "0",
            "--description",
            "",
            "--is-over-time",
            "true",
        ],
    )
    .await
    .unwrap();
    assert_eq!(updated["card_id"], child_id);
    let after = run(&app, &server, &get).await.unwrap();
    assert_eq!(after["sort"], 0);
    assert_eq!(after["description"], "");
    assert_eq!(after["is_overtime"], true);

    assert_ne!(before["revision"], after["revision"]);
    let stale = run(
        &app,
        &server,
        &[
            "card",
            "update",
            child_id,
            "--board",
            board_id,
            "--list",
            list_id,
            "--revision",
            before["revision"].as_str().unwrap(),
            "--title",
            "Stale",
        ],
    )
    .await
    .unwrap_err();
    assert_eq!(stale.details().http_status, Some(412));
    // The bulk route rejects customFields inside fields, even for an empty array.
    let invalid_edit = json!([{
        "cardId": child_id, "revision": after["revision"], "fields": {"customFields":[]}
    }]);
    let response = execute_live_api_output(
        &app,
        &server,
        &[
            "request",
            "PUT",
            &format!("/api/boards/{board_id}/cards/bulk"),
            "--json",
            &invalid_edit.to_string(),
            "--yes",
        ],
        OutputFormat::Json,
    )
    .await;
    let invalid: Value = serde_json::from_slice(&response).unwrap();
    let rejected = &invalid["data"]["body"]["value"]["results"][0];
    assert_eq!(rejected["status"], 400);
    assert_eq!(rejected["updated"], false);

    let malformed = json!([{
        "cardId":child_id, "revision":after["revision"], "fields":["reason","renamed"]
    }])
    .to_string();
    let error = run(
        &app,
        &server,
        &[
            "card", "bulk", "update", "--board", board_id, "--cards", &malformed,
        ],
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::InvalidInput);
    assert_eq!(run(&app, &server, &get).await.unwrap()["title"], "Child");

    let updates = json!([{
        "cardId":child_id, "revision":after["revision"],
        "fields":{
            "title":"Updated child", "description":"Clear me", "dueAt":"2030-02-01T00:00:00Z",
            "assignees":[user["user_id"]], "members":[user["user_id"]]
        }
    }])
    .to_string();
    let batch = [
        "card", "bulk", "update", "--board", board_id, "--cards", &updates,
    ];
    let mut missing_board = batch;
    missing_board[4] = "missing";
    let error = run(&app, &server, &missing_board).await.unwrap_err();
    assert_eq!(error.code(), ErrorCode::NotFound);
    assert_eq!(error.details().http_status, Some(404));
    assert!(error.message().contains("board"));
    assert!(error.details().batch_result.is_none());
    let changed = run(&app, &server, &batch).await.unwrap();
    assert_eq!(changed["results"][0]["updated"], true);
    let stale = run(&app, &server, &batch).await.unwrap_err();
    assert_eq!(stale.code(), ErrorCode::BatchIncomplete);
    let populated = run(&app, &server, &get).await.unwrap();
    assert_eq!(populated["description"], "Clear me");
    assert!(populated["due_at"].is_string());
    assert_eq!(populated["assignees"], json!([user["user_id"]]));
    assert_eq!(populated["members"], json!([user["user_id"]]));
    let mixed = json!([
        {"cardId":child_id,"revision":after["revision"],"fields":{"title":"Stale child"}},
        {"cardId":parent_id,"revision":run(&app,&server,&["card","get",parent_id]).await.unwrap()["revision"],"fields":{"title":"Changed parent"}}
    ]).to_string();
    let error = run(
        &app,
        &server,
        &[
            "card", "bulk", "update", "--board", board_id, "--cards", &mixed,
        ],
    )
    .await
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::BatchIncomplete);
    assert_eq!(
        run(&app, &server, &get).await.unwrap()["title"],
        "Updated child"
    );
    assert_eq!(
        run(&app, &server, &["card", "get", parent_id])
            .await
            .unwrap()["title"],
        "Changed parent"
    );
    let clear = json!([{
        "cardId": child_id, "revision":populated["revision"],
        "fields":{"description":null, "dueAt":null, "members":null, "assignees":null}
    }])
    .to_string();
    run(
        &app,
        &server,
        &[
            "card", "bulk", "update", "--board", board_id, "--cards", &clear,
        ],
    )
    .await
    .unwrap();
    let cleared = run(&app, &server, &get).await.unwrap();
    assert_eq!(cleared["title"], "Updated child");
    assert_eq!(cleared["description"], "");
    assert_eq!(cleared["due_at"], Value::Null);
    assert_eq!(cleared["members"], json!([]));
    assert_eq!(cleared["assignees"], json!([]));
    let missing_history = run(
        &app,
        &server,
        &["card", "history", "missing", "--board", board_id],
    )
    .await
    .unwrap_err();
    assert_eq!(missing_history.details().http_status, Some(404));
    assert_eq!(missing_history.code(), ErrorCode::NotFound);
    assert!(missing_history.message().contains("card"));
    let history = run(
        &app,
        &server,
        &[
            "card", "history", child_id, "--board", board_id, "--field", "dueAt", "--limit", "5",
            "--offset", "0",
        ],
    )
    .await
    .unwrap();
    let changes = history["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[0]["old_value"], populated["due_at"]);
    assert!(changes[0]["new_value"].is_null());
    assert_eq!(changes[1]["new_value"], populated["due_at"]);
    assert!(changes[1]["old_value"].is_null());
    let page = run(
        &app,
        &server,
        &[
            "card", "history", child_id, "--board", board_id, "--field", "dueAt", "--limit", "1",
            "--offset", "1",
        ],
    )
    .await
    .unwrap();
    assert_eq!(page["changes"], json!([changes[1]]));
    let since = "2020-01-01T00:00:00Z";
    for options in [&[][..], &["--modified-since", since]] {
        let cards = run(
            &app,
            &server,
            &[&["card", "list", "--board", board_id][..], options].concat(),
        )
        .await
        .unwrap();
        assert!(
            cards["cards"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["card_id"] == child_id && c["title"] == "Updated child")
        );
    }
    let detail = run(&app, &server, &get).await.unwrap();
    let boundary = ["created_at", "date_last_activity", "modified_at"]
        .into_iter()
        .filter_map(|key| detail[key].as_str())
        .max()
        .unwrap();
    let delta = run(
        &app,
        &server,
        &[
            "card",
            "list",
            "--board",
            board_id,
            "--modified-since",
            boundary,
        ],
    )
    .await
    .unwrap();
    assert!(
        delta["cards"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["card_id"] == child_id)
    );
    let token = app
        .credential_store()
        .credential
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .3
        .clone();
    let client = reqwest::Client::new();
    // v13.65 parseCardScalarFields rejects these at item level even in a 200 batch.
    for field in ["title", "sort", "isOverTime"] {
        let response = client
            .put(format!("{server}/api/boards/{board_id}/cards/bulk"))
            .bearer_auth(&token)
            .json(&json!({"cards":[{
                "cardId":child_id, "revision":detail["revision"], "fields":{field:null}
            }]}))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        let body: Value = response.json().await.unwrap();
        assert_eq!(
            body["results"],
            json!([{
                "cardId":child_id,"status":400,"updated":false,"reason":format!("Invalid {field}")
            }])
        );
    }
    let unchanged = run(&app, &server, &get).await.unwrap();
    assert_eq!(unchanged["revision"], detail["revision"]);
    verify_revision_headers(&client, &server, &token, board_id, list_id, lane, child_id).await;
    for (resource, parameter) in [("cards", "modifiedSince"), ("comments", "since")] {
        let response = client
            .get(format!(
                "{server}/api/boards/{board_id}/{resource}?{parameter}=invalid"
            ))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 400);
        let body: Value = serde_json::from_slice(&response.bytes().await.unwrap()).unwrap();
        assert_eq!(
            body,
            json!({"error": format!("{parameter} must be an ISO timestamp with a time zone")})
        );
    }
    let directory_members = run(
        &app,
        &server,
        &[
            "board",
            "member",
            "list",
            "--board",
            board_id,
            "--directory",
        ],
    )
    .await
    .unwrap();
    assert_eq!(directory_members["members"][0]["user_id"], user["user_id"]);
    let original_board = run(&app, &server, &["board", "get", board_id])
        .await
        .unwrap();
    let label = run(
        &app,
        &server,
        &[
            "board",
            "label",
            "add",
            "--board",
            board_id,
            "--name",
            "Temporary",
        ],
    )
    .await
    .unwrap();
    let label_id = label["label_id"].as_str().unwrap();
    verify_denied_label_deletion(&server, &token, board_id, label_id, nonce).await;
    let board_doc = run(&app, &server, &["board", "get", board_id])
        .await
        .unwrap();
    assert!(
        board_doc["labels"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["label_id"] == label_id)
    );
    run(
        &app,
        &server,
        &[
            "card",
            "bulk",
            "labels",
            "--board",
            board_id,
            "--card",
            child_id,
            "--add-label",
            label_id,
        ],
    )
    .await
    .unwrap();
    let stale = run(
        &app,
        &server,
        &[
            "board",
            "label",
            "delete",
            label_id,
            "--board",
            board_id,
            "--revision",
            original_board["revision"].as_str().unwrap(),
            "--yes",
        ],
    )
    .await
    .unwrap_err();
    assert_eq!(stale.details().http_status, Some(412));
    assert_eq!(
        run(&app, &server, &get).await.unwrap()["label_ids"],
        json!([label_id])
    );
    let removed = run(
        &app,
        &server,
        &[
            "board",
            "label",
            "delete",
            label["label_id"].as_str().unwrap(),
            "--board",
            board_id,
            "--revision",
            board_doc["revision"].as_str().unwrap(),
            "--yes",
        ],
    )
    .await
    .unwrap();
    assert_eq!(removed["deleted"], true);
    let board_after = run(&app, &server, &["board", "get", board_id])
        .await
        .unwrap();
    assert!(
        board_after["labels"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["label_id"] != label_id)
    );
    assert_eq!(
        run(&app, &server, &get).await.unwrap()["label_ids"],
        json!([])
    );
    let create_comment = [
        "comment", "create", "--board", board_id, "--card", child_id, "--text",
    ];
    let root = run(
        &app,
        &server,
        &[&create_comment[..], &["Question"]].concat(),
    )
    .await
    .unwrap();
    let parent = root["comment_id"].as_str().unwrap();
    run(
        &app,
        &server,
        &[&create_comment[..], &["Answer", "--parent-id", parent]].concat(),
    )
    .await
    .unwrap();
    let comments = run(
        &app,
        &server,
        &["comment", "list", "--board", board_id, "--since", since],
    )
    .await
    .unwrap();
    assert!(
        comments["comments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["parent_id"] == parent && c["text"] == "Answer")
    );

    let missing_parent = run(
        &app,
        &server,
        &[
            &create_comment[..],
            &["Invalid reply", "--parent-id", "Missing123"],
        ]
        .concat(),
    )
    .await
    .unwrap_err();
    assert_eq!(missing_parent.details().http_status, Some(404));
    assert_eq!(missing_parent.code(), ErrorCode::NotFound);
    assert!(missing_parent.message().contains("parent comment"));
    assert!(!missing_parent.message().contains("disabled"));
    assert_eq!(
        missing_parent.details().server_error.as_deref(),
        Some("Parent comment not found")
    );
    let future = "2099-01-01T00:00:00Z";
    let future_comments = run(
        &app,
        &server,
        &["comment", "list", "--board", board_id, "--since", future],
    )
    .await
    .unwrap();
    assert_eq!(future_comments["comments"], json!([]));
    let future_cards = run(
        &app,
        &server,
        &[
            "card",
            "list",
            "--board",
            board_id,
            "--modified-since",
            future,
        ],
    )
    .await
    .unwrap();
    assert_eq!(future_cards["cards"], json!([]));
    assert_eq!(future_cards["removed_ids"], json!([]));
    let boundary = comments["comments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["comment_id"] == parent)
        .unwrap()["modified_at"]
        .as_str()
        .unwrap();
    let on_boundary = run(
        &app,
        &server,
        &["comment", "list", "--board", board_id, "--since", boundary],
    )
    .await
    .unwrap();
    assert!(
        on_boundary["comments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["comment_id"] == parent)
    );

    let assignee = user["user_id"].as_str().unwrap();
    run(
        &app,
        &server,
        &[
            "card",
            "update",
            child_id,
            "--board",
            board_id,
            "--list",
            list_id,
            "--assignee",
            assignee,
        ],
    )
    .await
    .unwrap();
    let effort = [
        "card",
        "effort",
        child_id,
        "--board",
        board_id,
        "--assignee",
        assignee,
    ];
    let set = [&effort[..], &["--estimated", "2", "--remaining", "1"]].concat();
    assert_eq!(
        run(&app, &server, &set)
            .await
            .unwrap_err()
            .details()
            .http_status,
        Some(409)
    );
    fixture_command(
        "mongodb",
        "mongosh",
        r#"
        const dbw=db.getSiblingDB('wekan');
        dbw.boards.updateOne({_id:p.id},{$set:{assigneeEffortSettings:{enabled:true,unit:'hours',writers:'self'}}});
        print('{}');
    "#,
        &json!({"id":board_id}),
    );
    // With effort enabled the parent card exists, but has no assignees.
    let mut unassigned = set.clone();
    unassigned[2] = parent_id;
    let rejected = run(&app, &server, &unassigned).await.unwrap_err();
    assert_eq!(rejected.details().http_status, Some(404));
    assert_eq!(rejected.code(), ErrorCode::NotFound);
    assert!(rejected.message().contains("assignee"));
    assert_eq!(
        rejected.details().server_error.as_deref(),
        Some("Assignee not found")
    );
    let field = run(
        &app,
        &server,
        &[
            "custom-field",
            "create",
            "--board",
            board_id,
            "--name",
            "Search",
            "--type",
            "text",
        ],
    )
    .await
    .unwrap();
    let field_id = field["custom_field_id"].as_str().unwrap();
    let fields = json!([{"_id":field_id,"value":"findme"}]).to_string();
    run(
        &app,
        &server,
        &[
            "card",
            "update",
            child_id,
            "--board",
            board_id,
            "--list",
            list_id,
            "--custom-fields",
            &fields,
        ],
    )
    .await
    .unwrap();
    let search = [
        "card",
        "find-by-custom-field",
        "--board",
        board_id,
        "--custom-field",
        field_id,
        "--value",
        "findme",
    ];
    let initial = run(&app, &server, &search).await.unwrap();
    assert!(initial["cards"][0]["assignee_effort"].is_null());
    run(&app, &server, &set).await.unwrap();
    let card = run(&app, &server, &get).await.unwrap();
    assert_eq!(card["assignee_effort"]["totals"]["remaining"], 1);
    let found = run(&app, &server, &search).await.unwrap();
    let stored = found["cards"][0]["assignee_effort"].as_object().unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(
        stored.values().next().unwrap(),
        &json!({"user_id":assignee,"estimated_hours":2,"remaining_hours":1})
    );
    run(&app, &server, &[&effort[..], &["--clear"]].concat())
        .await
        .unwrap();
    assert_eq!(
        run(&app, &server, &search).await.unwrap()["cards"][0]["assignee_effort"],
        json!({})
    );
    let cleared = run(&app, &server, &get).await.unwrap();
    assert_eq!(
        cleared["assignee_effort"]["totals"],
        json!({"estimated":0,"remaining":0})
    );
    assert_eq!(cleared["assignee_effort"]["assignees"], json!([]));
    verify_list_binding_and_sync(&app, &server, board_id, list_id, child_id, lane).await;
    let board_doc = run(&app, &server, &["board", "get", board_id])
        .await
        .unwrap();
    assert_eq!(board_doc["assignee_effort_settings"]["enabled"], true);
    fixture_command(
        "mongodb",
        "mongosh",
        r#"
        db.getSiblingDB('wekan').boards.updateOne({_id:p.id},{$unset:{assigneeEffortSettings:1}});
        print('{}');
    "#,
        &json!({"id":board_id}),
    );

    // UI-owned optional metadata uses the same stored shapes as the tagged model writers.
    fixture_command(
        "mongodb",
        "mongosh",
        r#"
        const w = db.getSiblingDB('wekan');
        w.boards.updateOne({_id:p.board}, {$set:{
            commitmentListId:p.list, personWipLimit:3, allowsListPolicies:true,
            cardSettingsSectionOrder:['labels'], cardSettingsHiddenOnCard:['date'],
            shopSettings:{enabled:false,title:'Test shop',intro:'',currency:'EUR',priceFieldId:'',
                skuFieldId:'',stockFieldId:'',saleListIds:[],categoryLabelIds:[],ordersBoardId:'',
                ordersListId:'',guestCheckout:false,termsUrl:'',vatPercent:0,pricesIncludeVat:true,
                referenceType:'none',decrementStock:false,confirmationEmail:false,
                paymentMethods:[{id:'cash',enabled:true,method:{type:'cash',details:'On pickup'}}],
                updatedBy:p.user,updatedAt:new Date()}
        }});
        w.lists.updateOne({_id:p.list}, {$set:{policy:'Review before moving', split:true,
          syncSource:{type:'jira', enabled:false, statusId:'abc',filterId:'abc',openProjectTimeActivityId:1,openProjectTimeSince:new Date(),jiraServicePublicCommentsSince:new Date(),plankaLabelWriteBackSince:new Date(),msTodoLabelWriteBackSince:new Date(),jiraLabelWriteBackSince:new Date(),trelloStateSince:new Date(),mstodoStateSince:new Date(),googleTaskOrderWriteBackSince:new Date(),googleTaskParentWriteBackSince:new Date(),googleTasksStateSince:new Date(),todoistStateSince:new Date(),notionBodyAfter:'abc'}}});
        w.cards.updateOne({_id:p.card}, {$set:{
            flow:{blocked:true,blockedReason:'Waiting',blockedBy:p.user,blockedAt:new Date(),
                  classOfService:'expedite',moscow:'must',wsjf:{businessValue:8},splitDoneListId:p.list},
            estimatedHours:2.5,billable:false, shownFields:['descriptionText'],hiddenFields:['stickers']
        }});
        w.users.updateOne({_id:p.user}, {$set:{
            'profile.cardSettingsSplit':45,'profile.cardDetailsWidth':65,
            'profile.drawingColors':['#112233'],'profile.keepAddCardFormOpen':true
        }});
        print('{}');
    "#,
        &json!({"board":board_id,"list":list_id,"card":child_id,"user":user["user_id"]}),
    );
    let card = run(&app, &server, &get).await.unwrap();
    assert_eq!(card["flow"]["wsjf"]["business_value"], 8);
    assert_eq!(card["flow"]["split_done_list_id"], list_id);
    assert_eq!(card["estimated_hours"], 2.5);
    assert_eq!(card["billable"], false);
    assert_eq!(card["shown_fields"], json!(["descriptionText"]));
    assert_eq!(card["hidden_fields"], json!(["stickers"]));
    let board = run(&app, &server, &["board", "get", board_id])
        .await
        .unwrap();
    assert_eq!(
        board["shop_settings"]["payment_methods"][0]["method"]["details"],
        "On pickup"
    );
    assert_eq!(board["shop_settings"]["updated_by"], user["user_id"]);
    assert!(board["shop_settings"]["updated_at"].is_string());
    let copied = run(&app, &server, &["board", "copy", board_id])
        .await
        .unwrap();
    let copied_id = copied["board_id"].as_str().unwrap();
    let copied = run(&app, &server, &["board", "get", copied_id])
        .await
        .unwrap();
    assert_eq!(copied["shop_settings"]["title"], "Test shop");
    assert!(copied["shop_settings"]["updated_by"].is_null());
    assert!(copied["shop_settings"]["updated_at"].is_null());
    let destination = directory.path().join("copied-board.json");
    run(
        &app,
        &server,
        &[
            "board",
            "export",
            copied_id,
            "--format",
            "json",
            "--destination",
            destination.to_str().unwrap(),
        ],
    )
    .await
    .unwrap();
    let exported: Value = serde_json::from_slice(&std::fs::read(destination).unwrap()).unwrap();
    assert_eq!(exported["shopSettings"]["title"], "Test shop");
    assert!(exported["shopSettings"].get("updatedBy").is_none());
    assert!(exported["shopSettings"].get("updatedAt").is_none());
    assert_eq!(board["person_wip_limit"], 3);
    assert_eq!(board["commitment_list_id"], list_id);
    let list = run(
        &app,
        &server,
        &["list", "get", list_id, "--board", board_id],
    )
    .await
    .unwrap();
    assert_eq!(list["policy"], "Review before moving");
    assert_eq!(list["split"], true);
    assert_eq!(list["sync_source"]["open_project_time_activity_id"], 1);
    assert_eq!(list["sync_source"]["status_id"], "abc");
    assert!(list["sync_source"]["ms_todo_label_write_back_since"].is_string());
    let me = run(&app, &server, &["user", "current"]).await.unwrap();
    assert_eq!(me["profile"]["drawing_colors"], json!(["#112233"]));
    for (option, id) in [("--list", list_id), ("--swimlane", lane)] {
        let batch = run(
            &app,
            &server,
            &["card", "list", "--board", board_id, option, id],
        )
        .await
        .unwrap();
        let listed = batch["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["card_id"] == child_id)
            .unwrap();
        for key in [
            "board_id",
            "modified_at",
            "date_last_activity",
            "label_ids",
            "members",
            "custom_fields",
        ] {
            assert_eq!(listed[key], card[key], "{option} {key}");
        }
    }
    let settings = run(
        &app,
        &server,
        &[
            "board",
            "card-settings",
            "update",
            "--board",
            board_id,
            "--allows-blocked-on-card",
            "true",
        ],
    )
    .await
    .unwrap();
    assert_eq!(
        settings["settings"]["allows_blocked_on_card"],
        Value::Bool(true)
    );
    let settings = run(
        &app,
        &server,
        &[
            "admin",
            "settings",
            "update",
            "--login-background-color",
            "#314159",
        ],
    )
    .await
    .unwrap();
    assert_eq!(settings["settings"]["login_background_color"], "#314159");
    run(
        &app,
        &server,
        &[
            "card", "delete", child_id, "--board", board_id, "--list", list_id, "--yes",
        ],
    )
    .await
    .unwrap();
    let missing = run(&app, &server, &get).await.unwrap_err();
    assert_eq!(missing.details().http_status, Some(404));

    run(
        &app,
        &server,
        &[
            "card", "archive", parent_id, "--board", board_id, "--list", list_id,
        ],
    )
    .await
    .unwrap();
    let delta = run(
        &app,
        &server,
        &[
            "card",
            "list",
            "--board",
            board_id,
            "--modified-since",
            since,
        ],
    )
    .await
    .unwrap();
    assert!(
        delta["removed_ids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| id == parent_id)
    );
    assert_large_card_collections(&app, &server, board_id, list_id, lane).await;
}

async fn verify_revision_headers(
    client: &reqwest::Client,
    server: &str,
    token: &str,
    board: &str,
    list: &str,
    lane: &str,
    card: &str,
) {
    async fn read_revision(response: reqwest::Response) -> (String, Value) {
        assert_eq!(response.status(), 200);
        let etag = response.headers()[reqwest::header::ETAG]
            .to_str()
            .unwrap()
            .to_owned();
        let body: Value = response.json().await.unwrap();
        assert_eq!(etag, format!("\"{}\"", body["revision"].as_str().unwrap()));
        (etag, body)
    }
    let base = format!("{server}/api/boards/{board}");
    for url in [
        base.clone(),
        format!("{base}/lists/{list}"),
        format!("{base}/swimlanes/{lane}"),
        format!("{base}/lists/{list}/cards/{card}"),
        format!("{server}/api/cards/{card}"),
    ] {
        read_revision(client.get(url).bearer_auth(token).send().await.unwrap()).await;
    }
    let url = format!("{base}/boardViewSettings");
    let read = || client.get(&url).bearer_auth(token).send();
    let (etag, _) = read_revision(read().await.unwrap()).await;
    let update = |width| {
        client
            .put(&url)
            .bearer_auth(token)
            .header(reqwest::header::IF_MATCH, &etag)
            .json(&json!({"defaultListWidth":width}))
            .send()
    };
    let (new_etag, _) = read_revision(update(420).await.unwrap()).await;
    assert_ne!(new_etag, etag);
    assert_eq!(update(430).await.unwrap().status(), 412);
    let (_, current) = read_revision(read().await.unwrap()).await;
    assert_eq!(current["defaultListWidth"], 420);
}

async fn verify_denied_label_deletion(
    server: &str,
    token: &str,
    board: &str,
    label: &str,
    nonce: u128,
) {
    // W13-006. Only use a disposable member on this isolated test stack.
    let canonical = ServerUrl::parse(server).unwrap();
    let (_dir, member, id) =
        register_live_board_role(server, canonical.as_str(), token, board, nonce, "normal").await;
    let get = ["board", "get", board];
    let current = run(&member, server, &get).await.unwrap();
    let error = run(
        &member,
        server,
        &[
            "board",
            "label",
            "delete",
            label,
            "--board",
            board,
            "--revision",
            current["revision"].as_str().unwrap(),
            "--yes",
        ],
    )
    .await
    .unwrap_err();
    assert_eq!(error.details().http_status, Some(403));
    let state = fixture_command(
        "mongodb",
        "mongosh",
        r#"
        const users = db.getSiblingDB('wekan').users;
        for (let i = 0; i < 50; i++) {
            const u = users.findOne({_id:p.id}, {loginDisabled:1, 'services.securityBlock.source':1});
            if (u.loginDisabled || i === 49) {
                print(JSON.stringify({disabled:u.loginDisabled, source:u.services?.securityBlock?.source}));
                break;
            }
            sleep(100);
        }
    "#,
        &json!({"id":id}),
    );
    assert_eq!(state, json!({"disabled":true,"source":"rest:board-admin"}));
    assert_eq!(
        run(&member, server, &get)
            .await
            .unwrap_err()
            .details()
            .http_status,
        Some(401)
    );
}

async fn assert_large_card_collections(
    app: &LiveApp,
    server: &str,
    board_id: &str,
    list_id: &str,
    lane: &str,
) {
    let field = run(
        app,
        server,
        &[
            "custom-field",
            "create",
            "--board",
            board_id,
            "--name",
            "Notes",
            "--type",
            "text",
        ],
    )
    .await
    .unwrap();
    let field_id = field["custom_field_id"].as_str().unwrap();
    let input = json!(vec![json!({"title":"Card with notes"}); 20]).to_string();
    let created = run(
        app,
        server,
        &[
            "card",
            "bulk",
            "create",
            "--board",
            board_id,
            "--list",
            list_id,
            "--swimlane-id",
            lane,
            "--cards",
            &input,
        ],
    )
    .await
    .unwrap();
    let card_ids: Vec<_> = created["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["card_id"].as_str().unwrap())
        .collect();
    assert_eq!(card_ids.len(), 20);
    // Twenty 64 KiB text values alone exceed the old 1 MiB collection limit.
    let notes = "x".repeat(64 * 1024);
    let stored = fixture_command(
        "mongodb",
        "mongosh",
        r#"
        const w = db.getSiblingDB('wekan');
        const result = w.cards.updateMany({_id: {$in: p.cards}}, {
            $set: {customFields: [{_id: p.field, value: p.notes}]}
        });
        print(JSON.stringify({matched: result.matchedCount}));
    "#,
        &json!({"cards":card_ids,"field":field_id,"notes":notes}),
    );
    assert_eq!(stored["matched"], card_ids.len());

    for options in [&[][..], &["--list", list_id], &["--swimlane", lane]] {
        let batch = run(
            app,
            server,
            &[&["card", "list", "--board", board_id][..], options].concat(),
        )
        .await
        .unwrap();
        let cards = batch["cards"].as_array().unwrap();
        for id in &card_ids {
            let listed = cards.iter().find(|card| card["card_id"] == *id).unwrap();
            let field = &listed["custom_fields"][0];
            assert_eq!(field["custom_field_id"], field_id);
            assert!(
                field["value"].as_str() == Some(notes.as_str()),
                "{options:?} {id}"
            );
        }
    }
}
async fn verify_list_binding_and_sync(
    app: &LiveApp,
    server: &str,
    board: &str,
    list: &str,
    card: &str,
    original: &str,
) {
    let lane = run(
        app,
        server,
        &["swimlane", "create", "--board", board, "--title", "Lane B"],
    )
    .await
    .unwrap();
    let lane = lane["swimlane_id"].as_str().unwrap();
    let update = ["list", "update", list, "--board", board];
    let get = ["card", "get", card, "--board", board, "--list", list];
    for (flags, binding, actual) in [
        (&["--swimlane-id", lane][..], lane, lane),
        (&["--clear-swimlane"][..], "", lane),
        (&["--swimlane-id", original][..], original, original),
    ] {
        let receipt = run(app, server, &[&update[..], flags].concat())
            .await
            .unwrap();
        assert_eq!(receipt["updated_fields"], json!(["swimlane_id"]));
        let row = run(app, server, &["list", "get", list, "--board", board])
            .await
            .unwrap();
        assert_eq!(row["swimlane_id"], binding);
        assert_eq!(run(app, server, &get).await.unwrap()["swimlane_id"], actual);
    }
    // Reapplying the same binding leaves cards in other lanes alone.
    let other = run(
        app,
        server,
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
            "Other lane",
        ],
    )
    .await
    .unwrap();
    run(
        app,
        server,
        &[&update[..], &["--swimlane-id", original]].concat(),
    )
    .await
    .unwrap();
    let other = run(
        app,
        server,
        &["card", "get", other["card_id"].as_str().unwrap()],
    )
    .await
    .unwrap();
    assert_eq!(other["swimlane_id"], lane);
    let created = run(
        app,
        server,
        &[
            "checklist",
            "create",
            "--board",
            board,
            "--card",
            card,
            "--title",
            "Remote",
            "--item",
            "Task",
        ],
    )
    .await
    .unwrap();
    let checklist = created["checklist_id"].as_str().unwrap();
    let read = [
        "checklist",
        "get",
        checklist,
        "--board",
        board,
        "--card",
        card,
    ];
    let before = run(app, server, &read).await.unwrap();
    assert!(before["planka_remote_id"].is_null());
    let item = before["items"][0]["item_id"].as_str().unwrap();
    fixture_command(
        "mongodb",
        "mongosh",
        r#"
        const w=db.getSiblingDB('wekan');
        w.cards.updateOne({_id:p.card},{$set:{syncLastSource:{title:'Task',dueDate:'2026-12-11T16:45:00.000Z',reminderDate:''}}});
        const fields={plankaRemoteId:'remote',plankaSyncTitle:'Remote',plankaSyncSourceKey:'source',plankaSyncSort:2,plankaCreateStartedAt:new Date()};
        w.checklists.updateOne({_id:p.checklist},{$set:fields});
        w.checklistItems.updateOne({_id:p.item},{$set:{...fields,plankaSyncFinished:false}});
        print('{}');
    "#,
        &json!({"card":card,"checklist":checklist,"item":item}),
    );
    let detail = run(app, server, &read).await.unwrap();
    assert_eq!(detail["planka_remote_id"], "remote");
    assert_eq!(detail["planka_sync_sort"], 2);
    let item_get = [
        "checklist",
        "item",
        "get",
        item,
        "--checklist",
        checklist,
        "--board",
        board,
        "--card",
        card,
    ];
    let task = run(app, server, &item_get).await.unwrap();
    assert_eq!(task["planka_sync_finished"], false);
    for provider in ["focalboard", "fizzy", "basecamp", "businessmap"] {
        assert_eq!(
            task.get(format!("{provider}_sync_baseline")),
            Some(&Value::Null)
        );
        assert_eq!(
            task.get(format!("{provider}_sync_source_key")),
            Some(&Value::Null)
        );
    }
    assert_eq!(task.get("planner_sync_baseline"), Some(&Value::Null));
    assert_eq!(task.get("planner_sync_source_key"), Some(&Value::Null));
    let detail = run(app, server, &get).await.unwrap();
    assert_eq!(detail.get("open_project_time_entries"), Some(&Value::Null));
    assert_eq!(detail.get("jira_synced_member_ids"), Some(&Value::Null));
    assert_eq!(
        detail["sync_last_source"]["due_date"],
        "2026-12-11T16:45:00.000Z"
    );
    assert_eq!(detail["sync_last_source"]["reminder_date"], "");
    assert_eq!(
        detail["sync_last_source"].get("description_hash"),
        Some(&Value::Null)
    );
    assert_eq!(detail["checklists"][0]["planka_sync_source_key"], "source");

    // Mirror the linked records from listSyncChecklists.js and listSyncTextMerge.js
    // on separate cards without requiring external provider credentials.
    let notion_id = other["card_id"].as_str().unwrap();
    let key = json!([
        "plannerapi",
        "https://graph.microsoft.com",
        "Plan_1/Bucket_1"
    ])
    .to_string();
    let digest = "ab".repeat(32);
    let baseline = json!({"title":"Check draft","sort":0,"isFinished":true});
    fixture_command(
        "mongodb",
        "mongosh",
        r#"
        const w=db.getSiblingDB('wekan');
        w.checklistItems.updateOne({_id:p.item}, {
            $unset:{plankaRemoteId:'',plankaSyncTitle:'',plankaSyncSourceKey:'',plankaSyncSort:'',plankaCreateStartedAt:'',plankaSyncFinished:''},
            $set:{plannerSyncSourceKey:p.key,plannerSyncBaseline:p.baseline}
        });
        w.cards.updateOne({_id:p.notion},{$set:{syncSourceType:'notionapi',syncLastSource:{title:'Task',descriptionHash:p.digest}}});
        // Mirror the stored output of listSyncChecklists.js, one item per source.
        const template=w.checklistItems.findOne({_id:p.item});
        delete template.plannerSyncBaseline;
        delete template.plannerSyncSourceKey;
        for (const provider of ['basecamp','businessmap','focalboard','fizzy']) {
            const dated=['basecamp','businessmap'].includes(provider);
            const values={...p.baseline,...(dated ? {dueAt:new Date('2026-12-10T00:00:00Z')} : {})};
            w.checklistItems.insertOne({...template,_id:p.item+provider,...values,
                [provider+'SyncSourceKey']:provider,[provider+'SyncBaseline']:values});
        }
        for (const value of Object.values(p.sync)) {
            if (value?.since) value.since = new Date(value.since);
        }
        p.sync.syncArchivedFromSourceAt = new Date(p.sync.syncArchivedFromSourceAt);
        w.cards.updateOne({_id:p.card},{$set:p.sync});
        print('{}');
        "#,
        &json!({"item":item,"key":key,"baseline":baseline,"notion":notion_id,"digest":digest,
            "card":card,"sync":synced_card_fields()}),
    );
    for provider in ["focalboard", "fizzy", "basecamp", "businessmap"] {
        let id = format!("{item}{provider}");
        let mut args = item_get;
        args[3] = &id;
        let linked = run(app, server, &args).await.unwrap();
        assert_eq!(linked[format!("{provider}_sync_source_key")], provider);
        let values = &linked[format!("{provider}_sync_baseline")];
        assert_eq!(values["is_finished"], true);
        assert_eq!(
            values["due_at"].is_string(),
            matches!(provider, "basecamp" | "businessmap")
        );
    }
    for args in [&["card", "get", card][..], &get] {
        let synced = run(app, server, args).await.unwrap();
        assert_eq!(synced["open_project_time_entries"][0]["hours"], 1.5);
        assert_eq!(synced["open_project_time_entries_omitted"], 2);
        assert_eq!(synced["jira_synced_member_ids"], json!(["member"]));
        assert_eq!(synced["sync_ms_todo_previous_status"], "waitingOnOthers");
        assert_eq!(
            synced["sync_archived_from_source_at"],
            "2026-12-10T00:00:00.000Z"
        );
        assert_eq!(synced["sync_todoist_occurrence"]["date"], "2026-12-10");
        assert_eq!(synced["google_task_order_baseline"]["signature"], "order");
        assert_eq!(synced["google_task_parent_baseline"]["parent"], "");
        assert_eq!(
            synced["planka_label_baseline"]["remote"][0]["local_id"],
            "local"
        );
        assert_eq!(
            synced["jira_label_baseline"]["option_ids"]["fix_versions"],
            json!(["2"])
        );
        assert_eq!(synced["ms_todo_label_baseline"]["importance"], "high");
        let source = &synced["sync_last_source"];
        assert_eq!(source["jira_status"], "Review");
        assert_eq!(source["jira_resolution"], Value::Null);
        assert_eq!(source["progress"], 0);
        assert_eq!(source["past_sprints"], json!(["old"]));
        assert_eq!(source["open_project_custom_fields"][0]["field_id"], "cf");
    }
    let task = run(app, server, &item_get).await.unwrap();
    assert_eq!(task["planner_sync_source_key"], key);
    assert_eq!(
        task["planner_sync_baseline"],
        json!({"title":"Check draft","sort":0,"is_finished":true})
    );
    for args in [
        &["card", "get", notion_id][..],
        &["card", "get", notion_id, "--board", board, "--list", list],
    ] {
        let record = run(app, server, args).await.unwrap();
        assert_eq!(record["sync_last_source"]["description_hash"], digest);
        assert!(record["sync_last_source"]["description"].is_null());
    }
    let directory = TestDirectory::new("sync-board-export");
    let path = directory.path().join("sync.json");
    run(
        app,
        server,
        &[
            "board",
            "export",
            board,
            "--format",
            "json",
            "--destination",
            path.to_str().unwrap(),
        ],
    )
    .await
    .unwrap();
    let exported: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let stored = exported["checklistItems"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["_id"] == item)
        .unwrap();
    assert_eq!(stored["plannerSyncBaseline"], baseline);
    assert_eq!(stored["plannerSyncSourceKey"], key);
    let notion = exported["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["_id"] == notion_id)
        .unwrap();
    assert_eq!(notion["syncLastSource"]["descriptionHash"], digest);
    let synced = exported["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["_id"] == card)
        .unwrap();
    for (name, value) in synced_card_fields().as_object().unwrap() {
        assert_eq!(&synced[name], value, "{name}");
    }
}

// Snapshot of the v13.65 list sync fields, without external provider credentials.
fn synced_card_fields() -> Value {
    let since = "2026-12-10T00:00:00.000Z";
    json!({
        "syncChecklistSourceKey":"original", "syncParentId":"parent",
        "syncArchivedFromSourceAt":since, "syncMsTodoPreviousStatus":"waitingOnOthers",
        "syncTodoistOccurrence":{"since":since,"date":"2026-12-10"},
        "googleTaskOrderBaseline":{"since":since,"signature":"order"},
        "googleTaskParentBaseline":{"since":since,"parent":""},
        "plankaLabelBaseline":{"since":since,"localIds":["local"],
            "remote":[{"id":"remote","localId":"local","name":"Label"}]},
        "jiraLabelBaseline":{"since":since,"priorityId":"1","localIds":["local"],
            "remote":[{"id":"local","name":"Label"}],
            "optionIds":{"components":["1"],"fixVersions":["2"],"versions":["3"]}},
        "msTodoLabelBaseline":{"since":since,"localNames":["Sample"],
            "categories":["Sample"],"importance":"high"},
        "syncDependencyKeys":["issue"], "jiraSyncedMemberIds":["member"],
        "openProjectSyncedWatcherIds":["watcher"], "jiraSyncedVoterIds":[],
        "openProjectTimeEntries":[{"id":"7","hours":1.5,"date":"2026-12-10","author":"Lee","note":"Review"}],
        "openProjectTimeEntriesOmitted":2,
        "syncLastSource":{
            "jiraStatus":"Review","jiraResolution":null,"jiraStatusCategory":"indeterminate",
            "jiraStatusMapping":"field","jiraVotes":3,"pastSprints":["old"],"progress":0,
            "scheduleManually":false,"type":"Task","self":"/api/v3/work_packages/1",
            "openProjectCustomFields":[{"_id":"cf","value":"Work","mapping":"customField1"}]
        }
    })
}
