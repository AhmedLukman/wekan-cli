use clap::Args;

use crate::{
    client::{CreateCommentRequest, WekanClientFactory, comments::is_blank_comment_text},
    command_result::{CommandSuccess, CommentCreateSuccess},
    commands::{authenticated::AuthenticatedContext, client_error::map_client_error},
    credentials::CredentialStore,
    error::AppError,
    redaction::Redactor,
};

use super::non_empty;

#[derive(Debug, Args)]
#[command(
    after_help = "Warning: Wekan v13.65 can disable your account if the card is missing or belongs to another board. Check the board and card IDs before submitting.\n\nExample:\n  wekan comment create --board board-id --card card-id --text \"Ready for review\""
)]
#[command(next_help_heading = "Fields")]
pub struct CreateArgs {
    /// Reply to a comment on the same card.
    #[arg(long, value_parser = non_empty)]
    pub parent_id: Option<String>,
    /// Wekan board ID.
    #[arg(long = "board", value_parser = non_empty, help_heading = "Target")]
    pub board_id: String,

    /// Wekan card ID.
    #[arg(long = "card", value_parser = non_empty, help_heading = "Target")]
    pub card_id: String,

    /// Comment text; Wekan trims JavaScript whitespace and preserves other characters.
    #[arg(long, value_parser = comment_text)]
    pub text: String,
}

fn comment_text(value: &str) -> Result<String, String> {
    if is_blank_comment_text(value) {
        Err("comment text must not be empty or JavaScript whitespace".to_owned())
    } else {
        Ok(value.to_owned())
    }
}

pub(super) async fn execute(
    args: CreateArgs,
    client_factory: &WekanClientFactory,
    credential_store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(client_factory, credential_store)?;
    let redactor = Redactor::with_secret(context.record().token());
    let created = context
        .client()
        .create_comment(
            &args.board_id,
            &args.card_id,
            &CreateCommentRequest {
                parent_id: args.parent_id,
                text: args.text,
            },
            context.record().token(),
        )
        .await
        .map_err(|error| {
            let error = map_client_error(error, &redactor, "comment creation");
            let details = error.details();
            if details.http_status == Some(404)
                && details.server_error.as_deref() == Some("Card not found")
            {
                error.with_message(
                    "The card was not found on this board. Wekan may have disabled your account. Check your account status before trying again.",
                )
            } else {
                error
            }
        })?;
    Ok(CommandSuccess::CommentCreated(CommentCreateSuccess {
        board_id: args.board_id,
        card_id: args.card_id,
        comment_id: created.comment_id,
    }))
}
