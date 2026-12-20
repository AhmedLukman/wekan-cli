use crate::{
    client::{
        Revision, WekanClientFactory,
        boards::labels::{AddBoardLabelRequest, LABEL_COLORS},
    },
    command_result::{
        BoardDetailLabel, BoardLabelAdded, BoardLabelCollection, BoardLabelDeleted,
        CancellationSuccess, CommandSuccess, DestructiveOperation,
    },
    commands::{
        authenticated::AuthenticatedContext, client_error::map_client_error_with_not_found,
        custom_fields::non_empty,
    },
    credentials::CredentialStore,
    error::AppError,
    input::{
        ConfirmationArgs, ConfirmationDecision, ConfirmationProvider, ConfirmationRequest,
        confirm_or_skip, escape_terminal_text,
    },
    redaction::Redactor,
};
use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub struct LabelArgs {
    #[command(subcommand)]
    pub command: LabelCommand,
}

#[derive(Debug, Subcommand)]
pub enum LabelCommand {
    /// Remove a board label and its card assignments. Requires board or site administration.
    ///
    /// Wekan v13.65 can disable your account if it denies this request for lack of administrator access.
    Delete(DeleteArgs),
    /// List labels in stored board order.
    List(Target),
    /// Add or reuse a label with the same name and color. Requires board administration.
    Add(AddArgs),
}

#[derive(Debug, Args)]
pub struct Target {
    /// Wekan board ID.
    #[arg(long = "board", value_parser = non_empty)]
    board_id: String,
}

#[derive(Debug, Args)]
pub struct AddArgs {
    #[command(flatten)]
    target: Target,
    /// Label name, sent unchanged; omission creates an empty name.
    #[arg(long)]
    name: Option<String>,
    /// Named Wekan REST palette color; omission defaults to green.
    #[arg(long, value_parser = clap::builder::PossibleValuesParser::new(LABEL_COLORS))]
    color: Option<String>,
}

#[derive(Debug, Args)]
pub struct DeleteArgs {
    #[command(flatten)]
    target: Target,
    #[arg(value_parser = non_empty)]
    label_id: String,
    /// Revision returned by board get.
    #[arg(long)]
    revision: Revision,
    #[command(flatten)]
    confirmation: ConfirmationArgs,
}

pub(super) async fn dispatch(
    command: LabelCommand,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
    confirmation: &dyn ConfirmationProvider,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(factory, store)?;
    let redactor = Redactor::with_secret(context.record().token());
    match command {
        LabelCommand::Delete(args) => {
            let _guard = context.guard_deletion(store, "board label deletion")?;
            let operation = DestructiveOperation::BoardLabelDelete;
            let prompt = ConfirmationRequest::new(
                operation,
                format!(
                    "Only board or site administrators can delete labels. Wekan can disable your account if access is denied. Remove label {} from board {} and its cards?",
                    escape_terminal_text(&args.label_id),
                    escape_terminal_text(&args.target.board_id)
                ),
            );
            if confirm_or_skip(&args.confirmation, confirmation, &prompt)?
                == ConfirmationDecision::Cancelled
            {
                return Ok(CommandSuccess::Cancelled(CancellationSuccess::new(
                    operation,
                )));
            }
            context
                .client()
                .delete_board_label(
                    &args.target.board_id,
                    &args.label_id,
                    &args.revision,
                    context.record().token(),
                )
                .await
                .map_err(|error| {
                    map_client_error_with_not_found(
                        error,
                        &redactor,
                        "board label deletion",
                        "the requested Wekan board or label was not found",
                    )
                })?;
            Ok(CommandSuccess::BoardLabelDeleted(BoardLabelDeleted {
                board_id: args.target.board_id,
                label_id: args.label_id,
                deleted: true,
            }))
        }
        LabelCommand::List(target) => {
            let board = context
                .client()
                .board(&target.board_id, context.record().token())
                .await
                .map_err(|error| {
                    map_client_error_with_not_found(
                        error,
                        &redactor,
                        "board label listing",
                        "the requested Wekan board was not found",
                    )
                })?;
            Ok(CommandSuccess::BoardLabels(BoardLabelCollection {
                board_id: target.board_id,
                labels: board
                    .labels
                    .into_iter()
                    .map(BoardDetailLabel::from)
                    .collect(),
            }))
        }
        LabelCommand::Add(args) => {
            let label_id = context
                .client()
                .add_board_label(
                    &args.target.board_id,
                    &AddBoardLabelRequest {
                        name: args.name,
                        color: args.color,
                    },
                    context.record().token(),
                )
                .await
                .map_err(|error| {
                    map_client_error_with_not_found(
                        error,
                        &redactor,
                        "board label addition",
                        "the requested Wekan board was not found",
                    )
                })?;
            Ok(CommandSuccess::BoardLabelAdded(BoardLabelAdded {
                board_id: args.target.board_id,
                label_id,
            }))
        }
    }
}
