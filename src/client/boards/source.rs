//! Stored project metadata shared by board reads, native JSON and Jira exports.
//! Wekan v13.65 models/boards.js and models/lib/jiraProjectIdentity.js.

use crate::client::decoding::{
    object, objects, optional_enum, optional_non_null, present_object, present_objects, string_enum,
};
use serde::{Deserialize, Serialize};

/// Board labels can retain mapped Wekan user IDs alongside Jira display names.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraComponent {
    #[serde(default, deserialize_with = "optional_non_null")]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub lead_display_name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub assignee_display_name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub real_assignee_display_name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub lead_user_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub assignee_user_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub real_assignee_user_id: Option<String>,
    #[serde(default, deserialize_with = "optional_enum")]
    pub assignee_type: Option<JiraComponentAssigneeType>,
    #[serde(default, deserialize_with = "optional_enum")]
    pub real_assignee_type: Option<JiraComponentAssigneeType>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_assignee_type_valid: Option<bool>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JiraComponentAssigneeType {
    ProjectDefault,
    ComponentLead,
    ProjectLead,
    Unassigned,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraProjectStatus {
    pub id: String,
    #[serde(deserialize_with = "string_enum")]
    pub category: JiraStatusCategory,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub category_name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub issue_type_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub issue_type_name: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum JiraStatusCategory {
    New,
    Indeterminate,
    Done,
    Undefined,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraProjectIdentity {
    pub key: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub project_type_key: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub style: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub simplified: Option<bool>,
    #[serde(default, deserialize_with = "optional_enum")]
    pub assignee_type: Option<JiraAssigneeType>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub lead_display_name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub url: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub priority_scheme_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub priority_catalog_name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub previous_keys: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present_object")]
    pub issue_security_scheme: Option<JiraIssueSecurityScheme>,
    #[serde(default, deserialize_with = "present_object")]
    pub permission_scheme: Option<JiraPermissionScheme>,
    #[serde(default, deserialize_with = "present_object")]
    pub notification_scheme: Option<JiraNotificationScheme>,
    #[serde(default, deserialize_with = "present_objects")]
    pub roles: Option<Vec<JiraRole>>,
    #[serde(default, deserialize_with = "present_object")]
    pub insight: Option<JiraInsight>,
    #[serde(default, deserialize_with = "present_object")]
    pub classification: Option<JiraClassification>,
    #[serde(default, deserialize_with = "present_objects")]
    pub priorities: Option<Vec<JiraPriority>>,
    #[serde(default, deserialize_with = "present_object")]
    pub workflow_scheme: Option<JiraWorkflowScheme>,
    #[serde(default, deserialize_with = "present_object")]
    pub field_configuration_scheme: Option<JiraFieldConfigurationScheme>,
    #[serde(default, deserialize_with = "present_object")]
    pub field_scheme: Option<JiraFieldScheme>,
    #[serde(default, deserialize_with = "present_object")]
    pub issue_type_screen_scheme: Option<JiraIssueTypeScreenScheme>,
    #[serde(default, deserialize_with = "present_object")]
    pub issue_type_scheme: Option<JiraIssueTypeScheme>,
    #[serde(default, deserialize_with = "present_object")]
    pub avatars: Option<JiraAvatars>,
    #[serde(default, deserialize_with = "present_objects")]
    pub features: Option<Vec<JiraFeature>>,
    #[serde(default, deserialize_with = "present_objects")]
    pub hierarchy: Option<Vec<JiraHierarchyLevel>>,
    #[serde(default, deserialize_with = "present_objects")]
    pub issue_types: Option<Vec<JiraIssueType>>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JiraAssigneeType {
    ProjectLead,
    Unassigned,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraIssueSecurityScheme {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub default_level_id: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub levels: Option<Vec<JiraSecurityLevel>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraSecurityLevel {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraPermissionScheme {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub grants: Option<Vec<JiraPermissionGrant>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraPermissionGrant {
    pub id: String,
    pub permission: String,
    pub holder_type: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraNotificationScheme {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub events: Option<Vec<JiraNotificationEvent>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraNotificationEvent {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub recipient_types: Option<Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraRole {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub translated_name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub r#type: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub admin: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub default: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub role_configurable: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraInsight {
    #[serde(default, deserialize_with = "optional_non_null")]
    pub total_issue_count: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub last_issue_update_time: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraClassification {
    #[serde(default, deserialize_with = "optional_non_null")]
    pub container_override: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub classification_levels: Option<Vec<JiraClassificationLevel>>,
    #[serde(default, deserialize_with = "present_object")]
    pub default_classification_level: Option<JiraClassificationLevel>,
    #[serde(default, deserialize_with = "present_object")]
    pub organization_classification_level: Option<JiraClassificationLevel>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraClassificationLevel {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub rank: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub status: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub color: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub guideline: Option<String>,
    #[serde(
        rename(deserialize = "guidelineADF"),
        default,
        deserialize_with = "optional_non_null"
    )]
    pub guideline_adf: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraPriority {
    pub id: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub status_color: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_default: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraWorkflowScheme {
    #[serde(default, deserialize_with = "optional_non_null")]
    pub id: Option<String>,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub default_workflow: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub issue_type_mappings: Option<Vec<JiraWorkflowMapping>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraWorkflowMapping {
    pub issue_type_id: String,
    pub workflow: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraFieldConfigurationScheme {
    #[serde(default, deserialize_with = "optional_non_null")]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_default: Option<bool>,
    #[serde(default, deserialize_with = "present_objects")]
    pub issue_type_mappings: Option<Vec<JiraFieldConfigurationMapping>>,
    #[serde(default, deserialize_with = "present_objects")]
    pub configurations: Option<Vec<JiraFieldConfiguration>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraFieldConfigurationMapping {
    pub issue_type_id: String,
    pub field_configuration_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraFieldConfiguration {
    pub id: String,
    #[serde(deserialize_with = "objects")]
    pub fields: Vec<JiraConfiguredField>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraConfiguredField {
    pub id: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_hidden: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_required: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub renderer: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraFieldScheme {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub fields_count: Option<u64>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_default: Option<bool>,
    #[serde(default, deserialize_with = "present_objects")]
    pub fields: Option<Vec<JiraSchemeField>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraSchemeField {
    pub id: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub allowed_operations: Option<Vec<String>>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub restricted_to_work_types: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present_object")]
    pub parameters: Option<JiraFieldParameters>,
    #[serde(default, deserialize_with = "present_objects")]
    pub work_type_parameters: Option<Vec<JiraWorkTypeParameters>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraFieldParameters {
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_required: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub renderer_type: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraWorkTypeParameters {
    pub work_type_id: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_required: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub renderer_type: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraIssueTypeScreenScheme {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub issue_type_mappings: Option<Vec<JiraScreenSchemeMapping>>,
    #[serde(default, deserialize_with = "present_objects")]
    pub screen_schemes: Option<Vec<JiraScreenScheme>>,
    #[serde(default, deserialize_with = "present_objects")]
    pub screens: Option<Vec<JiraScreen>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraScreenSchemeMapping {
    pub issue_type_id: String,
    pub screen_scheme_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraScreenScheme {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(deserialize_with = "object")]
    pub screens: JiraScreenOperations,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraScreenOperations {
    pub default: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub create: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub edit: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub view: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraScreen {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub tabs: Option<Vec<JiraScreenTab>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraScreenTab {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "present_objects")]
    pub fields: Option<Vec<JiraScreenField>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraScreenField {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraIssueTypeScheme {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub default_issue_type_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_default: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub issue_type_ids: Option<Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraAvatars {
    #[serde(default, deserialize_with = "present_objects")]
    pub system: Option<Vec<JiraAvatar>>,
    #[serde(default, deserialize_with = "present_objects")]
    pub custom: Option<Vec<JiraAvatar>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraAvatar {
    pub id: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_selected: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub is_deletable: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraFeature {
    pub id: String,
    pub name: String,
    pub state: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub toggle_locked: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub prerequisites: Option<Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraHierarchyLevel {
    pub level: i64,
    pub name: String,
    #[serde(deserialize_with = "objects")]
    pub issue_types: Vec<JiraHierarchyIssueType>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraHierarchyIssueType {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub entity_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub avatar_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct JiraIssueType {
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub entity_id: Option<String>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub avatar_id: Option<String>,
    #[serde(default, deserialize_with = "present_object")]
    pub scope: Option<JiraIssueTypeScope>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub subtask: Option<bool>,
    #[serde(default, deserialize_with = "optional_non_null")]
    pub hierarchy_level: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraIssueTypeScope {
    #[serde(deserialize_with = "string_enum")]
    pub r#type: JiraScopeType,
    #[serde(deserialize_with = "object")]
    pub project: JiraProjectId,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JiraScopeType {
    Project,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JiraProjectId {
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all(deserialize = "camelCase"))]
pub struct ImportSyncSource {
    #[serde(deserialize_with = "string_enum")]
    pub r#type: ImportSyncProvider,
    pub url: String,
    pub project_key: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportSyncProvider {
    Jira,
    Openproject,
    Ticktickapi,
    Youtrackapi,
    Azuredevopsapi,
    Mslistsapi,
    Planeapi,
    Linearapi,
    Todoistapi,
    Mondayapi,
    Asana,
    Clickupapi,
    Kanbanflow,
    Meistertaskapi,
    Plannerapi,
    Onenote,
    Notionapi,
    Quireapi,
    Businessmapapi,
    Basecamp,
    Redmineapi,
    Fizzyapi,
    Deck,
    Planka,
    Kanboard,
    Zenkit,
    Focalboardapi,
    Vikunjaapi,
    Wrikeapi,
    Teamworkapi,
}
