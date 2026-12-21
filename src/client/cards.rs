use crate::client::metadata::*;
use reqwest::{StatusCode, header::ACCEPT};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Number;

use super::{
    ClientError, WekanClient,
    decoding::decode_value,
    transport::{decode_collection, decode_success},
};

mod archival;
pub mod bot_runs;
pub mod bulk;
mod copy;
mod custom_fields;
mod effort;
mod export;
pub mod import;
mod inputs;
pub mod membership;
mod reads;
pub(crate) mod sync;

pub use archival::{ArchiveCardResult, RestoreCardResult};
pub use copy::{CardCopyPosition, CopyCardRequest};
pub(crate) use custom_fields::validate_custom_field_query_value;
pub use custom_fields::{SetCardCustomFieldRequest, SetCardCustomFieldResponse};
pub use effort::{
    AssigneeEffort, EffortReceipt, EffortTotals, EffortUpdate, IndividualEffort,
    StoredAssigneeEffort,
};
pub use inputs::{
    CardCustomFieldInput, CardLocationInput, CardPokerInput, CardStickerInput, CardVoteInput,
    UpdateCardRequest,
};
pub use reads::{BoardCardChanges, BoardCardSummary, HistoryEntry, SwimlaneCardSummary};

const MAX_CARD_COLLECTION_RESPONSE_BYTES: usize = 64 * 1024 * 1024;

pub const CARD_COLORS: &[&str] = &[
    "white",
    "green",
    "yellow",
    "orange",
    "red",
    "purple",
    "blue",
    "sky",
    "lime",
    "pink",
    "black",
    "silver",
    "peachpuff",
    "crimson",
    "plum",
    "darkgreen",
    "slateblue",
    "magenta",
    "gold",
    "navy",
    "gray",
    "saddlebrown",
    "paleturquoise",
    "mistyrose",
    "indigo",
];

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CardDateInput {
    Text(String),
    EpochMilliseconds(Number),
}

