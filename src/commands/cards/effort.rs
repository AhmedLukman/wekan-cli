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

const USAGE: &str = "wekan card effort <CARD_ID> --board <BOARD_ID> --assignee <ASSIGNEE_ID> (--estimated <ESTIMATED> --remaining <REMAINING> | --clear)";

#[derive(Debug, Args)]
#[command(override_usage = USAGE)]
pub struct EffortArgs {
    #[arg(value_parser = identifier)]
    card_id: String,
    #[arg(long = "board", value_parser = identifier)]
    board_id: String,
    #[arg(long = "assignee", value_parser = identifier)]
    assignee_id: String,
    /// Estimated effort for this assignee in the board's configured unit.
    #[arg(long, requires = "remaining")]
    estimated: Option<serde_json::Number>,
    /// Remaining effort in the same unit.
    #[arg(long, requires = "estimated")]
    remaining: Option<serde_json::Number>,
    /// Remove this assignee's effort values.
    #[arg(long, conflicts_with_all = ["estimated", "remaining"])]
    clear: bool,
}

impl EffortArgs {
    pub(crate) fn validate(&self) -> Result<(), AppError> {
        if !self.clear && (self.estimated.is_none() || self.remaining.is_none()) {
            return Err(AppError::invalid_input(format!(
                "Supply --estimated and --remaining together, or use --clear alone.\n\nUsage: {USAGE}"
            )));
        }
        Ok(())
    }
}

pub(super) async fn execute(
    args: EffortArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    args.validate()?;
    let update = if args.clear {
        EffortUpdate::Clear { clear: true }
    } else {
        EffortUpdate::Set {
            estimated: args.estimated.expect("validated effort"),
            remaining: args.remaining.expect("validated effort"),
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
