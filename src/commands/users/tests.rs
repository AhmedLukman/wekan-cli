use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

#[path = "token/tests.rs"]
mod token_tests;

use clap::Parser;
use secrecy::{ExposeSecret, SecretString};
use serde_json::json;
use time::{Duration, OffsetDateTime};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path},
};

use super::UserCommand;
use crate::{
    cli::Cli,
    client::{ClientError, WekanClientFactory},
    command_result::{CommandSuccess, DestructiveOperation},
    commands::RootCommand,
    credentials::{
        CredentialCreateOutcome, CredentialDeleteOutcome, CredentialError, CredentialMutation,
        CredentialRecord, CredentialStore, CredentialTarget, LoginSecretMode, LoginSecrets,
        SecretInputProvider,
    },
    error::{AppError, ErrorCode},
    exit_code::StableExitCode,
    input::{ConfirmationArgs, ConfirmationProvider, FakeConfirmationProvider},
    redaction::Redactor,
};

struct FakeCredentialStore {
    record: Mutex<Option<CredentialRecord>>,
    replacement_on_lock: Mutex<Option<CredentialRecord>>,
    lock_count: AtomicUsize,
    mutation_active: AtomicBool,
    fail_delete: AtomicBool,
}

impl FakeCredentialStore {
    fn authenticated(server: &MockServer, user_id: &str) -> Self {
        Self {
            record: Mutex::new(Some(CredentialRecord::new(
                format!("{}/", server.uri()),
                user_id.to_owned(),
                SecretString::from("user-token".to_owned()),
                OffsetDateTime::now_utc() + Duration::hours(1),
            ))),
            replacement_on_lock: Mutex::new(None),
            lock_count: AtomicUsize::new(0),
            mutation_active: AtomicBool::new(false),
            fail_delete: AtomicBool::new(false),
        }
    }

    fn replace_on_next_lock(&self, replacement: CredentialRecord) {
        *self.replacement_on_lock.lock().unwrap() = Some(replacement);
    }

    fn fail_next_delete(&self) {
        self.fail_delete.store(true, Ordering::SeqCst);
    }
}

impl CredentialStore for FakeCredentialStore {
    fn check_available(&self, _target: &CredentialTarget) -> Result<(), CredentialError> {
        Ok(())
    }

    fn exists(&self, _target: &CredentialTarget) -> Result<bool, CredentialError> {
        Ok(self.record.lock().unwrap().is_some())
    }

    fn load(
        &self,
        _target: &CredentialTarget,
    ) -> Result<Option<CredentialRecord>, CredentialError> {
        Ok(self.record.lock().unwrap().clone())
    }

    fn create(
        &self,
        _target: &CredentialTarget,
        _record: &CredentialRecord,
    ) -> Result<CredentialCreateOutcome, CredentialError> {
        panic!("user commands must not store a credential")
    }

    fn delete(&self, _target: &CredentialTarget) -> Result<bool, CredentialError> {
        panic!("user commands use conditional credential deletion")
    }

    fn delete_if_matches(
        &self,
        _target: &CredentialTarget,
        expected: &CredentialRecord,
    ) -> Result<CredentialDeleteOutcome, CredentialError> {
        if self.fail_delete.swap(false, Ordering::SeqCst) {
            return Err(CredentialError::Delete("injected failure".to_owned()));
        }
        let mut record = self.record.lock().unwrap();
        match record.as_ref() {
            None => Ok(CredentialDeleteOutcome::Absent),
            Some(stored) if !stored.matches(expected) => Ok(CredentialDeleteOutcome::Mismatch),
            Some(_) => {
                *record = None;
                Ok(CredentialDeleteOutcome::Removed)
            }
        }
    }

    fn lock_mutation(
        &self,
        _target: &CredentialTarget,
    ) -> Result<Box<dyn CredentialMutation + Send + '_>, CredentialError> {
        self.lock_count.fetch_add(1, Ordering::SeqCst);
        assert!(!self.mutation_active.swap(true, Ordering::AcqRel));
        if let Some(replacement) = self.replacement_on_lock.lock().unwrap().take() {
            *self.record.lock().unwrap() = Some(replacement);
        }
        Ok(Box::new(FakeCredentialMutation { store: self }))
    }
}

