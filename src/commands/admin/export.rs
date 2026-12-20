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

const ADMIN_DATASETS: [&str; 62] = [
    "problems-speed",
    "problems-tests",
    "problems-cpu",
    "problems-ram",
    "problems-disk",
    "problems-database",
    "problems-integrity",
    "problems-mail",
    "problems-api",
    "security-events",
    "speed-events",
    "tests-events",
    "cpu-events",
    "ram-events",
    "disk-events",
    "database-events",
    "integrity-events",
    "mail-events",
    "cpu-current",
    "ram-current",
    "disk-current",
    "file-status-audit",
    "instrumentation",
    "password-length",
    "api-usage-details",
    "api-usage",
    "backup-runs",
    "login-refusals",
    "data-health",
    "data-health-board-no-admin",
    "data-health-card-duplicate-number",
    "data-health-orphan-records",
    "data-health-broken-references",
    "data-health-card-placement",
    "data-health-board-membership",
    "data-health-custom-fields",
    "data-health-board-structure",
    "data-health-duplicate-email",
    "offices",
    "impersonation",
    "webhooks",
    "cards",
    "files",
    "rules",
    "broken-cards",
    "recovery-events",
    "sync-run-reports",
    "activity-notification-recovery",
    "email-recovery",
    "interrupted-imports",
    "stuck-list-sync",
    "sync-rule-email-attempts",
    "sync-rule-email-legacy",
    "people",
    "boards",
    "board-roles",
    "security",
    "problems-summary",
    "compliance",
    "history-integrity",
    "data-access",
    "audit",
];

#[derive(Debug, Args)]
pub struct ExportArgs {
    /// Report name without the .csv extension.
    #[arg(value_parser = ADMIN_DATASETS)]
    dataset: String,
    #[command(flatten)]
    pub delivery: PrivateDelivery,
}

pub(super) async fn execute(
    args: ExportArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    exports::execute(
        ExportTarget::Admin {
            dataset: args.dataset,
        },
        ExportFormat::Csv,
        ExportRequest::default(),
        args.delivery.into(),
        factory,
        store,
    )
    .await
}
