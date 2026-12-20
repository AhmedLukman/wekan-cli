use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CustomFieldSummary {
    pub custom_field_id: String,
    pub name: String,
    pub field_type: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CustomFieldDropdownItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_parent_href: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_short: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_unweighted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_weight: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_href: Option<String>,
    pub item_id: String,
    pub name: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CustomFieldSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jira_date_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jira_cascade: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jira_labels: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jira_source_field_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jira_single_line: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jira_rich_text: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jira_url: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jira_date_time: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_choice_binding: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_empty_choice_resource: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_comment_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_date_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_derived_date: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_scalar_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_project_formattable: Option<bool>,
    pub jira_time_field: Option<String>,
    pub jira_estimate_field_id: Option<String>,
    pub jira_estimate_unit: Option<String>,
    pub currency_code: Option<String>,
    pub dropdown_items: Option<Vec<CustomFieldDropdownItem>>,
    pub stringtemplate_format: Option<String>,
    pub stringtemplate_separator: Option<String>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CustomFieldDetail {
    pub custom_field_id: String,
    pub board_ids: Vec<String>,
    pub name: String,
    pub field_type: String,
    pub settings: CustomFieldSettings,
    pub show_on_card: bool,
    pub automatically_on_card: bool,
    pub always_on_card: bool,
    pub show_label_on_mini_card: bool,
    pub show_sum_at_top_of_list: bool,
    pub created_at: Option<String>,
    pub modified_at: String,
    pub card_kinds: Option<Vec<String>>,
    pub read_only: Option<bool>,
    pub admin_only: Option<bool>,
    pub sort: Option<serde_json::Number>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CustomFieldCollectionSuccess {
    pub board_id: String,
    pub custom_fields: Vec<CustomFieldSummary>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CustomFieldCreateSuccess {
    pub board_id: String,
    pub custom_field_id: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CustomFieldUpdateSuccess {
    pub board_id: String,
    pub custom_field_id: String,
    pub submitted_fields: Vec<CustomFieldSubmittedField>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CustomFieldDeleteSuccess {
    pub board_id: String,
    pub custom_field_id: String,
    pub delete_mode: CustomFieldDeleteMode,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldSubmittedField {
    Name,
    Type,
    Settings,
    ShowOnCard,
    AutomaticallyOnCard,
    AlwaysOnCard,
    ShowLabelOnMiniCard,
    ShowSumAtTopOfList,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldDeleteMode {
    Hard,
}