struct FakeCredentialMutation<'a> {
    store: &'a FakeCredentialStore,
}

impl Drop for FakeCredentialMutation<'_> {
    fn drop(&mut self) {
        self.store.mutation_active.store(false, Ordering::Release);
    }
}

impl CredentialMutation for FakeCredentialMutation<'_> {
    fn exists(&self) -> Result<bool, CredentialError> {
        Ok(self.store.record.lock().unwrap().is_some())
    }

    fn load(&self) -> Result<Option<CredentialRecord>, CredentialError> {
        Ok(self.store.record.lock().unwrap().clone())
    }

    fn create(
        &self,
        _record: &CredentialRecord,
    ) -> Result<CredentialCreateOutcome, CredentialError> {
        panic!("user commands must not create credentials through a mutation guard")
    }

    fn delete(&self) -> Result<bool, CredentialError> {
        panic!("user commands must conditionally delete credentials")
    }

    fn delete_if_matches(
        &self,
        expected: &CredentialRecord,
    ) -> Result<CredentialDeleteOutcome, CredentialError> {
        self.store.delete_if_matches(
            &CredentialTarget::profile_in_store("unused", "unused", "https://unused/".to_owned()),
            expected,
        )
    }
}

struct FakeSecrets {
    password: SecretString,
    modes: Mutex<Vec<bool>>,
}

impl FakeSecrets {
    fn new(password: &str) -> Self {
        Self {
            password: SecretString::from(password.to_owned()),
            modes: Mutex::default(),
        }
    }
}

impl SecretInputProvider for FakeSecrets {
    fn read_raw_secret(&self) -> Result<SecretString, AppError> {
        Ok(self.password.clone())
    }
    fn read_new_account_password(&self, from_stdin: bool) -> Result<SecretString, AppError> {
        self.modes.lock().unwrap().push(from_stdin);
        Ok(self.password.clone())
    }

    fn read_login_secrets(&self, _mode: LoginSecretMode) -> Result<LoginSecrets, AppError> {
        panic!("user commands must not request login secrets")
    }
}

fn factory(server: &MockServer) -> WekanClientFactory {
    WekanClientFactory::for_profile(format!("{}/", server.uri()), "default".to_owned(), false)
}

fn user_command(arguments: &[&str]) -> UserCommand {
    let mut all = vec!["wekan", "--server", "https://wekan.example", "user"];
    all.extend_from_slice(arguments);
    let cli = Cli::try_parse_from(all).unwrap();
    let RootCommand::User(args) = cli.command else {
        panic!("expected user command")
    };
    args.command
}

async fn dispatch(
    command: UserCommand,
    client_factory: &WekanClientFactory,
    credential_store: &dyn CredentialStore,
    secret_input: &dyn SecretInputProvider,
    confirmation: &dyn ConfirmationProvider,
) -> Result<CommandSuccess, AppError> {
    super::dispatch(
        command,
        client_factory,
        credential_store,
        secret_input,
        confirmation,
    )
    .await
}

#[test]
fn parser_exposes_every_user_operation_and_validates_inputs() {
    for arguments in [
        vec!["current"],
        vec!["cards", "--due"],
        vec!["list"],
        vec!["get", "alice"],
        vec!["create", "--username", "alice", "--email", "a@example.com"],
        vec!["boards", "user-1"],
        vec!["take-ownership", "user-1", "--yes"],
        vec!["disable-login", "user-1", "--yes"],
        vec!["enable-login", "user-1"],
        vec!["delete", "user-1", "--yes"],
    ] {
        user_command(&arguments);
    }

    assert!(Cli::try_parse_from(["wekan", "user", "get", ""]).is_err());
    assert!(Cli::try_parse_from(["wekan", "user", "cards", "--from", "2026-08-28"]).is_ok());
    assert!(Cli::try_parse_from(["wekan", "user", "create", "--username", "alice",]).is_ok());
    assert!(Cli::try_parse_from(["wekan", "user", "enable-login", "user-1", "--yes"]).is_err());
}

