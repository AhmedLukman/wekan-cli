use crate::{
    client::{WekanClientFactory, cards::EffortUpdate},
    command_result::{AssigneeEffortSuccess, CommandSuccess},
    commands::{
        authenticated::AuthenticatedContext, client_error::map_client_error, transfer::identifier,
    },
    credentials::CredentialStore,
    error::AppError,
    redaction::Redactor,
};
use clap::Args;

#[derive(Debug, Args)]
pub struct EffortArgs {
    #[arg(value_parser = identifier)]
    card_id: String,
    #[arg(long = "board", value_parser = identifier)]
    board_id: String,
    #[arg(long = "assignee", value_parser = identifier)]
    assignee_id: String,
    /// Estimated effort for this assignee in the board's configured unit.
    #[arg(long, requires = "remaining", required_unless_present = "clear")]
    estimated: Option<serde_json::Number>,
    /// Remaining effort in the same unit.
    #[arg(long, requires = "estimated", required_unless_present = "clear")]
    remaining: Option<serde_json::Number>,
    /// Remove this assignee's effort values.
    #[arg(long, conflicts_with_all = ["estimated", "remaining"])]
    clear: bool,
}

pub(super) async fn execute(
    args: EffortArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    let update = if args.clear {
        EffortUpdate::Clear { clear: true }
    } else {
        EffortUpdate::Set {
            estimated: args.estimated.expect("required by clap"),
            remaining: args.remaining.expect("required by clap"),
        }
    };
    let context = AuthenticatedContext::load(factory, store)?;
    let token = context.record().token();
    let result = context
        .client()
        .set_assignee_effort(
            &args.board_id,
            &args.card_id,
            &args.assignee_id,
            &update,
            token,
        )
        .await
        .map_err(|error| map_client_error(error, &Redactor::with_secret(token), "card effort"))?;
    Ok(CommandSuccess::AssigneeEffort(AssigneeEffortSuccess {
        card_id: result.card_id,
        user_id: result.user_id,
    }))
}
