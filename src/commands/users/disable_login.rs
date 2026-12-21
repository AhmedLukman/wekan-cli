use clap::Args;

use crate::{
    client::{UserAction, UserActionResult, WekanClientFactory},
    command_result::{
        CancellationSuccess, CommandSuccess, DestructiveOperation, UserLoginAction,
        UserLoginChangeSuccess,
    },
    commands::authenticated::AuthenticatedContext,
    credentials::CredentialStore,
    error::{AppError, ErrorCode},
    exit_code::StableExitCode,
    input::{
        ConfirmationArgs, ConfirmationDecision, ConfirmationProvider, ConfirmationRequest,
        confirm_or_skip,
    },
    redaction::Redactor,
};

use super::{non_empty, user_detail};
use crate::commands::client_error::map_client_error_with_not_found;

#[derive(Debug, Args)]
#[command(after_help = "If you select your own account, Wekan v13.65 leaves your login unchanged.")]
pub struct DisableLoginArgs {
    /// Wekan user ID whose login will be disabled.
    #[arg(value_parser = non_empty)]
    pub user_id: String,

    #[command(flatten)]
    pub confirmation: ConfirmationArgs,
}

pub(super) async fn execute(
    args: DisableLoginArgs,
    client_factory: &WekanClientFactory,
    credential_store: &dyn CredentialStore,
    confirmation: &dyn ConfirmationProvider,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(client_factory, credential_store)?;
    let request = ConfirmationRequest::new(
        DestructiveOperation::UserDisableLogin,
        if args.user_id == context.record().user_id() {
            "Send a disable-login request for your own account? Wekan will leave your login unchanged.".to_owned()
        } else {
            format!(
                "Disable login and clear all sessions for Wekan user `{}`?",
                args.user_id
            )
        },
    );
    if confirm_or_skip(&args.confirmation, confirmation, &request)?
        == ConfirmationDecision::Cancelled
    {
        return Ok(CommandSuccess::Cancelled(CancellationSuccess::new(
            DestructiveOperation::UserDisableLogin,
        )));
    }

    let redactor = Redactor::with_secret(context.record().token());
    let result = context
        .client()
        .user_action(
            &args.user_id,
            UserAction::DisableLogin,
            context.record().token(),
        )
        .await
        .map_err(|error| {
            map_client_error_with_not_found(error, &redactor, "disable-login", "user not found")
        })?;
    let UserActionResult::LoginChanged(user) = result else {
        return Err(AppError::new(
            ErrorCode::ProtocolError,
            "Wekan returned the wrong response shape for the login action",
            StableExitCode::Server,
        ));
    };
    Ok(CommandSuccess::UserLoginChanged(UserLoginChangeSuccess {
        action: UserLoginAction::Disabled,
        user: user_detail(*user),
    }))
}
