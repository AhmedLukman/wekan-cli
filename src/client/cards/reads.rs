use reqwest::header::ACCEPT;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use serde_json::Number;

use super::{
    CardDocument, ClientError, MAX_CARD_COLLECTION_RESPONSE_BYTES, WekanClient, require_non_empty,
    validate_card_read, validate_optional_date_time, validate_optional_id,
};
use crate::client::transport::decode_success;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct SwimlaneCardSummary {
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
    pub list_id: Option<String>,
    pub received_at: Option<String>,
    pub start_at: Option<String>,
    pub due_at: Option<String>,
    pub end_at: Option<String>,
    pub assignees: Option<Vec<Option<String>>>,
    pub sort: Option<Number>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BoardCardCount {
    board_cards_count: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListCardCount {
    list_cards_count: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BoardCardSummary {
    pub created_at: Option<String>,
    pub user_id: Option<String>,
    pub swimlane_id: Option<String>,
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
    #[serde(rename = "_id")]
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

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BoardCardChanges {
    pub cards: Vec<BoardCardSummary>,
    pub removed_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct HistoryEntry {
    pub date: String,
    pub user_id: Option<String>,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

impl WekanClient {
    pub async fn board_cards(
        &self,
        board: &str,
        since: Option<&str>,
        token: &SecretString,
    ) -> Result<BoardCardChanges, ClientError> {
        let mut url = self.board_endpoint(board, Some("cards"))?;
        if let Some(since) = since {
            url.query_pairs_mut().append_pair("modifiedSince", since);
        }
        let bytes = self
            .execute_success_request_with_limit(
                self.http
                    .get(url)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
                MAX_CARD_COLLECTION_RESPONSE_BYTES,
            )
            .await?;
        let changes = if since.is_some() {
            decode_success(&bytes, "board card changes", true)?
        } else {
            BoardCardChanges {
                cards: decode_success(&bytes, "board cards", true)?,
                removed_ids: Vec::new(),
            }
        };
        for card in &changes.cards {
            require_non_empty(&card.card_id, "board cards", "card id")?;
            for (date, name) in [
                (&card.created_at, "createdAt"),
                (&card.modified_at, "modifiedAt"),
                (&card.date_last_activity, "dateLastActivity"),
                (&card.last_comment_at, "lastCommentAt"),
                (&card.received_at, "receivedAt"),
                (&card.start_at, "startAt"),
                (&card.due_at, "dueAt"),
                (&card.end_at, "endAt"),
            ] {
                validate_optional_date_time(date.as_deref(), name, "board cards")?;
            }
        }
        Ok(changes)
    }

    pub async fn card_history(
        &self,
        board: &str,
        card: &str,
        field: &str,
        limit: u16,
        offset: u32,
        token: &SecretString,
    ) -> Result<Vec<HistoryEntry>, ClientError> {
        let mut url = self.board_endpoint(board, Some("cards"))?;
        url.path_segments_mut()
            .expect("HTTP endpoint")
            .extend([card, "history"]);
        url.query_pairs_mut()
            .append_pair("field", field)
            .append_pair("limit", &limit.to_string())
            .append_pair("offset", &offset.to_string());
        let bytes = self
            .execute_success_request(
                self.http
                    .get(url)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
            )
            .await?;
        let entries: Vec<HistoryEntry> = decode_success(&bytes, "card history", true)?;
        for entry in &entries {
            super::validate_date_time(&entry.date, "date", "card history")?;
        }
        Ok(entries)
    }

    pub async fn board_card_count(
        &self,
        board_id: &str,
        token: &SecretString,
    ) -> Result<u64, ClientError> {
        let body = self
            .execute_success_request(
                self.http
                    .get(self.board_endpoint(board_id, Some("cards_count"))?)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
            )
            .await?;
        let count: BoardCardCount = decode_success(&body, "board card count", true)?;
        Ok(count.board_cards_count)
    }

    pub async fn list_card_count(
        &self,
        board_id: &str,
        list_id: &str,
        token: &SecretString,
    ) -> Result<u64, ClientError> {
        let mut endpoint = self.list_endpoint(board_id, Some(list_id))?;
        endpoint
            .path_segments_mut()
            .expect("HTTP endpoint")
            .push("cards_count");
        let body = self
            .execute_success_request(
                self.http
                    .get(endpoint)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
            )
            .await?;
        let count: ListCardCount = decode_success(&body, "list card count", true)?;
        Ok(count.list_cards_count)
    }

    pub async fn card_by_id(
        &self,
        card_id: &str,
        token: &SecretString,
    ) -> Result<CardDocument, ClientError> {
        let mut endpoint = self
            .server()
            .join("api/cards")
            .map_err(|_| super::protocol_error("could not build the card endpoint".into()))?;
        endpoint
            .path_segments_mut()
            .expect("HTTP endpoint")
            .push(card_id);
        let body = self
            .execute_success_request(
                self.http
                    .get(endpoint)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
            )
            .await?;
        validate_card_read(decode_success(&body, "card lookup by ID", true)?)
    }

    pub async fn swimlane_cards(
        &self,
        board_id: &str,
        swimlane_id: &str,
        token: &SecretString,
    ) -> Result<Vec<SwimlaneCardSummary>, ClientError> {
        let mut endpoint = self.swimlane_endpoint(board_id, Some(swimlane_id))?;
        endpoint
            .path_segments_mut()
            .expect("HTTP endpoint")
            .push("cards");
        let body = self
            .execute_success_request_with_limit(
                self.http
                    .get(endpoint)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret()),
                MAX_CARD_COLLECTION_RESPONSE_BYTES,
            )
            .await?;
        let cards: Vec<SwimlaneCardSummary> =
            decode_success(&body, "swimlane card collection", true)?;
        for card in &cards {
            require_non_empty(&card.card_id, "swimlane card collection", "card id")?;
            validate_optional_id(
                card.list_id.as_deref(),
                "swimlane card collection",
                "list id",
            )?;
            for id in card.assignees.iter().flatten().flatten() {
                require_non_empty(id, "swimlane card collection", "assignee id")?;
            }
            for (field, value) in [
                ("modifiedAt", &card.modified_at),
                ("dateLastActivity", &card.date_last_activity),
                ("lastCommentAt", &card.last_comment_at),
                ("receivedAt", &card.received_at),
                ("startAt", &card.start_at),
                ("dueAt", &card.due_at),
                ("endAt", &card.end_at),
            ] {
                validate_optional_date_time(value.as_deref(), field, "swimlane card collection")?;
            }
        }
        Ok(cards)
    }
}
