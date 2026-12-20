use crate::{
    client::{
        WekanClientFactory,
        exports::{ExportFormat, ExportRequest, ExportTarget},
    },
    command_result::CommandSuccess,
    commands::exports::{self, PrivateDelivery},
    credentials::CredentialStore,
    error::AppError,
};
use clap::Args;

#[derive(Debug, Args)]
pub struct ExportArgs {
    /// Export another user's data as a site administrator.
    #[arg(long, value_parser = exports::identifier)]
    user_id: Option<String>,
    #[command(flatten)]
    pub delivery: PrivateDelivery,
}

pub(super) async fn execute(
    args: ExportArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    exports::execute(
        ExportTarget::Personal,
        ExportFormat::Zip,
        ExportRequest {
            user_id: args.user_id,
            ..Default::default()
        },
        args.delivery.into(),
        factory,
        store,
    )
    .await
}
