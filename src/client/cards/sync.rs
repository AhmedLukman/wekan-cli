//! Stored values and mappings maintained by Wekan v13.65 list sync.
//! See models/cards.js, models/lib/listSyncTimeEstimates.js and server/listSync.js.
use crate::client::decoding::{
    objects, optional_non_null, present_object, present_objects, string_enum,
};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Number;

/// A mapped source value can be explicitly cleared. Its mapping identity remains a string.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct CardSyncLastSource {
    #[serde(default, deserialize_with = "optional_non_null")]
    pub start_date: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub start_date_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub due_complete: Option<bool>,
    pub due_date: Option<String>,
    pub reminder_date: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::client::decoding::optional_sync_hash"
    )]
    pub description_hash: Option<String>,
    pub estimate: Option<Number>,
    pub original_estimate: Option<Number>,
    pub remaining_estimate: Option<Number>,
    pub original_estimate_mapping: Option<String>,
    pub remaining_estimate_mapping: Option<String>,
    pub estimate_mapping: Option<String>,
    pub spent_time: Option<Number>,
    pub sprint: Option<String>,
    pub releases: Option<Vec<String>>,
    pub jira_watch_count: Option<u64>,
    pub jira_votes: Option<u64>,
    pub jira_environment: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_environment_mapping: Option<String>,
    pub jira_creator: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_creator_mapping: Option<String>,
    pub jira_issue_type: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_issue_type_mapping: Option<String>,
    pub jira_status: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_status_mapping: Option<String>,
    #[serde(default, deserialize_with = "nullable_category")]
    pub jira_status_category: Option<SourceStatusCategory>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_status_category_mapping: Option<String>,
    pub jira_resolution: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_resolution_mapping: Option<String>,
    pub jira_created_timestamp: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_created_timestamp_mapping: Option<String>,
    pub jira_updated_timestamp: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_updated_timestamp_mapping: Option<String>,
    pub jira_status_category_changed_timestamp: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_status_category_changed_timestamp_mapping: Option<String>,
    pub jira_resolution_timestamp: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_resolution_timestamp_mapping: Option<String>,
    pub jira_assignee: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_assignee_mapping: Option<String>,
    pub jira_reporter: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_reporter_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_watch_count_mapping: Option<String>,
    pub jira_aggregate_time_spent: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_aggregate_time_spent_mapping: Option<String>,
    pub jira_aggregate_remaining_estimate: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_aggregate_remaining_estimate_mapping: Option<String>,
    pub jira_aggregate_original_estimate: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_aggregate_original_estimate_mapping: Option<String>,
    pub jira_progress_elapsed: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_progress_elapsed_mapping: Option<String>,
    pub jira_progress_total: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_progress_total_mapping: Option<String>,
    pub jira_aggregate_progress_elapsed: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_aggregate_progress_elapsed_mapping: Option<String>,
    pub jira_aggregate_progress_total: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_aggregate_progress_total_mapping: Option<String>,
    pub jira_progress_percent: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_progress_percent_mapping: Option<String>,
    pub jira_aggregate_progress_percent: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_aggregate_progress_percent_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub jira_votes_mapping: Option<String>,
    pub progress: Option<Number>,
    pub derived_start_date: Option<String>,
    pub derived_due_date: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub derived_start_date_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub derived_due_date_mapping: Option<String>,
    pub open_project_milestone: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub open_project_milestone_mapping: Option<String>,
    pub schedule_manually: Option<bool>,
    pub ignore_non_working_days: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub schedule_manually_mapping: Option<String>,
    pub created_at: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub created_at_mapping: Option<String>,
    pub updated_at: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub updated_at_mapping: Option<String>,
    pub budget: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub budget_mapping: Option<String>,
    pub project_phase: Option<String>,
    pub assignee: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub assignee_mapping: Option<String>,
    pub author: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub author_mapping: Option<String>,
    pub reporter: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub reporter_mapping: Option<String>,
    pub author_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub author_reference_mapping: Option<String>,
    pub reporter_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub reporter_reference_mapping: Option<String>,
    pub responsible: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub responsible_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub project_phase_mapping: Option<String>,
    pub project_phase_definition: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub project_phase_definition_mapping: Option<String>,
    pub project: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub project_mapping: Option<String>,
    pub r#type: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub type_mapping: Option<String>,
    pub status: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub status_mapping: Option<String>,
    pub priority: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub priority_mapping: Option<String>,
    pub category: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub category_mapping: Option<String>,
    pub label_references: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub label_references_mapping: Option<String>,
    pub category_references: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub category_references_mapping: Option<String>,
    pub target_version_references: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub target_version_references_mapping: Option<String>,
    pub observed_version_references: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub observed_version_references_mapping: Option<String>,
    pub relations_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub relations_reference_mapping: Option<String>,
    pub activities_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub activities_reference_mapping: Option<String>,
    pub watchers_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub watchers_reference_mapping: Option<String>,
    pub time_entries_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub time_entries_reference_mapping: Option<String>,
    pub attachments_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub attachments_reference_mapping: Option<String>,
    pub available_watchers_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub available_watchers_reference_mapping: Option<String>,
    pub available_relation_candidates_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub available_relation_candidates_reference_mapping: Option<String>,
    pub costs_by_type_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub costs_by_type_reference_mapping: Option<String>,
    pub cost_summary_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub cost_summary_records_mapping: Option<String>,
    pub meeting_agenda_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub meeting_agenda_records_mapping: Option<String>,
    pub overall_costs: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub overall_costs_mapping: Option<String>,
    pub labor_costs: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub labor_costs_mapping: Option<String>,
    pub material_costs: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub material_costs_mapping: Option<String>,
    pub budget_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub budget_reference_mapping: Option<String>,
    pub project_phase_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub project_phase_reference_mapping: Option<String>,
    pub project_phase_definition_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub project_phase_definition_reference_mapping: Option<String>,
    pub project_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub project_reference_mapping: Option<String>,
    pub type_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub type_reference_mapping: Option<String>,
    pub status_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub status_reference_mapping: Option<String>,
    pub priority_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub priority_reference_mapping: Option<String>,
    pub parent_reference: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub parent_reference_mapping: Option<String>,
    pub display_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub display_id_mapping: Option<String>,
    pub parent_display_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub parent_display_id_mapping: Option<String>,
    pub ancestors: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub ancestors_mapping: Option<String>,
    pub children: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub children_mapping: Option<String>,
    pub allocated_principals: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub allocated_principals_mapping: Option<String>,
    pub schema: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub schema_mapping: Option<String>,
    #[serde(rename = "self")]
    pub self_link: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub self_mapping: Option<String>,
    pub custom_actions: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub custom_actions_mapping: Option<String>,
    pub custom_action_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub custom_action_records_mapping: Option<String>,
    pub revision_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub revision_records_mapping: Option<String>,
    pub file_links: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub file_links_mapping: Option<String>,
    pub repository_issue_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub repository_issue_records_mapping: Option<String>,
    pub repository_merge_request_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub repository_merge_request_records_mapping: Option<String>,
    pub repository_branch_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub repository_branch_records_mapping: Option<String>,
    pub repository_commit_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub repository_commit_records_mapping: Option<String>,
    pub repository_pipeline_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub repository_pipeline_records_mapping: Option<String>,
    pub custom_field_objects: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub custom_field_objects_mapping: Option<String>,
    pub file_link_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub file_link_records_mapping: Option<String>,
    pub status_metadata: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub status_metadata_mapping: Option<String>,
    pub activity_reaction_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub activity_reaction_records_mapping: Option<String>,
    pub relation_records: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub relation_records_mapping: Option<String>,
    pub revisions: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub revisions_mapping: Option<String>,
    pub markdown: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub markdown_mapping: Option<String>,
    pub origin_source: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub origin_source_mapping: Option<String>,
    pub origin_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub origin_id_mapping: Option<String>,
    pub origin_host: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub origin_host_mapping: Option<String>,
    pub origin_url: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub origin_url_mapping: Option<String>,
    pub duration: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub duration_mapping: Option<String>,
    pub readonly: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub readonly_mapping: Option<String>,
    pub has_project_attributes: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub has_project_attributes_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub ignore_non_working_days_mapping: Option<String>,
    pub allocated_time: Option<Number>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub allocated_time_mapping: Option<String>,
    pub lock_version: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub lock_version_mapping: Option<String>,
    pub position: Option<Number>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub position_mapping: Option<String>,
    pub derived_estimated_time: Option<Number>,
    pub derived_remaining_time: Option<Number>,
    pub derived_percentage_done: Option<Number>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub derived_estimated_time_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub derived_remaining_time_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub derived_percentage_done_mapping: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub progress_mapping: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub open_project_custom_fields: Option<Vec<SourceCustomField>>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub past_sprints: Option<Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceStatusCategory {
    New,
    Indeterminate,
    Done,
}

