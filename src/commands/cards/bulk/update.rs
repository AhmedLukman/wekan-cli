use crate::{
    client::{WekanClientFactory, cards::bulk::BulkCardUpdate},
    command_result::{BulkCardUpdateItem, BulkCardUpdateResult, CardBatchResult, CommandSuccess},
    commands::{
        authenticated::AuthenticatedContext, client_error::map_client_error_with_not_found,
        custom_fields::non_empty,
    },
    credentials::CredentialStore,
    error::AppError,
    redaction::Redactor,
};
use clap::Args;

#[derive(Debug, Args)]
pub struct UpdateArgs {
    /// Wekan board ID.
    #[arg(long = "board", value_parser = non_empty)]
    board_id: String,
    #[command(flatten)]
    source: super::CardsSource,
}

pub(super) async fn execute(
    args: UpdateArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    let cards = args.source.read::<BulkCardUpdate>().await?;
    if cards
        .iter()
        .any(|c| c.card_id.is_empty() || c.fields.custom_fields.is_some())
    {
        return Err(AppError::invalid_input(
            "supply a cardId and put customFields beside fields in each bulk update",
        ));
    }
    let context = AuthenticatedContext::load(factory, store)?;
    let token = context.record().token();
    let redactor = Redactor::with_secret(token);
    let results = context
        .client()
        .bulk_update_cards(&args.board_id, &cards, token)
        .await
        .map_err(|err| {
            map_client_error_with_not_found(
                err,
                &redactor,
                "bulk card update",
                "The requested board was not found.",
            )
        })?;
    super::finish(CardBatchResult::CardBulkUpdate(BulkCardUpdateResult {
        board_id: args.board_id,
        results: results
            .into_iter()
            .map(|item| BulkCardUpdateItem {
                card_id: item.card_id,
                status: item.status,
                updated: item.updated,
                reason: item.reason.map(|reason| redactor.redact(&reason)),
                code: item.code.map(|code| redactor.redact(&code)),
                missing_fields: item
                    .missing_fields
                    .map(|fields| crate::commands::cards::redact_missing_fields(fields, &redactor)),
            })
            .collect(),
    }))
}
