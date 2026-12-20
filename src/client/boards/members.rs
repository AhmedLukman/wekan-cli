use reqwest::header::ACCEPT;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::{BoardSummary, ClientError, WekanClient, validate_board_summaries};
use crate::client::transport::decode_success;

/// Named roles take precedence over individual flags in Wekan v13.65.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardMemberPermissions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_admin: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_no_comments: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_comment_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_worker: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_normal_assigned_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_comment_assigned_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_read_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_read_assigned_only: Option<bool>,
}

#[derive(Serialize)]
struct AddRequest<'a> {
    action: &'static str,
    #[serde(flatten)]
    permissions: &'a BoardMemberPermissions,
}

#[derive(Serialize)]
struct RemoveRequest {
    action: &'static str,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DirectoryMember {
    pub user_id: String,
    #[serde(deserialize_with = "crate::client::metadata::required_nullable")]
    pub username: Option<String>,
    #[serde(deserialize_with = "crate::client::metadata::required_nullable")]
    pub fullname: Option<String>,
    #[serde(deserialize_with = "crate::client::metadata::required_nullable")]
    pub initials: Option<String>,
    pub is_active: bool,
    #[serde(deserialize_with = "crate::client::metadata::required_nullable")]
    pub role: Option<String>,
}

impl WekanClient {
    pub async fn board_member_directory(
        &self,
        board: &str,
        token: &SecretString,
    ) -> Result<Vec<DirectoryMember>, ClientError> {
        validate_id(board)?;
        let bytes = self
            .execute_success_request(
                self.http
                    .get(self.board_endpoint(board, Some("members"))?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
            )
            .await?;
        decode_success(&bytes, "board member directory", true)
    }

    pub async fn add_board_member(
        &self,
        board: &str,
        user: &str,
        permissions: &BoardMemberPermissions,
        token: &SecretString,
    ) -> Result<Vec<BoardSummary>, ClientError> {
        let body = self
            .execute_success_request(
                self.http
                    .post(self.board_member_endpoint(board, user, Some("add"))?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret())
                    .json(&AddRequest {
                        action: "add",
                        permissions,
                    }),
            )
            .await?;
        validate_board_summaries(
            decode_success(&body, "board member add", true)?,
            "board member add",
        )
    }

    pub async fn remove_board_member(
        &self,
        board: &str,
        user: &str,
        token: &SecretString,
    ) -> Result<Vec<BoardSummary>, ClientError> {
        let body = self
            .execute_success_request(
                self.http
                    .post(self.board_member_endpoint(board, user, Some("remove"))?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret())
                    .json(&RemoveRequest { action: "remove" }),
            )
            .await?;
        validate_board_summaries(
            decode_success(&body, "board member remove", true)?,
            "board member remove",
        )
    }

    pub async fn update_board_member(
        &self,
        board: &str,
        user: &str,
        permissions: &BoardMemberPermissions,
        token: &SecretString,
    ) -> Result<u64, ClientError> {
        let body = self
            .execute_success_request(
                self.http
                    .post(self.board_member_endpoint(board, user, None)?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret())
                    .json(permissions),
            )
            .await?;
        decode_success(&body, "board member update", true)
    }

    fn board_member_endpoint(
        &self,
        board: &str,
        user: &str,
        suffix: Option<&str>,
    ) -> Result<reqwest::Url, ClientError> {
        for id in [board, user] {
            validate_id(id)?;
        }
        let mut endpoint = self.board_endpoint(board, Some("members"))?;
        let mut segments = endpoint
            .path_segments_mut()
            .expect("the server URL supports path segments");
        segments.push(user);
        if let Some(suffix) = suffix {
            segments.push(suffix);
        }
        drop(segments);
        Ok(endpoint)
    }
}

pub(crate) fn validate_id(id: &str) -> Result<(), ClientError> {
    if crate::client::trim_javascript_whitespace(id).is_empty() || matches!(id, "." | "..") {
        return Err(ClientError::Protocol {
            diagnostic: None,
            message: "membership identifiers must be nonblank and cannot be dot-only; no request was sent".into(),
            success_status_received: false,
        });
    }
    Ok(())
}