fn nullable_category<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<SourceStatusCategory>, D::Error> {
    Option::<String>::deserialize(d)?
        .map(|s| string_enum(serde::de::value::StringDeserializer::new(s)))
        .transpose()
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct SourceCustomField {
    #[serde(rename(deserialize = "_id"))]
    pub field_id: String,
    pub value: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub mapping: Option<String>,
}

/// Stored hours are numeric. External OpenProject exports use ISO durations instead.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct StoredTimeEntry {
    pub id: String,
    pub hours: Number,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub date: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub author: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub note: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MsTodoPreviousStatus {
    NotStarted,
    InProgress,
    WaitingOnOthers,
    Deferred,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsTodoImportance {
    Low,
    Normal,
    High,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct SyncTodoistOccurrence {
    #[serde(deserialize_with = "timestamp")]
    pub since: String,
    pub date: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct GoogleTaskOrderBaseline {
    #[serde(deserialize_with = "timestamp")]
    pub since: String,
    pub signature: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct GoogleTaskParentBaseline {
    #[serde(deserialize_with = "timestamp")]
    pub since: String,
    pub parent: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct PlankaLabelBaseline {
    #[serde(deserialize_with = "timestamp")]
    pub since: String,
    pub local_ids: Vec<String>,
    #[serde(deserialize_with = "objects")]
    pub remote: Vec<PlankaRemoteLabel>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct PlankaRemoteLabel {
    pub id: String,
    pub local_id: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct MsTodoLabelBaseline {
    #[serde(deserialize_with = "timestamp")]
    pub since: String,
    pub local_names: Vec<String>,
    pub categories: Vec<String>,
    #[serde(deserialize_with = "string_enum")]
    pub importance: MsTodoImportance,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraLabelBaseline {
    #[serde(deserialize_with = "timestamp")]
    pub since: String,
    pub local_ids: Vec<String>,
    #[serde(deserialize_with = "objects")]
    pub remote: Vec<JiraRemoteLabel>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub priority_id: Option<String>,
    #[serde(default, deserialize_with = "present_object")]
    pub option_ids: Option<JiraOptionIds>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraRemoteLabel {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraOptionIds {
    #[serde(default, deserialize_with = "optional_non_null")]
    pub components: Option<Vec<String>>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub fix_versions: Option<Vec<String>>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub versions: Option<Vec<String>>,
}

fn timestamp<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let date = String::deserialize(d)?;
    crate::client::datetime::validate_response_date(&date)
        .map_err(|()| serde::de::Error::custom("invalid synchronization timestamp"))?;
    Ok(date)
}
