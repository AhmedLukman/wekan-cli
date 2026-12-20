mod create;
mod delete;
mod labels;
mod update;

use std::path::PathBuf;

use crate::{
    client::{Object, WekanClientFactory},
    command_result::{CardBatchResult, CommandSuccess},
    credentials::CredentialStore,
    error::{AppError, ErrorCode, ErrorDetails},
    exit_code::StableExitCode,
    input::{BinaryInputError, ConfirmationProvider, PayloadSource},
};
use clap::{ArgGroup, Args, Subcommand};

#[derive(Debug, Args)]
pub struct BulkArgs {
    #[command(subcommand)]
    pub command: BulkCommand,
}
#[derive(Debug, Subcommand)]
pub enum BulkCommand {
    /// Update 1-500 cards. Each entry takes cardId, revision, fields and optional customFields.
    Update(update::UpdateArgs),
    /// Create 1-500 cards from a JSON array in one request.
    Create(create::CreateArgs),
    /// Permanently delete 1-500 requested cards and soft-delete their attachments.
    Delete(delete::DeleteArgs),
    /// Merge label additions/removals on 1-500 active cards.
    Labels(labels::LabelsArgs),
}

#[derive(Debug, Args)]
pub struct Target {
    /// Wekan board ID.
    #[arg(long = "board", value_parser = crate::commands::custom_fields::non_empty)]
    pub board_id: String,
    /// Card ID; repeat in caller order. Duplicate IDs are preserved.
    #[arg(long = "card", required = true, value_parser = body_id)]
    pub card_ids: Vec<String>,
}

fn body_id(value: &str) -> Result<String, String> {
    if value.is_empty() {
        Err("identifier must not be empty".into())
    } else {
        Ok(value.to_owned())
    }
}

fn validate_count(count: usize) -> Result<(), AppError> {
    if !(1..=500).contains(&count) {
        return Err(AppError::invalid_input(
            "bulk operations require 1-500 cards; no request was sent",
        ));
    }
    Ok(())
}

fn finish(batch: CardBatchResult) -> Result<CommandSuccess, AppError> {
    if batch.incomplete() {
        return Err(AppError::new(ErrorCode::BatchIncomplete,
            "Wekan completed the batch with failed items or unmatched card IDs; inspect batch_result before retrying",
            StableExitCode::Server).with_details(ErrorDetails {
                batch_result: Some(batch), http_status: Some(200), http_success: Some(true), retry_safe: Some(false),
                ..ErrorDetails::default()
            }));
    }
    Ok(CommandSuccess::CardBatch(batch))
}

const MAX_JSON_BYTES: usize = 50 * 1024 * 1024;

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("cards_source").args(["cards", "cards_file", "cards_stdin"]).required(true)))]
struct CardsSource {
    /// JSON array of card objects (50 MiB limit).
    #[arg(long, value_name = "JSON")]
    cards: Option<String>,
    /// Read a UTF-8 JSON array of card objects from a regular file (50 MiB limit).
    #[arg(long, value_name = "PATH")]
    cards_file: Option<PathBuf>,
    /// Read a UTF-8 JSON array of card objects from standard input (50 MiB limit).
    #[arg(long)]
    cards_stdin: bool,
}

fn input_error(error: BinaryInputError) -> AppError {
    match error {
        BinaryInputError::TooLarge => AppError::invalid_input(
            "bulk card JSON input exceeds the 50 MiB client limit; no request was sent",
        ),
        BinaryInputError::NotRegularFile => AppError::invalid_input(
            "bulk card JSON file input must be a regular file; no request was sent",
        ),
        BinaryInputError::Io { .. } => AppError::new(
            ErrorCode::FileIoError,
            "could not read the bulk card JSON input",
            StableExitCode::Transport,
        ),
    }
}

impl CardsSource {
    async fn read<T: serde::de::DeserializeOwned>(self) -> Result<Vec<T>, AppError> {
        let source = if let Some(cards) = self.cards {
            PayloadSource::Text(cards)
        } else if let Some(path) = self.cards_file {
            PayloadSource::File(path)
        } else {
            PayloadSource::Stdin
        };
        let bytes = source
            .acquire_bounded(MAX_JSON_BYTES)
            .await
            .map_err(input_error)?;
        let cards: Vec<Object<T>> = serde_json::from_slice(&bytes).map_err(|error| {
            AppError::invalid_input(format!(
                "expected a JSON array of card objects with supported camelCase properties at line {}, column {}; no request was sent",
                error.line(),error.column()
            ))
        })?;
        validate_count(cards.len())?;
        Ok(cards.into_iter().map(|card| card.0).collect())
    }
}

pub(super) async fn dispatch(
    command: BulkCommand,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
    confirmation: &dyn ConfirmationProvider,
) -> Result<CommandSuccess, AppError> {
    match command {
        BulkCommand::Update(args) => update::execute(args, factory, store).await,
        BulkCommand::Create(args) => create::execute(args, factory, store).await,
        BulkCommand::Delete(args) => delete::execute(args, factory, store, confirmation).await,
        BulkCommand::Labels(args) => labels::execute(args, factory, store).await,
    }
}