impl From<String> for CardDateInput {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct CardSummary {
    pub assignee_effort: Option<crate::client::cards::AssigneeEffort>,
    pub comments_count: u64,
    #[serde(deserialize_with = "crate::client::metadata::required_nullable")]
    pub last_comment_at: Option<String>,
    pub checklist_items_total: u64,
    pub checklist_items_finished: u64,
    pub attachments_count: u64,
    pub board_id: Option<String>,
    pub modified_at: Option<String>,
    pub date_last_activity: Option<String>,
    pub label_ids: Option<Vec<Option<String>>>,
    pub members: Option<Vec<String>>,
    pub custom_fields: Option<Vec<crate::client::cards::CardListCustomField>>,
    #[serde(rename(deserialize = "_id", serialize = "card_id"))]
    pub card_id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub swimlane_id: Option<String>,
    pub received_at: Option<String>,
    pub start_at: Option<String>,
    pub due_at: Option<String>,
    pub end_at: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub assignees: Vec<String>,
    pub sort: Option<Number>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CardListCustomField {
    #[serde(rename(deserialize = "_id", serialize = "custom_field_id"))]
    pub custom_field_id: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub value: Option<CardCustomFieldValue>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CardCustomFieldValue {
    String(String),
    Number(Number),
    Boolean(bool),
    Strings(Vec<Option<String>>),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct CardCustomField {
    #[serde(rename(deserialize = "_id", serialize = "custom_field_id"))]
    pub custom_field_id: Option<String>,
    pub value: Option<CardCustomFieldValue>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CardStickerHighlight {
    Underline,
    Round,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub struct CardSticker {
    pub icon: Option<String>,
    pub name: Option<String>,
    pub highlight: Option<CardStickerHighlight>,
    pub position: Option<Number>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct CardLocation {
    #[serde(rename(deserialize = "_id", serialize = "location_id"))]
    pub location_id: String,
    pub name: Option<String>,
    pub address: Option<String>,
    pub latitude: Option<Number>,
    pub longitude: Option<Number>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct CardDependency {
    pub card_id: String,
    #[serde(rename(deserialize = "type", serialize = "dependency_type"))]
    pub dependency_type: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct CardVote {
    pub question: String,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub positive: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub negative: Vec<String>,
    pub end: Option<String>,
    pub public: bool,
    pub allow_non_board_members: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct CardPoker {
    pub question: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub one: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub two: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub three: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub five: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub eight: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub thirteen: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub twenty: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub forty: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub one_hundred: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub unsure: Vec<String>,
    pub end: Option<String>,
    pub allow_non_board_members: Option<bool>,
    pub estimation: Option<Number>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct CardDocument<E = AssigneeEffort> {
    pub assignee_effort: Option<E>,
    pub reminder_at: Option<String>,
    pub revision: Option<crate::client::Revision>,
    pub flow: Option<Box<CardFlow>>,
    pub estimated_hours: Option<Number>,
    pub billable: Option<bool>,
    pub shown_fields: Option<Vec<String>>,
    pub hidden_fields: Option<Vec<String>>,
    pub scrum: Option<Box<ScrumCard>>,
    pub drawings: Option<Vec<CardDrawing>>,
    pub custom_field_links: Option<Vec<CardCustomFieldLink>>,
    #[serde(default, deserialize_with = "super::decoding::present_object")]
    pub sync_last_source: Option<Box<CardSyncLastSource>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub sync_checklist_source_key: Option<String>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub sync_parent_id: Option<String>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub sync_dependency_keys: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub notion_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub teamwork_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub asana_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub clickup_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub linear_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub planka_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub wrike_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub monday_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub repository_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub taiga_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub kanboard_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub fizzy_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub planner_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub businessmap_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub meistertask_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub redmine_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub basecamp_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub plane_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub deck_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub todoist_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub kanbanflow_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub trello_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub jira_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub open_project_synced_member_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub open_project_synced_watcher_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub jira_synced_voter_ids: Option<Vec<String>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub open_project_time_entries_omitted: Option<u64>,
    #[serde(default, deserialize_with = "super::decoding::present_objects")]
    pub open_project_time_entries: Option<Vec<StoredTimeEntry>>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub sync_archived_from_source_at: Option<String>,
    #[serde(default, deserialize_with = "super::decoding::optional_enum")]
    pub sync_ms_todo_previous_status: Option<MsTodoPreviousStatus>,
    #[serde(default, deserialize_with = "super::decoding::present_object")]
    pub sync_todoist_occurrence: Option<SyncTodoistOccurrence>,
    #[serde(default, deserialize_with = "super::decoding::present_object")]
    pub google_task_order_baseline: Option<GoogleTaskOrderBaseline>,
    #[serde(default, deserialize_with = "super::decoding::present_object")]
    pub google_task_parent_baseline: Option<GoogleTaskParentBaseline>,
    #[serde(default, deserialize_with = "super::decoding::present_object")]
    pub planka_label_baseline: Option<PlankaLabelBaseline>,
    #[serde(default, deserialize_with = "super::decoding::present_object")]
    pub jira_label_baseline: Option<JiraLabelBaseline>,
    #[serde(default, deserialize_with = "super::decoding::present_object")]
    pub ms_todo_label_baseline: Option<MsTodoLabelBaseline>,
    #[serde(default, deserialize_with = "super::decoding::present_objects")]
    pub jira_issue_history: Option<Vec<JiraIssueHistoryEntry>>,
    #[serde(default, deserialize_with = "super::decoding::present_objects")]
    pub jira_remote_links: Option<Vec<JiraRemoteLink>>,
    pub email: Option<Box<CardEmail>>,

    pub scrum_revision: Option<serde_json::Number>,
    pub parent_ids: Option<Vec<String>>,
    pub map_x: Option<serde_json::Number>,
    pub map_y: Option<serde_json::Number>,
    pub column_set_values: Option<std::collections::BTreeMap<String, String>>,
    pub card_kind: Option<String>,
    pub last_recurrence_at: Option<String>,
    pub sync_source_key: Option<String>,
    pub sync_label_ids: Option<Vec<String>>,
    pub sync_issue_state: Option<String>,
    pub sync_closed_by_we_kan: Option<bool>,
    pub sync_external_id: Option<String>,
    pub sync_source_type: Option<String>,
    pub attached_card_ids: Option<Vec<String>>,
    pub flow_start_at: Option<String>,
    pub flow_user_id: Option<String>,
    pub pomodoro_start_at: Option<String>,
    pub pomodoro_phase: Option<String>,
    pub pomodoro_user_id: Option<String>,
    pub show_list_on_card: Option<bool>,
    pub checklists: Option<Vec<crate::client::checklists::ChecklistDocument>>,
    pub list_entered_at: Option<String>,
    pub recurrence_interval: Option<String>,
    pub last_move_reason: Option<String>,
    pub flow_interruptions: Option<Number>,
    pub pomodoro_count: Option<Number>,
    pub pomodoro_work_minutes: Option<Number>,
    #[serde(rename(deserialize = "_id", serialize = "card_id"))]
    pub card_id: String,
    pub title: Option<String>,
    #[serde(default, deserialize_with = "deserialize_watchers")]
    pub watchers: Option<Vec<String>>,
    pub archived: bool,
    pub archived_at: Option<String>,
    pub deleted_at: Option<String>,
    pub deleted_by: Option<String>,
    pub delete_batch_id: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_non_empty_string")]
    pub parent_id: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_non_empty_string")]
    pub list_id: Option<String>,
    pub swimlane_id: String,
    #[serde(default, deserialize_with = "deserialize_optional_non_empty_string")]
    pub board_id: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_non_empty_string")]
    pub cover_id: Option<String>,
    pub color: Option<String>,
    pub created_at: String,
    pub modified_at: String,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub custom_fields: Vec<CardCustomField>,
    pub date_last_activity: String,
    pub description: Option<String>,
    pub requested_by: Option<String>,
    pub assigned_by: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub label_ids: Vec<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub members: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub assignees: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub requesters: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub assigners: Vec<String>,
    pub received_at: Option<String>,
    pub start_at: Option<String>,
    pub due_at: Option<String>,
    pub end_at: Option<String>,
    pub due_complete: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub stickers: Vec<CardSticker>,
    pub location_name: Option<String>,
    pub location_address: Option<String>,
    pub location_latitude: Option<Number>,
    pub location_longitude: Option<Number>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub locations: Vec<CardLocation>,
    pub spent_time: Option<Number>,
    pub is_overtime: Option<bool>,
    pub user_id: String,
    pub sort: Option<Number>,
    pub subtask_sort: Option<Number>,
    #[serde(rename(deserialize = "type", serialize = "card_type"))]
    pub card_type: String,
    #[serde(default, deserialize_with = "deserialize_optional_non_empty_string")]
    pub linked_id: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub card_dependencies: Vec<CardDependency>,
    pub vote: Option<CardVote>,
    pub poker: Option<CardPoker>,
    #[serde(
        rename(deserialize = "targetId_gantt", serialize = "target_id_gantt"),
        default,
        deserialize_with = "deserialize_nullable_vec"
    )]
    pub target_id_gantt: Vec<String>,
    #[serde(
        rename(deserialize = "linkType_gantt", serialize = "link_type_gantt"),
        default,
        deserialize_with = "deserialize_nullable_vec"
    )]
    pub link_type_gantt: Vec<Number>,
    #[serde(
        rename(deserialize = "linkId_gantt", serialize = "link_id_gantt"),
        default,
        deserialize_with = "deserialize_nullable_vec"
    )]
    pub link_id_gantt: Vec<String>,
    pub card_number: Option<Number>,
    pub show_activities: bool,
    pub show_list_on_minicard: Option<bool>,
    pub show_checklist_at_minicard: Option<bool>,
    pub hide_finished_checklist_if_items_are_hidden: Option<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCardRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_id: Option<String>,
    pub swimlane_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignees: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_at: Option<CardDateInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_at: Option<CardDateInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_at: Option<CardDateInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_at: Option<CardDateInput>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateCardResult {
    pub card_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateCardResult {
    pub card_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeleteCardResult {
    pub card_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IdResponse {
    #[serde(rename = "_id")]
    id: String,
}

impl WekanClient {
    pub async fn board_list_cards(
        &self,
        board_id: &str,
        list_id: &str,
        token: &SecretString,
    ) -> Result<Vec<CardSummary>, ClientError> {
        let body = self
            .execute_success_request_with_limit(
                self.http
                    .get(self.card_endpoint(board_id, list_id, None)?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
                MAX_CARD_COLLECTION_RESPONSE_BYTES,
            )
            .await?;
        let cards = decode_collection(&body, "board list card collection")?;
        validate_card_summaries(cards)
    }

    pub async fn card(
        &self,
        board_id: &str,
        list_id: &str,
        card_id: &str,
        token: &SecretString,
    ) -> Result<CardDocument, ClientError> {
        let body = self
            .execute_success_request(
                self.http
                    .get(self.card_endpoint(board_id, list_id, Some(card_id))?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
            )
            .await?;
        let card = decode_success(&body, "card", true)?;
        validate_card_read(card)
    }

    pub async fn create_card(
        &self,
        board_id: &str,
        list_id: &str,
        request: &CreateCardRequest,
        token: &SecretString,
    ) -> Result<CreateCardResult, ClientError> {
        let body = self
            .execute_success_request(
                self.http
                    .post(self.card_endpoint(board_id, list_id, None)?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret())
                    .json(request),
            )
            .await?;
        let response: IdResponse = decode_success(&body, "card creation", true)?;
        require_non_empty(&response.id, "card creation", "card id")?;
        Ok(CreateCardResult {
            card_id: response.id,
        })
    }

    pub async fn update_card(
        &self,
        board_id: &str,
        list_id: &str,
        card_id: &str,
        request: &UpdateCardRequest,
        revision: &crate::client::Revision,
        token: &SecretString,
    ) -> Result<UpdateCardResult, UpdateCardError> {
        let body = self
            .execute_success_request_with_error(
                self.http
                    .put(self.card_endpoint(board_id, list_id, Some(card_id))?)
                    .header(reqwest::header::IF_MATCH, revision.if_match())
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret())
                    .json(request),
                update_card_error,
            )
            .await?;
        let response: IdResponse = decode_success(&body, "card update", true)?;
        require_non_empty(&response.id, "card update", "card id")?;
        Ok(UpdateCardResult {
            card_id: response.id,
        })
    }

    pub async fn delete_card(
        &self,
        board_id: &str,
        list_id: &str,
        card_id: &str,
        token: &SecretString,
    ) -> Result<DeleteCardResult, ClientError> {
        let body = self
            .execute_success_request(
                self.http
                    .delete(self.card_endpoint(board_id, list_id, Some(card_id))?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
            )
            .await?;
        let response: IdResponse = decode_success(&body, "card deletion", true)?;
        require_non_empty(&response.id, "card deletion", "card id")?;
        Ok(DeleteCardResult {
            card_id: response.id,
        })
    }

    fn card_endpoint(
        &self,
        board_id: &str,
        list_id: &str,
        card_id: Option<&str>,
    ) -> Result<reqwest::Url, ClientError> {
        let mut endpoint =
            self.server()
                .join("api/boards")
                .map_err(|error| ClientError::Protocol {
                    diagnostic: None,
                    message: format!("could not build the card endpoint: {error}"),
                    success_status_received: false,
                })?;
        let mut segments = endpoint
            .path_segments_mut()
            .map_err(|()| ClientError::Protocol {
                diagnostic: None,
                message: "could not add identifiers to the card endpoint".to_owned(),
                success_status_received: false,
            })?;
        segments.push(board_id);
        segments.push("lists");
        segments.push(list_id);
        segments.push("cards");
        if let Some(card_id) = card_id {
            segments.push(card_id);
        }
        drop(segments);
        Ok(endpoint)
    }
}

pub fn is_valid_card_color(value: &str) -> bool {
    CARD_COLORS.contains(&value)
        || value.len() == 7
            && value.starts_with('#')
            && value[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn validate_card_summaries(cards: Vec<CardSummary>) -> Result<Vec<CardSummary>, ClientError> {
    for card in &cards {
        require_non_empty(&card.card_id, "board list card collection", "card id")?;
        validate_optional_id(
            card.swimlane_id.as_deref(),
            "board list card collection",
            "swimlane id",
        )?;
        validate_ids(&card.assignees, "board list card collection", "assignee id")?;
        for (field, value) in [
            ("modifiedAt", card.modified_at.as_deref()),
            ("dateLastActivity", card.date_last_activity.as_deref()),
            ("lastCommentAt", card.last_comment_at.as_deref()),
            ("receivedAt", card.received_at.as_deref()),
            ("startAt", card.start_at.as_deref()),
            ("dueAt", card.due_at.as_deref()),
            ("endAt", card.end_at.as_deref()),
        ] {
            validate_optional_date_time(value, field, "board list card collection")?;
        }
    }
    Ok(cards)
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MissingCardField {
    pub id: String,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub label_key: Option<String>,
    #[serde(default, deserialize_with = "super::decoding::optional_non_null")]
    pub name: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum UpdateCardError {
    #[error(transparent)]
    Client(#[from] ClientError),
    #[error("required card fields are missing")]
    EntryRequirements(EntryRequirementsError),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EntryRequirementsError {
    pub error: String,
    pub code: String,
    pub missing_fields: Vec<MissingCardField>,
}

fn update_card_error(
    status: StatusCode,
    body: &[u8],
) -> Result<Option<UpdateCardError>, ClientError> {
    if status != StatusCode::UNPROCESSABLE_ENTITY {
        return Ok(None);
    }
    let Ok(value) = serde_json::from_slice(body) else {
        return Ok(None);
    };
    let error = decode_value(value, "card entry requirements", false)?;
    Ok(Some(UpdateCardError::EntryRequirements(error)))
}

fn validate_card_read(card: CardDocument) -> Result<CardDocument, ClientError> {
    if card.revision.is_none() {
        return Err(protocol_error(
            "the card response lacks a revision".to_string(),
        ));
    }
    validate_card_document(card)
}

fn validate_card_document<E>(card: CardDocument<E>) -> Result<CardDocument<E>, ClientError> {
    require_non_empty(&card.card_id, "card", "card id")?;
    require_non_empty(&card.swimlane_id, "card", "swimlane id")?;
    require_non_empty(&card.user_id, "card", "user id")?;
    if !matches!(
        card.card_type.as_str(),
        "cardType-card" | "cardType-linkedCard" | "cardType-linkedBoard" | "template-card"
    ) {
        return Err(protocol_error(format!(
            "the card response contained an invalid type `{}`",
            card.card_type
        )));
    }
    validate_date_time(&card.created_at, "createdAt", "card")?;
    validate_date_time(&card.modified_at, "modifiedAt", "card")?;
    validate_date_time(&card.date_last_activity, "dateLastActivity", "card")?;
    if let Some(flow) = &card.flow {
        validate_optional_date_time(flow.blocked_at.as_deref(), "flow.blockedAt", "card")?;
    }
    for (field, value) in [
        ("listEnteredAt", card.list_entered_at.as_deref()),
        ("lastRecurrenceAt", card.last_recurrence_at.as_deref()),
        ("flowStartAt", card.flow_start_at.as_deref()),
        ("pomodoroStartAt", card.pomodoro_start_at.as_deref()),
        ("archivedAt", card.archived_at.as_deref()),
        (
            "syncArchivedFromSourceAt",
            card.sync_archived_from_source_at.as_deref(),
        ),
        ("deletedAt", card.deleted_at.as_deref()),
        ("receivedAt", card.received_at.as_deref()),
        ("startAt", card.start_at.as_deref()),
        ("dueAt", card.due_at.as_deref()),
        ("endAt", card.end_at.as_deref()),
        (
            "vote.end",
            card.vote.as_ref().and_then(|vote| vote.end.as_deref()),
        ),
        (
            "poker.end",
            card.poker.as_ref().and_then(|poker| poker.end.as_deref()),
        ),
    ] {
        validate_optional_date_time(value, field, "card")?;
    }
    for (field, value) in [
        ("parent id", card.parent_id.as_deref()),
        ("list id", card.list_id.as_deref()),
        ("board id", card.board_id.as_deref()),
        ("cover id", card.cover_id.as_deref()),
        ("linked id", card.linked_id.as_deref()),
    ] {
        validate_optional_id(value, "card", field)?;
    }
    if let Some(color) = &card.color
        && !color.is_empty()
        && !is_valid_card_color(color)
    {
        return Err(protocol_error(format!(
            "the card response contained an invalid color `{color}`"
        )));
    }
    for location in &card.locations {
        require_non_empty(&location.location_id, "card", "location id")?;
    }
    for dependency in &card.card_dependencies {
        require_non_empty(&dependency.card_id, "card", "dependency card id")?;
    }
    for (values, field) in [
        (&card.members, "member id"),
        (&card.assignees, "assignee id"),
        (&card.requesters, "requester id"),
        (&card.assigners, "assigner id"),
        (&card.target_id_gantt, "Gantt target id"),
        (&card.link_id_gantt, "Gantt link id"),
    ] {
        validate_ids(values, "card", field)?;
    }
    for label_id in card.label_ids.iter().flatten() {
        require_non_empty(label_id, "card", "label id")?;
    }
    if let Some(vote) = &card.vote {
        validate_ids(&vote.positive, "card", "positive voter id")?;
        validate_ids(&vote.negative, "card", "negative voter id")?;
    }
    if let Some(poker) = &card.poker {
        for (values, field) in [
            (&poker.one, "poker voter id"),
            (&poker.two, "poker voter id"),
            (&poker.three, "poker voter id"),
            (&poker.five, "poker voter id"),
            (&poker.eight, "poker voter id"),
            (&poker.thirteen, "poker voter id"),
            (&poker.twenty, "poker voter id"),
            (&poker.forty, "poker voter id"),
            (&poker.one_hundred, "poker voter id"),
            (&poker.unsure, "poker voter id"),
        ] {
            validate_ids(values, "card", field)?;
        }
    }
    Ok(card)
}

fn deserialize_nullable_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<Vec<T>>::deserialize(deserializer).map(Option::unwrap_or_default)
}

fn deserialize_optional_non_empty_string<'de, D>(
    deserializer: D,
) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(|value| value.filter(|value| !value.is_empty()))
}

fn validate_ids(values: &[String], operation: &str, field: &str) -> Result<(), ClientError> {
    for value in values {
        require_non_empty(value, operation, field)?;
    }
    Ok(())
}

fn validate_optional_id(
    value: Option<&str>,
    operation: &str,
    field: &str,
) -> Result<(), ClientError> {
    if let Some(value) = value {
        require_non_empty(value, operation, field)?;
    }
    Ok(())
}

fn require_non_empty(value: &str, operation: &str, field: &str) -> Result<(), ClientError> {
    if value.trim().is_empty() {
        return Err(protocol_error(format!(
            "the {operation} response contained an empty {field}"
        )));
    }
    Ok(())
}

fn validate_optional_date_time(
    value: Option<&str>,
    field: &str,
    operation: &str,
) -> Result<(), ClientError> {
    if let Some(value) = value {
        validate_date_time(value, field, operation)?;
    }
    Ok(())
}

fn validate_date_time(value: &str, field: &str, operation: &str) -> Result<(), ClientError> {
    super::datetime::validate_response_date(value).map_err(|_| {
        protocol_error(format!(
            "the {operation} response contained an invalid {field} date-time"
        ))
    })
}

fn protocol_error(message: String) -> ClientError {
    ClientError::Protocol {
        diagnostic: None,
        message,
        success_status_received: true,
    }
}

fn deserialize_watchers<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<String>>, D::Error> {
    Vec::<String>::deserialize(d).map(Some)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{CardDocument, CardSummary, is_valid_card_color};

    #[test]
    fn color_validation_matches_wekan_v13_65() {
        for value in ["white", "silver", "indigo", "#12aBcF"] {
            assert!(is_valid_card_color(value));
        }
        for value in ["", "belize", "#12345", "#12345g", "123456"] {
            assert!(!is_valid_card_color(value));
        }
    }

    #[test]
    fn response_objects_reject_unmapped_fields() {
        assert!(
            serde_json::from_value::<CardSummary>(json!({
                "_id": "card-1",
                "future": true
            }))
            .is_err()
        );
        assert!(
            serde_json::from_value::<CardDocument>(json!({
                "_id": "card-1",
                "archived": false,
                "swimlaneId": "swimlane-1",
                "createdAt": "2030-01-02T03:04:05Z",
                "modifiedAt": "2030-01-02T03:04:05Z",
                "dateLastActivity": "2030-01-02T03:04:05Z",
                "userId": "user-1",
                "type": "cardType-card",
                "showActivities": false,
                "vote": {"future": true}
            }))
            .is_err()
        );
    }
}
