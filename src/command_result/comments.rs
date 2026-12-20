use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CommentSummary {
    pub created_at: Option<String>,
    pub modified_at: Option<String>,
    pub parent_id: String,
    pub comment_id: String,
    pub text: String,
    pub author_id: String,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CommentCollectionSuccess {
    pub board_id: String,
    pub card_id: String,
    pub comments: Vec<CommentSummary>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BoardCommentSummary {
    pub comment_id: String,
    pub text: String,
    pub author_id: String,
    pub card_id: String,
    pub created_at: Option<String>,
    pub modified_at: Option<String>,
    pub parent_id: String,
}

impl From<crate::client::comments::BoardComment> for BoardCommentSummary {
    fn from(value: crate::client::comments::BoardComment) -> Self {
        Self {
            comment_id: value.comment_id,
            text: value.text,
            author_id: value.author_id,
            card_id: value.card_id,
            created_at: value.created_at,
            modified_at: value.modified_at,
            parent_id: value.parent_id,
        }
    }
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct BoardComments {
    pub board_id: String,
    pub comments: Vec<BoardCommentSummary>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CommentDetail {
    pub open_project_journal: Option<crate::client::metadata::OpenProjectJournal>,
    pub open_project_activity_detail_lengths: Option<Vec<u64>>,
    pub comment_id: String,
    pub board_id: String,
    pub card_id: String,
    pub text: String,
    pub parent_id: Option<String>,
    pub created_at: String,
    pub modified_at: String,
    pub author_id: String,
    pub sync_comment_id: Option<String>,
    pub open_project_comment_send_started_at: Option<String>,
    pub open_project_sent_comment_id: Option<String>,
    pub jira_comment_send_started_at: Option<String>,
    pub jira_comment_delivery_id: Option<String>,
    pub jira_sent_comment_id: Option<String>,
    pub planka_comment_send_started_at: Option<String>,
    pub planka_sent_comment_id: Option<String>,
    pub planka_comment_sent_baseline: Option<crate::client::metadata::PlankaCommentSentBaseline>,
    pub todoist_send_started_at: Option<String>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CommentCreateSuccess {
    pub board_id: String,
    pub card_id: String,
    pub comment_id: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CommentDeleteMode {
    Hard,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct CommentDeleteSuccess {
    pub board_id: String,
    pub card_id: String,
    pub comment_id: String,
    pub deleted: bool,
    pub delete_mode: CommentDeleteMode,
}