#[test]
fn card_query_accepts_textual_dates_and_reversed_ranges() {
    user_command(&["cards", "--from", "August 28, 2026", "--to", "2026-08-27"]);
}

#[tokio::test]
async fn current_projects_the_shared_typed_user_record() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user"))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "_id": "user-1",
            "username": "alice",
            "profile": { "fullname": "Alice", "language": "en" },
            "emails": [{ "address": "alice@example.com", "verified": true }],
            "isAdmin": true
        })))
        .expect(1)
        .mount(&server)
        .await;
    let store = FakeCredentialStore::authenticated(&server, "user-1");

    let success = dispatch(
        user_command(&["current"]),
        &factory(&server),
        &store,
        &FakeSecrets::new("unused"),
        &FakeConfirmationProvider::accepting(),
    )
    .await
    .unwrap();

    let CommandSuccess::UserCurrent(user) = success else {
        panic!("expected current user")
    };
    assert_eq!(user.user_id, "user-1");
    assert_eq!(user.full_name.as_deref(), Some("Alice"));
    assert_eq!(user.emails.len(), 1);
    assert_eq!(user.login_disabled, None);
}

#[tokio::test]
async fn current_maps_a_remote_user_id_mismatch_to_a_credential_failure() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user"))
        .and(header("authorization", "Bearer user-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "_id": "other-user" })))
        .expect(1)
        .mount(&server)
        .await;
    let store = FakeCredentialStore::authenticated(&server, "user-1");

    let error = dispatch(
        user_command(&["current"]),
        &factory(&server),
        &store,
        &FakeSecrets::new("unused"),
        &FakeConfirmationProvider::accepting(),
    )
    .await
    .unwrap_err();

    assert_eq!(error.code(), ErrorCode::CredentialStoreFailed);
    assert_eq!(error.exit_code(), StableExitCode::Credential);
}

#[tokio::test]
async fn create_reads_the_shared_account_password_and_returns_the_created_id() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/users"))
        .and(header("authorization", "Bearer user-token"))
        .and(body_json(json!({
            "username": "bob",
            "email": "bob@example.com",
            "password": "new-user-password"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "_id": "created-user" })))
        .expect(1)
        .mount(&server)
        .await;
    let store = FakeCredentialStore::authenticated(&server, "admin-1");
    let secrets = FakeSecrets::new("new-user-password");

    let success = dispatch(
        user_command(&[
            "create",
            "--username",
            "bob",
            "--email",
            "bob@example.com",
            "--password-stdin",
        ]),
        &factory(&server),
        &store,
        &secrets,
        &FakeConfirmationProvider::accepting(),
    )
    .await
    .unwrap();

    let CommandSuccess::UserCreated(created) = success else {
        panic!("expected user creation")
    };

    assert_eq!(created.user_id, "created-user");
    assert_eq!(*secrets.modes.lock().unwrap(), [true]);
}

