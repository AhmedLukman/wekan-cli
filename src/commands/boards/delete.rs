use clap::Args;

use crate::{
    client::WekanClientFactory,
    command_result::{
        BoardDeleteSuccess, CancellationSuccess, CommandSuccess, DestructiveOperation,
    },
    commands::{
        authenticated::AuthenticatedContext,
        client_error::{map_client_error, protocol_error_details},
    },
    credentials::CredentialStore,
    error::{AppError, ErrorCode},
    exit_code::StableExitCode,
    input::{
        ConfirmationArgs, ConfirmationDecision, ConfirmationProvider, ConfirmationRequest,
        confirm_or_skip, escape_terminal_text,
    },
    redaction::Redactor,
};

use super::non_empty;

#[derive(Debug, Args)]
pub struct DeleteArgs {
    /// Wekan board ID to permanently delete.
    #[arg(value_parser = non_empty)]
    pub board_id: String,

    #[command(flatten)]
    pub confirmation: ConfirmationArgs,
}

pub(super) async fn execute(
    args: DeleteArgs,
    client_factory: &WekanClientFactory,
    credential_store: &dyn CredentialStore,
    confirmation: &dyn ConfirmationProvider,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(client_factory, credential_store)?;
    let credential_mutation = context.guard_deletion(credential_store, "board deletion")?;
    let request = ConfirmationRequest::new(
        DestructiveOperation::BoardDelete,
        format!(
            "Permanently delete Wekan board `{}` and all of its contents?",
            escape_terminal_text(&args.board_id)
        ),
    );
    if confirm_or_skip(&args.confirmation, confirmation, &request)?
        == ConfirmationDecision::Cancelled
    {
        return Ok(CommandSuccess::Cancelled(CancellationSuccess::new(
            DestructiveOperation::BoardDelete,
        )));
    }

    let redactor = Redactor::with_secret(context.record().token());
    let deletion = context
        .client()
        .delete_board(&args.board_id, context.record().token())
        .await;
    drop(credential_mutation);
    let deleted = deletion.map_err(|error| map_client_error(error, &redactor, "board deletion"))?;
    if deleted.board_id != args.board_id {
        let details = protocol_error_details(true);

        return Err(AppError::new(
            ErrorCode::ProtocolError,
            "Wekan reported a different deleted board ID than requested",
            StableExitCode::Transport,
        )
        .with_details(details));
    }
    Ok(CommandSuccess::BoardDeleted(BoardDeleteSuccess {
        board_id: deleted.board_id,
        deleted: true,
    }))
}
