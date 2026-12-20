use crate::client::{ClientError, WekanClient, transport::decode_success};
use reqwest::header::ACCEPT;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::{collections::BTreeMap, fmt::Write};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct AssigneeEffort {
    pub unit: String,
    pub assignees: Vec<IndividualEffort>,
    pub totals: EffortTotals,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct IndividualEffort {
    pub user_id: String,
    pub estimated: Number,
    pub remaining: Number,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
pub struct EffortTotals {
    pub estimated: Number,
    pub remaining: Number,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum EffortUpdate {
    Clear {
        clear: bool,
    },
    Set {
        estimated: Number,
        remaining: Number,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EffortReceipt {
    #[serde(rename = "_id")]
    pub card_id: String,
    pub user_id: String,
}

impl WekanClient {
    pub async fn set_assignee_effort(
        &self,
        board: &str,
        card: &str,
        assignee: &str,
        update: &EffortUpdate,
        token: &SecretString,
    ) -> Result<EffortReceipt, ClientError> {
        let mut url = self.board_endpoint(board, Some("cards"))?;
        url.path_segments_mut()
            .expect("HTTP endpoint")
            .extend([card, "assignee-effort", assignee]);
        let bytes = self
            .execute_success_request(
                self.http
                    .put(url)
                    .header(ACCEPT, "application/json")
                    .bearer_auth(token.expose_secret())
                    .json(update),
            )
            .await?;
        let receipt: EffortReceipt = decode_success(&bytes, "assignee effort", true)?;
        if receipt.card_id != card || receipt.user_id != assignee {
            return Err(super::protocol_error(
                "Wekan returned a different card or assignee ID".into(),
            ));
        }
        Ok(receipt)
    }
}

/// Search and native exports return stored hours keyed by the hex-encoded user ID.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "BTreeMap<String, StoredEffort>")]
pub struct StoredAssigneeEffort(BTreeMap<String, StoredEffort>);

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    deny_unknown_fields,
    rename_all(deserialize = "camelCase", serialize = "snake_case")
)]
struct StoredEffort {
    user_id: String,
    estimated_hours: Number,
    remaining_hours: Number,
}

impl TryFrom<BTreeMap<String, StoredEffort>> for StoredAssigneeEffort {
    type Error = &'static str;

    fn try_from(rows: BTreeMap<String, StoredEffort>) -> Result<Self, Self::Error> {
        for (key, entry) in &rows {
            let mut encoded = String::new();
            for byte in entry.user_id.bytes() {
                write!(encoded, "{byte:02x}").expect("writing to a string");
            }
            if key.is_empty() || *key != encoded {
                return Err("stored effort key does not match its user ID");
            }
        }
        Ok(Self(rows))
    }
}
