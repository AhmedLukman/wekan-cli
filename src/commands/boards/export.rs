use crate::commands::exports::{self, DeliveryArgs, LocaleArgs};
use crate::{
    client::{
        WekanClientFactory,
        exports::{ExportFormat, ExportRequest, ExportTarget},
    },
    command_result::CommandSuccess,
    credentials::CredentialStore,
    error::AppError,
};
use clap::Args;

// models/lib/exportFields.js permits card, list and swimlane selectors on these formats.
const SCOPED_EXTERNAL_FORMATS: &[&str] = &[
    "github",
    "gitlab",
    "gitea",
    "forgejo",
    "jira",
    "openproject",
    "deck",
    "kanboard",
    "taiga",
    "asana",
    "zenkit",
    "taskwarrior",
    "markdown",
    "obsidian",
    "orgmode",
    "todotxt",
    "opml",
    "leo",
    "csv",
    "scsv",
    "todoist",
    "meistertask",
    "linear",
    "ticktick",
    "clickup",
    "pivotal",
    "redmine",
    "quire",
    "notion",
    "mslists",
    "azuredevops",
    "tsv",
    "planner",
    "monday",
    "businessmap",
    "teamwork",
    "wrike",
    "mbox",
    "enex",
];

#[derive(Debug, Args)]
pub struct ExportArgs {
    /// Board to export.
    #[arg(value_parser = exports::identifier)]
    pub board_id: String,
    /// Native artifact format; never inferred from the destination extension.
    #[arg(long,value_parser = exports::BOARD_FORMATS)]
    pub format: String,
    /// Native section to include. Repeat to select multiple sections.
    #[arg(long = "field",value_parser = exports::BOARD_FIELDS)]
    pub fields: Vec<String>,
    /// Swimlane scope for native and supported external formats.
    #[arg(long,value_parser = exports::scope_id)]
    pub swimlane: Option<String>,
    /// List scope for native and supported external formats.
    #[arg(long,value_parser = exports::scope_id)]
    pub list: Option<String>,
    /// Card scope for native and supported external formats.
    #[arg(long,value_parser = exports::card_scope_id)]
    pub card: Option<String>,
    /// Checklist scope (JSON, XLSX, PDF, ZIP, ICS).
    #[arg(long,value_parser = exports::scope_id)]
    pub checklist: Option<String>,
    /// Include base64 attachment data in JSON exports.
    #[arg(long,action=clap::ArgAction::Set)]
    pub attachments: Option<bool>,
    /// CSV delimiter; TSV always uses a tab.
    #[arg(long)]
    pub delimiter: Option<String>,
    #[command(flatten)]
    pub locale: LocaleArgs,
    #[command(flatten)]
    pub delivery: DeliveryArgs,
}
impl ExportArgs {
    pub(crate) fn validate(&self) -> Result<(), AppError> {
        self.delivery.file.validate()?;
        let scoped = self.swimlane.is_some()
            || self.list.is_some()
            || self.card.is_some()
            || self.checklist.is_some();
        if scoped
            && !matches!(
                self.format.as_str(),
                "json" | "xlsx" | "pdf" | "zip" | "ics"
            )
        {
            if self.checklist.is_some() {
                return Err(AppError::invalid_input(
                    "checklist scope requires json, xlsx, pdf, zip or ics format",
                ));
            }
            if !SCOPED_EXTERNAL_FORMATS.contains(&self.format.as_str()) {
                return Err(AppError::invalid_input(
                    "this export format does not support scope selectors",
                ));
            }
        }
        if self.attachments.is_some() && self.format != "json" {
            return Err(AppError::invalid_input(
                "--attachments requires json format",
            ));
        }
        if self.delimiter.is_some() && self.format != "csv" {
            return Err(AppError::invalid_input("--delimiter requires csv format"));
        }
        if self.locale.is_set() && !matches!(self.format.as_str(), "xlsx" | "pdf") {
            return Err(AppError::invalid_input(
                "locale options require xlsx or pdf format",
            ));
        }
        if !self.fields.is_empty() && self.format == "ics" {
            return Err(AppError::invalid_input("ics does not support --field"));
        }
        Ok(())
    }
}
pub(crate) async fn execute(
    args: ExportArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    args.validate()?;
    let request = ExportRequest {
        fields: args.fields,
        swimlane_id: args.swimlane,
        list_id: args.list,
        card_id: args.card,
        checklist_id: args.checklist,
        attachments: args.attachments,
        delimiter: args.delimiter,
        language: args.locale.language,
        date_format: args.locale.date_format,
        timezone: args.locale.timezone,
        ..Default::default()
    };
    let format: ExportFormat = args.format.parse().expect("validated export format");
    exports::execute(
        ExportTarget::Board {
            board_id: args.board_id,
        },
        format,
        request,
        args.delivery,
        factory,
        store,
    )
    .await
}