#[tokio::test]
async fn destructive_decline_sends_no_http_request() {
    let server = MockServer::start().await;
    let store = FakeCredentialStore::authenticated(&server, "admin-1");
    let confirmation = FakeConfirmationProvider::declining();

    let success = dispatch(
        user_command(&["delete", "user-2"]),
        &factory(&server),
        &store,
        &FakeSecrets::new("unused"),
        &confirmation,
    )
    .await
    .unwrap();

    assert_eq!(
        success,
        CommandSuccess::Cancelled(crate::command_result::CancellationSuccess::new(
            DestructiveOperation::UserDelete
        ))
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn ownership_and_self_disable_describe_their_effects_before_confirmation() {
    let server = MockServer::start().await;
    let store = FakeCredentialStore::authenticated(&server, "admin-1");
    let confirmation = FakeConfirmationProvider::declining();
    for (action, user) in [
        ("take-ownership", "admin-1"),
        ("take-ownership", "owner-1"),
        ("disable-login", "admin-1"),
    ] {
        let result = dispatch(
            user_command(&[action, user]),
            &factory(&server),
            &store,
            &FakeSecrets::new("unused"),
            &confirmation,
        )
        .await
        .unwrap();
        assert!(matches!(result, CommandSuccess::Cancelled(_)));
    }
    let requests = confirmation.requests();
    assert_eq!(requests.len(), 3);
    assert!(
        requests[0]
            .prompt()
            .contains("leave your memberships unchanged")
    );
    assert!(
        requests[1]
            .prompt()
            .contains("an active or inactive administrator membership")
    );
    assert!(
        requests[1]
            .prompt()
            .contains("deactivate your existing membership first")
    );
    assert!(requests[2].prompt().contains("leave your login unchanged"));
    let prompt = requests[1].prompt();
    assert!(prompt.contains("You can lose access if that entry is inactive"));
    assert!(prompt.contains("first membership entry"));
    assert!(prompt.contains("retain administrator access"));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn user_detail_preserves_profile_settings_and_metadata() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/api/user"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "_id":"admin-1", "createdThroughApi":true, "heartbeat":"2030-01-01T00:00:00Z",
            "sessionData":{"totalHits":12}, "importUsernames":["imported"],
            "profile":{"dateFormat":"DD/MM/YYYY", "cardZoom":1.5, "keyboardShortcuts":false,
                "listWidths":{"board-1":{"list-1":320}}, "notifications":[{"activity":"activity-1","read":null,"showAt":1792645200000u64},{"activity":"immediate"}],
                "listConstraints":{"board-1":{"list-1":550.5}},
                "moveAndCopyDialog":{"board-1":{"boardId":"board-2","swimlaneId":"lane","listId":"list","cardId":null}},
                "moveChecklistDialog":{"board-1":{"boardId":"board-2","swimlaneId":"lane","listId":"list","cardId":"card"}},
                "copyChecklistDialog":{"board-2":{"boardId":"board-1","swimlaneId":"lane","listId":"list"}},
                "starredPages":[{"url":"/board-1","title":"Board"}],
                "boardWorkspacesTree":[{"id":"root","name":"Delivery","children":[
                    {"id":"child","name":"Nested","icon":"folder","children":[]}, {}
                ]}]}
        }))).expect(1).mount(&server).await;
    let result = dispatch(
        user_command(&["current"]),
        &factory(&server),
        &FakeCredentialStore::authenticated(&server, "admin-1"),
        &FakeSecrets::new("unused"),
        &FakeConfirmationProvider::accepting(),
    )
    .await
    .unwrap();
    let human = crate::output::render_success(crate::output::OutputFormat::Human, &result);
    assert!(human.contains("show_at: 1792645200000"));
    assert!(human.contains("show_at: null"));
    let CommandSuccess::UserCurrent(user) = result else {
        panic!("user")
    };
    let value = serde_json::to_value(user).unwrap();
    assert_eq!(value["profile"]["date_format"], "DD/MM/YYYY");
    assert_eq!(value["profile"]["card_zoom"], 1.5);
    assert_eq!(value["profile"]["keyboard_shortcuts"], false);
    assert_eq!(value["profile"]["list_widths"]["board-1"]["list-1"], 320);
    assert_eq!(
        value["profile"]["list_constraints"]["board-1"]["list-1"],
        550.5
    );
    for (field, key, board, card) in [
        (
            "move_and_copy_dialog",
            "board-1",
            "board-2",
            serde_json::Value::Null,
        ),
        ("move_checklist_dialog", "board-1", "board-2", json!("card")),
        (
            "copy_checklist_dialog",
            "board-2",
            "board-1",
            serde_json::Value::Null,
        ),
    ] {
        assert_eq!(
            value["profile"][field][key],
            json!({"board_id":board,"swimlane_id":"lane","list_id":"list","card_id":card})
        );
    }
    assert_eq!(
        value["profile"]["notifications"][0]["activity"],
        "activity-1"
    );
    assert_eq!(
        value["profile"]["notifications"][0]["show_at"],
        json!(1792645200000u64)
    );
    assert!(value["profile"]["notifications"][1]["show_at"].is_null());
    assert_eq!(value["profile"]["starred_pages"][0]["title"], "Board");
    let nodes = &value["profile"]["board_workspaces_tree"];
    assert_eq!(nodes[0]["id"], "root");
    assert_eq!(nodes[0]["icon"], serde_json::Value::Null);
    assert_eq!(nodes[0]["children"][0]["name"], "Nested");
    assert_eq!(nodes[0]["children"][0]["icon"], "folder");
    assert_eq!(nodes[0]["children"][0]["children"], json!([]));
    assert_eq!(
        nodes[0]["children"][1],
        json!({"id":null,"name":null,"icon":null,"children":null})
    );
    assert_eq!(value["created_through_api"], true);
    assert_eq!(value["heartbeat"], "2030-01-01T00:00:00Z");
    assert_eq!(value["session_data"]["total_hits"], 12);
    assert_eq!(value["import_usernames"], json!(["imported"]));
}

