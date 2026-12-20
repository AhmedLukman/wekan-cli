use crate::{
    client::{WekanClientFactory, integrations::UpdateIntegrationRequest},
    command_result::{
        CommandSuccess, IntegrationSubmittedField as Field, IntegrationUpdateSuccess,
    },
    commands::authenticated::AuthenticatedContext,
    credentials::{CredentialStore, SecretInputProvider, read_nonempty_secret},
    error::AppError,
    redaction::Redactor,
};
use clap::Args;
use secrecy::SecretString;

#[derive(Debug, Args)]
#[command(
    after_help = "Activity flags replace the complete subscription array. Empty updates send {}. An omitted filter or secret is left unchanged."
)]
pub struct UpdateArgs {
    #[command(flatten)]
    webhook: super::WebhookOptions,
    /// Remove the webhook signing secret.
    #[arg(long, conflicts_with = "signing_secret_stdin")]
    clear_signing_secret: bool,
    /// Deliver every subscribed activity without filtering changed fields.
    #[arg(long, conflicts_with = "changed_fields")]
    clear_changed_fields: bool,
    #[command(flatten)]
    target: super::Target,
    /// Explicit enabled state: true or false.
    #[arg(long)]
    enabled: Option<bool>,
    /// New title, sent unchanged; an empty string clears it.
    #[arg(long)]
    title: Option<String>,
    /// New webhook URL, sent unchanged for Wekan to validate.
    #[arg(long)]
    url: Option<String>,
    /// Read a token from UTF-8 stdin, removing one final LF or CRLF.
    #[arg(long, conflicts_with_all = ["clear_token","signing_secret_stdin"])]
    token_stdin: bool,
    /// Send an empty token string to clear the optional token.
    #[arg(long)]
    clear_token: bool,
    /// Replace subscriptions; repeat for each activity, including all.
    #[arg(long = "activity", conflicts_with = "clear_activities")]
    activities: Vec<String>,
    /// Replace the subscription array with an empty array.
    #[arg(long)]
    clear_activities: bool,
    /// Webhook delivery overrides as a native JSON object, for example {"webhook":{"schedule":"daily","dailyTime":"08:00"}}.
    #[arg(
        long,
        value_name = "JSON",
        conflicts_with = "clear_notification_delivery"
    )]
    notification_delivery: Option<String>,
    /// Inherit the board and administrator webhook delivery defaults.
    #[arg(long)]
    clear_notification_delivery: bool,
}

pub(super) async fn execute(
    args: UpdateArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
    secrets: &dyn SecretInputProvider,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(factory, store)?;
    let token = if args.token_stdin {
        Some(read_nonempty_secret(
            secrets,
            "token stdin must not be empty; no request was sent",
        )?)
    } else if args.clear_token {
        Some(SecretString::from(String::new()))
    } else {
        None
    };
    let request = UpdateIntegrationRequest {
        signing_secret: if args.clear_signing_secret {
            Some(SecretString::from(String::new()))
        } else {
            args.webhook.signing_secret(secrets)?
        },
        changed_fields: args.webhook.filters(args.clear_changed_fields),
        enabled: args.enabled,
        title: args.title,
        url: args.url,
        token,
        activities: if args.clear_activities {
            Some(Vec::new())
        } else if args.activities.is_empty() {
            None
        } else {
            Some(args.activities)
        },
        notification_delivery: if args.clear_notification_delivery {
            Some(None)
        } else {
            args.notification_delivery.as_deref().map(|text| serde_json::from_str(text).map(Some)
                .map_err(|_| AppError::invalid_input("notification delivery must be an object containing only typed webhook settings; no request was sent"))).transpose()?
        },
    };
    let mut fields = Vec::new();
    for (present, field) in [
        (request.enabled.is_some(), Field::Enabled),
        (request.title.is_some(), Field::Title),
        (request.url.is_some(), Field::Url),
        (request.token.is_some(), Field::Token),
        (request.signing_secret.is_some(), Field::SigningSecret),
        (request.changed_fields.is_some(), Field::ChangedFields),
        (request.activities.is_some(), Field::Activities),
        (
            request.notification_delivery.is_some(),
            Field::NotificationDelivery,
        ),
    ] {
        if present {
            fields.push(field);
        }
    }
    let mut redactor = Redactor::with_secret(context.record().token());
    if let Some(secret) = &request.signing_secret {
        redactor = redactor.and_secret(secret);
    }
    if let Some(token) = &request.token {
        redactor = redactor.and_secret(token);
    }
    let response = context
        .client()
        .update_integration(
            &args.target.board_id,
            &args.target.integration_id,
            &request,
            context.record().token(),
        )
        .await
        .map_err(|e| super::map_target_error(e, &redactor, "integration update"))?;
    Ok(CommandSuccess::IntegrationUpdated(
        IntegrationUpdateSuccess {
            board_id: args.target.board_id,
            integration_id: response.integration_id,
            submitted_fields: fields,
        },
    ))
}
