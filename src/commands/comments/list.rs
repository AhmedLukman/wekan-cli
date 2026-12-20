use clap::Args;

use crate::{
    client::WekanClientFactory,
    command_result::{CommandSuccess, CommentCollectionSuccess, CommentSummary},
    commands::{authenticated::AuthenticatedContext, client_error::map_client_error},
    credentials::CredentialStore,
    error::AppError,
    redaction::Redactor,
};

use super::non_empty;

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  wekan comment list --board board-id --card card-id")]
pub struct ListArgs {
    /// Wekan board ID.
    #[arg(long = "board", value_parser = non_empty, help_heading = "Target")]
    pub board_id: String,

    /// Wekan card ID.
    #[arg(long = "card", value_parser = non_empty, help_heading = "Target")]
    pub card_id: Option<String>,
    /// Board-wide changes since this ISO timestamp (inclusive).
    #[arg(long, conflicts_with = "card_id")]
    since: Option<String>,
}

pub(super) async fn execute(
    args: ListArgs,
    client_factory: &WekanClientFactory,
    credential_store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(client_factory, credential_store)?;
    let redactor = Redactor::with_secret(context.record().token());
    let Some(card_id) = args.card_id else {
        let comments = context
            .client()
            .board_comments(
                &args.board_id,
                args.since.as_deref(),
                context.record().token(),
            )
            .await
            .map_err(|error| map_client_error(error, &redactor, "board comment collection"))?;
        return Ok(CommandSuccess::BoardComments(
            crate::command_result::BoardComments {
                board_id: args.board_id,
                comments: comments.into_iter().map(Into::into).collect(),
            },
        ));
    };
    let comments = context
        .client()
        .card_comments(&args.board_id, &card_id, context.record().token())
        .await
        .map_err(|error| map_client_error(error, &redactor, "card comment collection"))?;
    Ok(CommandSuccess::CommentCollection(
        CommentCollectionSuccess {
            board_id: args.board_id,
            card_id,
            comments: comments
                .into_iter()
                .map(|comment| CommentSummary {
                    created_at: comment.created_at,
                    modified_at: comment.modified_at,
                    parent_id: comment.parent_id,
                    comment_id: comment.comment_id,
                    text: comment.text,
                    author_id: comment.author_id,
                })
                .collect(),
        },
    ))
}