#[tokio::test]
async fn digest_creation_reads_secret_stdin_and_sends_a_password_object() {
    let server = MockServer::start().await;
    let digest = "a".repeat(64);
    Mock::given(method("POST")).and(path("/api/users"))
        .and(body_json(json!({"username":"bob","email":"bob@example.test","password":{"digest":digest,"algorithm":"sha-256"}})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"_id":"created-user"})))
        .expect(1).mount(&server).await;
    let secrets = FakeSecrets::new(&json!({"digest":digest,"algorithm":"sha-256"}).to_string());
    let result = dispatch(
        user_command(&[
            "create",
            "--username",
            "bob",
            "--email",
            "bob@example.test",
            "--password-digest-stdin",
        ]),
        &factory(&server),
        &FakeCredentialStore::authenticated(&server, "admin-1"),
        &secrets,
        &FakeConfirmationProvider::accepting(),
    )
    .await
    .unwrap();
    assert!(matches!(result, CommandSuccess::UserCreated(_)));
    assert!(secrets.modes.lock().unwrap().is_empty());
}

#[tokio::test]
async fn digest_creation_maps_input_errors_without_http_or_secret_disclosure() {
    let server = MockServer::start().await;
    let store = FakeCredentialStore::authenticated(&server, "admin-1");
    for (input, message) in [
        (
            "sensitive",
            "expected a SHA-256 password digest object on stdin",
        ),
        (
            r#"{"digest":"sensitive","algorithm":"sha-256","extra":true}"#,
            "expected a SHA-256 password digest object on stdin",
        ),
        (
            r#"{"digest":"sensitive","algorithm":"sha-256"}"#,
            "expected a 64-character digest with algorithm sha-256",
        ),
        (
            r#"{"digest":"sensitive","algorithm":"other"}"#,
            "expected a 64-character digest with algorithm sha-256",
        ),
    ] {
        let error = dispatch(
            user_command(&[
                "create",
                "--username",
                "bob",
                "--email",
                "bob@example.test",
                "--password-digest-stdin",
            ]),
            &factory(&server),
            &store,
            &FakeSecrets::new(input),
            &FakeConfirmationProvider::accepting(),
        )
        .await
        .unwrap_err();
        assert_eq!(error.code(), ErrorCode::InvalidInput);
        assert_eq!(error.message(), message);
        assert!(!format!("{error:?}").contains("sensitive"));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn deleting_self_removes_only_the_matching_local_credential() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/users/admin-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "_id": "admin-1" })))
        .expect(1)
        .mount(&server)
        .await;
    let store = FakeCredentialStore::authenticated(&server, "admin-1");

    let success = dispatch(
        user_command(&["delete", "admin-1", "--yes"]),
        &factory(&server),
        &store,
        &FakeSecrets::new("unused"),
        &FakeConfirmationProvider::declining(),
    )
    .await
    .unwrap();

    let CommandSuccess::UserDeleted(deleted) = success else {
        panic!("expected user deletion")
    };
    assert!(deleted.deleted);
    assert!(deleted.deleted_current_user);
    assert!(deleted.local_credential_removed);
    assert!(!deleted.credential_stored);
    assert!(store.record.lock().unwrap().is_none());
    assert_eq!(store.lock_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn self_delete_cleanup_failure_reports_the_completed_remote_deletion() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/users/admin-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "_id": "admin-1" })))
        .expect(1)
        .mount(&server)
        .await;
    let store = FakeCredentialStore::authenticated(&server, "admin-1");
    store.fail_next_delete();

    let error = dispatch(
        user_command(&["delete", "admin-1", "--yes"]),
        &factory(&server),
        &store,
        &FakeSecrets::new("unused"),
        &FakeConfirmationProvider::declining(),
    )
    .await
    .unwrap_err();

    assert_eq!(error.code(), ErrorCode::CredentialStoreFailed);
    assert_eq!(error.details().user_deleted, Some(true));
    assert_eq!(error.details().credential_stored, Some(true));
    assert!(store.record.lock().unwrap().is_some());
}

