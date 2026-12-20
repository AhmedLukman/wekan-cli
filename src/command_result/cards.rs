use crate::client::metadata::*;
use serde::Serialize;
use serde_json::Number;

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct BotRunReport {
    pub run_id: String,
    pub status: BotRunStatus,
}

impl From<crate::client::cards::bot_runs::BotRunReport> for BotRunReport {
    fn from(report: crate::client::cards::bot_runs::BotRunReport) -> Self {
        Self {
            run_id: report.run_id,
            status: report.status.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BotRunStatus {
    Queued,
    Running,
    AwaitingInput,
    Review,
    Done,
    Failed,
    Stopped,
}

impl From<crate::client::cards::bot_runs::BotRunStatus> for BotRunStatus {
    fn from(status: crate::client::cards::bot_runs::BotRunStatus) -> Self {
        use crate::client::cards::bot_runs::BotRunStatus as WireStatus;
        match status {
            WireStatus::Queued => Self::Queued,
            WireStatus::Running => Self::Running,
            WireStatus::AwaitingInput => Self::AwaitingInput,
            WireStatus::Review => Self::Review,
            WireStatus::Done => Self::Done,
            WireStatus::Failed => Self::Failed,
            WireStatus::Stopped => Self::Stopped,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CardMembershipKind {
    Member,
    Assignee,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardMemberCollectionSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub members: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardAssigneeCollectionSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub assignees: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardMembershipMutationSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub user_id: String,
    pub kind: CardMembershipKind,
    pub action: super::MembershipAction,
    pub members: Vec<String>,
    pub assignees: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AssigneeEffort {
    pub unit: String,
    pub assignees: Vec<IndividualEffort>,
    pub totals: EffortTotals,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct IndividualEffort {
    pub user_id: String,
    pub estimated: Number,
    pub remaining: Number,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct EffortTotals {
    pub estimated: Number,
    pub remaining: Number,
}

impl From<crate::client::cards::AssigneeEffort> for AssigneeEffort {
    fn from(effort: crate::client::cards::AssigneeEffort) -> Self {
        Self {
            unit: effort.unit,
            assignees: effort
                .assignees
                .into_iter()
                .map(|entry| IndividualEffort {
                    user_id: entry.user_id,
                    estimated: entry.estimated,
                    remaining: entry.remaining,
                })
                .collect(),
            totals: EffortTotals {
                estimated: effort.totals.estimated,
                remaining: effort.totals.remaining,
            },
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardSummary {
    pub assignee_effort: Option<AssigneeEffort>,
    pub comments_count: u64,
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
    pub card_id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub swimlane_id: Option<String>,
    pub received_at: Option<String>,
    pub start_at: Option<String>,
    pub due_at: Option<String>,
    pub end_at: Option<String>,
    pub assignees: Vec<String>,
    pub sort: Option<Number>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardCollectionSuccess {
    pub board_id: String,
    pub list_id: String,
    pub cards: Vec<CardSummary>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CardDetailCustomFieldValue {
    String(String),
    Number(Number),
    Boolean(bool),
    Strings(Vec<Option<String>>),
}

impl From<crate::client::cards::CardCustomFieldValue> for CardDetailCustomFieldValue {
    fn from(value: crate::client::cards::CardCustomFieldValue) -> Self {
        use crate::client::cards::CardCustomFieldValue;
        match value {
            CardCustomFieldValue::String(value) => Self::String(value),
            CardCustomFieldValue::Number(value) => Self::Number(value),
            CardCustomFieldValue::Boolean(value) => Self::Boolean(value),
            CardCustomFieldValue::Strings(value) => Self::Strings(value),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardDetailCustomField {
    pub custom_field_id: Option<String>,
    pub value: Option<CardDetailCustomFieldValue>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CardDetailStickerHighlight {
    Underline,
    Round,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardDetailSticker {
    pub icon: Option<String>,
    pub name: Option<String>,
    pub highlight: Option<CardDetailStickerHighlight>,
    pub position: Option<Number>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardDetailLocation {
    pub location_id: String,
    pub name: Option<String>,
    pub address: Option<String>,
    pub latitude: Option<Number>,
    pub longitude: Option<Number>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardDetailDependency {
    pub card_id: String,
    pub dependency_type: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardDetailVote {
    pub question: String,
    pub positive: Vec<String>,
    pub negative: Vec<String>,
    pub end: Option<String>,
    pub public: bool,
    pub allow_non_board_members: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardDetailPoker {
    pub question: Option<bool>,
    pub one: Vec<String>,
    pub two: Vec<String>,
    pub three: Vec<String>,
    pub five: Vec<String>,
    pub eight: Vec<String>,
    pub thirteen: Vec<String>,
    pub twenty: Vec<String>,
    pub forty: Vec<String>,
    pub one_hundred: Vec<String>,
    pub unsure: Vec<String>,
    pub end: Option<String>,
    pub allow_non_board_members: Option<bool>,
    pub estimation: Option<Number>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardDetail<E = AssigneeEffort> {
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
    pub sync_last_source: Option<Box<CardSyncLastSource>>,
    pub sync_checklist_source_key: Option<String>,
    pub sync_parent_id: Option<String>,
    pub sync_dependency_keys: Option<Vec<String>>,
    pub notion_synced_member_ids: Option<Vec<String>>,
    pub teamwork_synced_member_ids: Option<Vec<String>>,
    pub asana_synced_member_ids: Option<Vec<String>>,
    pub clickup_synced_member_ids: Option<Vec<String>>,
    pub linear_synced_member_ids: Option<Vec<String>>,
    pub planka_synced_member_ids: Option<Vec<String>>,
    pub wrike_synced_member_ids: Option<Vec<String>>,
    pub monday_synced_member_ids: Option<Vec<String>>,
    pub repository_synced_member_ids: Option<Vec<String>>,
    pub taiga_synced_member_ids: Option<Vec<String>>,
    pub kanboard_synced_member_ids: Option<Vec<String>>,
    pub fizzy_synced_member_ids: Option<Vec<String>>,
    pub planner_synced_member_ids: Option<Vec<String>>,
    pub businessmap_synced_member_ids: Option<Vec<String>>,
    pub meistertask_synced_member_ids: Option<Vec<String>>,
    pub redmine_synced_member_ids: Option<Vec<String>>,
    pub basecamp_synced_member_ids: Option<Vec<String>>,
    pub plane_synced_member_ids: Option<Vec<String>>,
    pub deck_synced_member_ids: Option<Vec<String>>,
    pub todoist_synced_member_ids: Option<Vec<String>>,
    pub kanbanflow_synced_member_ids: Option<Vec<String>>,
    pub trello_synced_member_ids: Option<Vec<String>>,
    pub jira_synced_member_ids: Option<Vec<String>>,
    pub open_project_synced_member_ids: Option<Vec<String>>,
    pub open_project_synced_watcher_ids: Option<Vec<String>>,
    pub jira_synced_voter_ids: Option<Vec<String>>,
    pub open_project_time_entries_omitted: Option<u64>,
    pub open_project_time_entries: Option<Vec<StoredTimeEntry>>,
    pub sync_archived_from_source_at: Option<String>,
    pub sync_ms_todo_previous_status: Option<MsTodoPreviousStatus>,
    pub sync_todoist_occurrence: Option<SyncTodoistOccurrence>,
    pub google_task_order_baseline: Option<GoogleTaskOrderBaseline>,
    pub google_task_parent_baseline: Option<GoogleTaskParentBaseline>,
    pub planka_label_baseline: Option<PlankaLabelBaseline>,
    pub jira_label_baseline: Option<JiraLabelBaseline>,
    pub ms_todo_label_baseline: Option<MsTodoLabelBaseline>,
    pub jira_issue_history: Option<Vec<JiraIssueHistoryEntry>>,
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
    pub card_id: String,
    pub title: Option<String>,
    pub watchers: Option<Vec<String>>,
    pub archived: bool,
    pub archived_at: Option<String>,
    pub deleted_at: Option<String>,
    pub deleted_by: Option<String>,
    pub delete_batch_id: Option<String>,
    pub parent_id: Option<String>,
    pub list_id: Option<String>,
    pub swimlane_id: String,
    pub board_id: Option<String>,
    pub cover_id: Option<String>,
    pub color: Option<String>,
    pub created_at: String,
    pub modified_at: String,
    pub custom_fields: Vec<CardDetailCustomField>,
    pub date_last_activity: String,
    pub description: Option<String>,
    pub requested_by: Option<String>,
    pub assigned_by: Option<String>,
    pub label_ids: Vec<Option<String>>,
    pub members: Vec<String>,
    pub assignees: Vec<String>,
    pub requesters: Vec<String>,
    pub assigners: Vec<String>,
    pub received_at: Option<String>,
    pub start_at: Option<String>,
    pub due_at: Option<String>,
    pub end_at: Option<String>,
    pub due_complete: Option<bool>,
    pub stickers: Vec<CardDetailSticker>,
    pub location_name: Option<String>,
    pub location_address: Option<String>,
    pub location_latitude: Option<Number>,
    pub location_longitude: Option<Number>,
    pub locations: Vec<CardDetailLocation>,
    pub spent_time: Option<Number>,
    pub is_overtime: Option<bool>,
    pub user_id: String,
    pub sort: Option<Number>,
    pub subtask_sort: Option<Number>,
    pub card_type: String,
    pub linked_id: Option<String>,
    pub card_dependencies: Vec<CardDetailDependency>,
    pub vote: Option<CardDetailVote>,
    pub poker: Option<CardDetailPoker>,
    pub target_id_gantt: Vec<String>,
    pub link_type_gantt: Vec<Number>,
    pub link_id_gantt: Vec<String>,
    pub card_number: Option<Number>,
    pub show_activities: bool,
    pub show_list_on_minicard: Option<bool>,
    pub show_checklist_at_minicard: Option<bool>,
    pub hide_finished_checklist_if_items_are_hidden: Option<bool>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardCreateSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CardSubmittedField {
    Title,
    Sort,
    ParentId,
    Description,
    Color,
    LabelIds,
    RequestedBy,
    AssignedBy,
    ReceivedAt,
    StartAt,
    DueAt,
    EndAt,
    SpentTime,
    IsOverTime,
    Members,
    Assignees,
    DueComplete,
    SwimlaneId,
    ListId,
    NewBoardId,
    NewSwimlaneId,
    NewListId,
    MoveReason,
    Archive,
    Vote,
    Poker,
    CustomFields,
    Stickers,
    Locations,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardUpdateSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub submitted_fields: Vec<CardSubmittedField>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MissingCardField {
    pub id: String,
    pub label_key: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardArchiveSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub archived: bool,
    pub archived_at: String,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardRestoreSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub archived: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CardDeleteMode {
    Hard,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardDeleteSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub deletion_requested: bool,
    pub deleted: bool,
    pub delete_mode: CardDeleteMode,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardCustomFieldSetSuccess {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub custom_field_id: String,
    pub custom_fields: Vec<CardDetailCustomField>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardCustomFieldQuerySuccess {
    pub board_id: String,
    pub custom_field_id: String,
    pub value: String,
    pub cards: Vec<CardDetail<crate::client::cards::StoredAssigneeEffort>>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardLabelCollection {
    pub board_id: String,
    pub list_id: String,
    pub card_id: String,
    pub label_ids: Vec<Option<String>>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardCopySuccess {
    pub source_board_id: String,
    pub source_list_id: String,
    pub source_card_id: String,
    pub target_board_id: String,
    pub target_list_id: String,
    pub target_swimlane_id: String,
    pub card_id: String,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardCountSuccess {
    pub board_id: String,
    pub list_id: Option<String>,
    pub count: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CardHistoryEntry {
    pub date: String,
    pub user_id: Option<String>,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

impl From<crate::client::cards::HistoryEntry> for CardHistoryEntry {
    fn from(value: crate::client::cards::HistoryEntry) -> Self {
        Self {
            date: value.date,
            user_id: value.user_id,
            old_value: value.old_value,
            new_value: value.new_value,
        }
    }
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CardHistory {
    pub board_id: String,
    pub card_id: String,
    pub field: String,
    pub changes: Vec<CardHistoryEntry>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct AssigneeEffortSuccess {
    pub card_id: String,
    pub user_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BoardCardCustomField {
    pub custom_field_id: String,
    pub value: Option<CardDetailCustomFieldValue>,
}

impl From<crate::client::cards::CardListCustomField> for BoardCardCustomField {
    fn from(field: crate::client::cards::CardListCustomField) -> Self {
        Self {
            custom_field_id: field.custom_field_id,
            value: field.value.map(Into::into),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BoardCardSummary {
    pub created_at: Option<String>,
    pub user_id: Option<String>,
    pub swimlane_id: Option<String>,
    pub assignee_effort: Option<AssigneeEffort>,
    pub comments_count: u64,
    pub last_comment_at: Option<String>,
    pub checklist_items_total: u64,
    pub checklist_items_finished: u64,
    pub attachments_count: u64,
    pub board_id: Option<String>,
    pub modified_at: Option<String>,
    pub date_last_activity: Option<String>,
    pub label_ids: Option<Vec<Option<String>>>,
    pub members: Option<Vec<String>>,
    pub custom_fields: Option<Vec<BoardCardCustomField>>,
    pub card_id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub list_id: Option<String>,
    pub received_at: Option<String>,
    pub start_at: Option<String>,
    pub due_at: Option<String>,
    pub end_at: Option<String>,
    pub assignees: Option<Vec<Option<String>>>,
    pub sort: Option<Number>,
}

impl From<crate::client::cards::BoardCardSummary> for BoardCardSummary {
    fn from(value: crate::client::cards::BoardCardSummary) -> Self {
        Self {
            created_at: value.created_at,
            user_id: value.user_id,
            swimlane_id: value.swimlane_id,
            assignee_effort: value.assignee_effort.map(Into::into),
            comments_count: value.comments_count,
            last_comment_at: value.last_comment_at,
            checklist_items_total: value.checklist_items_total,
            checklist_items_finished: value.checklist_items_finished,
            attachments_count: value.attachments_count,
            board_id: value.board_id,
            modified_at: value.modified_at,
            date_last_activity: value.date_last_activity,
            label_ids: value.label_ids,
            members: value.members,
            custom_fields: value
                .custom_fields
                .map(|fields| fields.into_iter().map(Into::into).collect()),
            card_id: value.card_id,
            title: value.title,
            description: value.description,
            list_id: value.list_id,
            received_at: value.received_at,
            start_at: value.start_at,
            due_at: value.due_at,
            end_at: value.end_at,
            assignees: value.assignees,
            sort: value.sort,
        }
    }
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct BoardCardCollectionSuccess {
    pub cards: Vec<BoardCardSummary>,
    pub removed_ids: Vec<String>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct SwimlaneCardCollectionSuccess {
    pub board_id: String,
    pub swimlane_id: String,
    pub cards: Vec<SwimlaneCardSummary>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SwimlaneCardSummary {
    pub assignee_effort: Option<AssigneeEffort>,
    pub comments_count: u64,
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
    pub card_id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub list_id: Option<String>,
    pub received_at: Option<String>,
    pub start_at: Option<String>,
    pub due_at: Option<String>,
    pub end_at: Option<String>,
    pub assignees: Option<Vec<Option<String>>>,
    pub sort: Option<Number>,
}
