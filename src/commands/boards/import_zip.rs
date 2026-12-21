use crate::{
    client::{
        WekanClientFactory,
        boards::import::{NewBoardZipImportTarget, ZipImportTarget},
    },
    command_result::{BoardImportSuccess, CommandSuccess, ZipImportSuccess},
    commands::{
        authenticated::AuthenticatedContext,
        client_error::map_client_error_with_not_found,
        exports,
        imports::{self, ImportInput},
    },
    credentials::CredentialStore,
    error::AppError,
    redaction::Redactor,
};
use clap::Args;

const USAGE: &str = "wekan board import-zip <FILE> (--board <BOARD_ID> [--swimlane <SWIMLANE>] [--list <LIST>] [--card <CARD>] [--checklist <CHECKLIST>] | --new-board [--members-mode <MEMBERS_MODE>]) [OPTIONS]";

#[derive(Debug, Args)]
#[command(group(clap::ArgGroup::new("scope")
    .args(["swimlane", "list", "card", "checklist"]).multiple(true).requires("board_id")
    .conflicts_with_all(["new_board", "members_mode"])))]
#[command(override_usage = USAGE)]
pub struct ImportZipArgs {
    #[command(flatten)]
    pub input: ImportInput,
    /// Existing destination board.
    #[arg(long = "board", value_parser = exports::identifier)]
    pub board_id: Option<String>,
    /// Create a new board from the archive.
    #[arg(long, conflicts_with = "board_id")]
    pub new_board: bool,
    /// Native imported-member handling for a new board.
    #[arg(long, value_parser = ["map", "placeholder", "me"], requires = "new_board", conflicts_with = "board_id")]
    pub members_mode: Option<String>,
    /// Native section selection. Repeat for multiple sections.
    #[arg(long = "field", value_parser = exports::BOARD_FIELDS)]
    pub fields: Vec<String>,
    #[arg(long, value_parser = exports::scope_id)]
    pub swimlane: Option<String>,
    #[arg(long, value_parser = exports::scope_id)]
    pub list: Option<String>,
    /// Destination card ID, including synchronized and replacement card IDs.
    #[arg(long, value_parser = exports::card_scope_id)]
    pub card: Option<String>,
    /// Sent to Wekan, but ignored by its v13.65 importer.
    #[arg(long, value_parser = exports::scope_id)]
    pub checklist: Option<String>,
    /// Send the stored token as authToken instead of Bearer authentication.
    #[arg(long)]
    pub auth_token_query: bool,
}

impl ImportZipArgs {
    pub(crate) fn validate(&self) -> Result<(), AppError> {
        if self.board_id.is_none() && !self.new_board {
            return Err(AppError::invalid_input(format!(
                "Supply --board <BOARD_ID> or --new-board.\n\nUsage: {USAGE}"
            )));
        }
        Ok(())
    }
}

pub(crate) async fn execute(
    args: ImportZipArgs,
    factory: &WekanClientFactory,
    store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    args.validate()?;
    let context = AuthenticatedContext::load(factory, store)?;
    let input = imports::acquire_zip(&args.input.file).await?;
    if args.new_board {
        let response = context
            .client()
            .import_zip_new_board(
                &NewBoardZipImportTarget {
                    fields: args.fields,
                    members_mode: args.members_mode,
                },
                input.reader,
                input.length,
                context.record().token(),
                args.auth_token_query,
                args.input.timeout,
            )
            .await
            .map_err(|error| {
                map_client_error_with_not_found(
                    error,
                    &Redactor::with_secret(context.record().token()),
                    "ZIP new-board import",
                    "the import target was not found",
                )
            })?;
        return Ok(CommandSuccess::BoardImported(BoardImportSuccess {
            board_id: response.board_id,
            source: "wekan-zip".into(),
        }));
    }
    let target = ZipImportTarget {
        board_id: args.board_id.expect("validated destination board"),
        fields: args.fields,
        swimlane_id: args.swimlane,
        list_id: args.list,
        card_id: args.card,
        checklist_id: args.checklist,
    };
    let response = context
        .client()
        .import_zip(
            &target,
            input.reader,
            input.length,
            context.record().token(),
            args.auth_token_query,
            args.input.timeout,
        )
        .await
        .map_err(|error| {
            map_client_error_with_not_found(
                error,
                &Redactor::with_secret(context.record().token()),
                "ZIP import",
                "the destination board was not found",
            )
        })?;
    Ok(CommandSuccess::ZipImported(ZipImportSuccess {
        board_id: target.board_id,
        swimlane_id: target.swimlane_id,
        list_id: target.list_id,
        card_id: target.card_id,
        checklist_id: target.checklist_id,
        counts: response.counts,
    }))
}
