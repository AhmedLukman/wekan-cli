use crate::{
    client::WekanClientFactory,
    command_result::CommandSuccess,
    commands::{
        authenticated::AuthenticatedContext, client_error::map_client_error, transfer::identifier,
    },
    credentials::CredentialStore,
    error::AppError,
    redaction::Redactor,
};
use clap::Args;

#[derive(Debug, Args)]
pub struct HistoryArgs {
    #[arg(value_parser = identifier)]
    card_id: String,
    #[arg(long = "board", value_parser = identifier)]
    board_id: String,
    /// Card field whose changes should be returned.
    #[arg(long, default_value = "dueAt", value_parser = ["dueAt", "startAt", "endAt", "listId"])]
    field: String,
    /// Maximum number of changes to return (1 to 500).
    #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(u16).range(1..=500))]
    limit: u16,
    /// Number of changes to skip.
    #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u32).range(0..=999_999_999))]
    offset: u32,
}

pub(super) async fn execute(
    args: HistoryArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(factory, store)?;
    let token = context.record().token();
    let result = context
        .client()
        .card_history(
            &args.board_id,
            &args.card_id,
            &args.field,
            args.limit,
            args.offset,
            token,
        )
        .await
        .map_err(|error| map_client_error(error, &Redactor::with_secret(token), "card history"))?;
    Ok(CommandSuccess::CardHistory(
        crate::command_result::CardHistory {
            board_id: args.board_id,
            card_id: args.card_id,
            field: args.field,
            changes: result.into_iter().map(Into::into).collect(),
        },
    ))
}
