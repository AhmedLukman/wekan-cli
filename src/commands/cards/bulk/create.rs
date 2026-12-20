use crate::{
    client::{
        WekanClientFactory,
        cards::bulk::{BulkCreateCardInput, BulkCreateCardsRequest},
    },
    command_result::{BulkCardCreateItem, BulkCardCreateResult, CardBatchResult, CommandSuccess},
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
pub struct CreateArgs {
    /// Wekan board ID.
    #[arg(long = "board", value_parser = non_empty)]
    board_id: String,
    /// Wekan list ID.
    #[arg(long = "list", value_parser = non_empty)]
    list_id: String,
    /// Default swimlane; a card's nonempty swimlaneId takes precedence.
    #[arg(long, value_parser = super::body_id)]
    swimlane_id: Option<String>,
    #[command(flatten)]
    source: super::CardsSource,
}

pub(super) async fn execute(
    args: CreateArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    let cards = args.source.read::<BulkCreateCardInput>().await?;
    let request = BulkCreateCardsRequest {
        swimlane_id: args.swimlane_id,
        cards,
    };
    let context = AuthenticatedContext::load(factory, store)?;
    let redactor = Redactor::with_secret(context.record().token());
    let results = context
        .client()
        .bulk_create_cards(
            &args.board_id,
            &args.list_id,
            &request,
            context.record().token(),
        )
        .await
        .map_err(|error| {
            map_client_error_with_not_found(
                error,
                &redactor,
                "bulk card creation",
                "the requested Wekan board or list was not found",
            )
        })?;
    super::finish(CardBatchResult::CardBulkCreate(BulkCardCreateResult {
        board_id: args.board_id,
        list_id: args.list_id,
        results: results
            .into_iter()
            .map(|item| BulkCardCreateItem {
                index: item.index,
                card_id: item.card_id,
                error: item.error.map(|error| redactor.redact(&error)),
            })
            .collect(),
    }))
}