#[tokio::test]
async fn self_delete_aborts_before_confirmation_and_http_if_the_credential_was_replaced() {
    let server = MockServer::start().await;
    let store = FakeCredentialStore::authenticated(&server, "admin-1");
    store.replace_on_next_lock(CredentialRecord::new(
        format!("{}/", server.uri()),
        "admin-1".to_owned(),
        SecretString::from("replacement-token".to_owned()),
        OffsetDateTime::now_utc() + Duration::hours(1),
    ));
    let confirmation = FakeConfirmationProvider::accepting();

    let error = dispatch(
        user_command(&["delete", "admin-1", "--yes"]),
        &factory(&server),
        &store,
        &FakeSecrets::new("unused"),
        &confirmation,
    )
    .await
    .unwrap_err();

    assert_eq!(error.code(), ErrorCode::CredentialStoreFailed);
    assert_eq!(store.lock_count.load(Ordering::SeqCst), 1);
    assert!(confirmation.requests().is_empty());
    assert!(server.received_requests().await.unwrap().is_empty());
    assert_eq!(
        store
            .record
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .token()
            .expose_secret(),
        "replacement-token"
    );
}

#[tokio::test]
async fn user_lookup_maps_permission_and_not_found() {
    for (status, expected) in [
        (403, ErrorCode::PermissionDenied),
        (404, ErrorCode::NotFound),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/users/missing"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "statusCode": status,
                "error": "test",
                "reason": "test"
            })))
            .expect(1)
            .mount(&server)
            .await;
        let store = FakeCredentialStore::authenticated(&server, "admin-1");
        let error = dispatch(
            user_command(&["get", "missing"]),
            &factory(&server),
            &store,
            &FakeSecrets::new("unused"),
            &FakeConfirmationProvider::accepting(),
        )
        .await
        .unwrap_err();
        assert_eq!(error.code(), expected);
        assert_eq!(error.details().http_status, Some(200));
        assert_eq!(error.details().wekan_status_code, Some(status));
    }
}

#[tokio::test]
async fn embedded_error_without_status_code_is_a_metadata_preserving_protocol_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/users/missing"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "isClientSafe": true,
            "error": "user-not-found",
            "reason": "No such user",
            "message": "No such user [user-not-found]",
            "errorType": "Meteor.Error"
        })))
        .expect(1)
        .mount(&server)
        .await;
    let store = FakeCredentialStore::authenticated(&server, "admin-1");

    let error = dispatch(
        user_command(&["get", "missing"]),
        &factory(&server),
        &store,
        &FakeSecrets::new("unused"),
        &FakeConfirmationProvider::accepting(),
    )
    .await
    .unwrap_err();

    assert_eq!(error.code(), ErrorCode::ProtocolError);
    assert_eq!(error.details().http_status, Some(200));
    assert_eq!(
        error.details().server_error.as_deref(),
        Some("user-not-found")
    );
    assert_eq!(
        error.details().server_reason.as_deref(),
        Some("No such user")
    );
    assert_eq!(
        error.details().server_message.as_deref(),
        Some("No such user [user-not-found]")
    );
    assert_eq!(
        error.details().server_error_type.as_deref(),
        Some("Meteor.Error")
    );
    assert_eq!(error.details().server_is_client_safe, Some(true));
}

#[tokio::test]
async fn rejected_session_recovery_targets_the_explicit_profile() {
    use crate::{
        app::App,
        config::{
            ServerSelection,
            profiles::{FileProfileStore, Profile, ProfileDocument, ProfileStore},
        },
    };
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let profiles = FileProfileStore::at(dir.path().to_owned());
    let mut document = ProfileDocument::default();
    document.insert(
        "personal".into(),
        Profile::new("https://personal.example/".into()),
    );
    document.insert("work".into(), Profile::new(format!("{}/", server.uri())));
    document.set_active_profile(Some("personal".into()));
    profiles.lock_mutation().unwrap().save(document).unwrap();
    let app = App::with_profile_store(
        ServerSelection::new(Some(server.uri()), Some("work".into()), false),
        FakeCredentialStore::authenticated(&server, "user-1"),
        FakeSecrets::new("unused"),
        profiles,
    );
    for (resource, action) in [("user", "current"), ("auth", "status")] {
        let command = Cli::try_parse_from(["wekan", resource, action])
            .unwrap()
            .command;
        let error = app.execute(command).await.unwrap_err();
        assert_eq!(error.code(), ErrorCode::AuthenticationRejected);
        assert_eq!(error.details().profile.as_deref(), Some("work"));
        assert!(
            error
                .message()
                .contains("wekan --profile work auth logout --local-only")
        );
        assert!(error.message().contains("wekan --profile work auth login"));
        assert!(error.message().contains("--yes"));
        assert!(!error.message().contains("wekan auth logout"));
    }
}

#[test]
fn response_failures_use_http_status_and_transport_exit_codes() {
    let token = SecretString::from("user-token".to_owned());
    let redactor = Redactor::with_secret(&token);

    let rejected = super::map_client_error(
        ClientError::Server {
            status: reqwest::StatusCode::UNAUTHORIZED,
            server_error: None,
            server_reason: None,
            retry_after_seconds: None,
        },
        &redactor,
        "user lookup",
    );
    assert_eq!(rejected.code(), ErrorCode::AuthenticationRejected);
    assert!(rejected.message().contains("authentication"));

    let forbidden = super::map_client_error(
        ClientError::ResponseTooLarge {
            limit_bytes: 1024,
            status: reqwest::StatusCode::FORBIDDEN,
            retry_after_seconds: None,
        },
        &redactor,
        "user lookup",
    );
    assert_eq!(forbidden.code(), ErrorCode::PermissionDenied);
    assert_eq!(forbidden.exit_code(), StableExitCode::Server);

    let success_body = super::map_client_error(
        ClientError::ResponseTooLarge {
            limit_bytes: 1024,
            status: reqwest::StatusCode::OK,
            retry_after_seconds: None,
        },
        &redactor,
        "user lookup",
    );
    assert_eq!(success_body.code(), ErrorCode::ProtocolError);
    assert_eq!(success_body.exit_code(), StableExitCode::Transport);

    let redirect = super::map_client_error(
        ClientError::UnexpectedRedirect {
            status: reqwest::StatusCode::FOUND,
        },
        &redactor,
        "user lookup",
    );
    assert_eq!(redirect.exit_code(), StableExitCode::Transport);

    let protocol = super::map_client_error(
        ClientError::Protocol {
            diagnostic: None,
            message: "invalid JSON".to_owned(),
            success_status_received: true,
        },
        &redactor,
        "user lookup",
    );
    assert_eq!(protocol.exit_code(), StableExitCode::Transport);
}

#[test]
fn mutation_argument_types_keep_explicit_action_names() {
    assert!(matches!(
        user_command(&["take-ownership", "user-1", "--yes"]),
        UserCommand::TakeOwnership(args)
            if args.user_id == "user-1" && args.confirmation.yes()
    ));
    assert!(matches!(
        user_command(&["disable-login", "user-1", "--yes"]),
        UserCommand::DisableLogin(args)
            if args.user_id == "user-1" && args.confirmation.yes()
    ));
    assert!(matches!(
        user_command(&["delete", "user-1", "--yes"]),
        UserCommand::Delete(args)
            if args.user_id == "user-1" && args.confirmation.yes()
    ));
    let _ = ConfirmationArgs::default();
}
