use clap::Args;

use crate::{
    client::{ListDocument, WekanClientFactory},
    command_result::{CommandSuccess, ListDetail, ListWipLimitDetail},
    commands::{
        authenticated::AuthenticatedContext, client_error::map_client_error_with_not_found,
    },
    credentials::CredentialStore,
    error::AppError,
    redaction::Redactor,
};

use super::non_empty;

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  wekan list get list-id --board board-id")]
pub struct GetArgs {
    /// Wekan board ID.
    #[arg(long = "board", value_parser = non_empty, help_heading = "Target")]
    pub board_id: String,

    /// Wekan list ID.
    #[arg(value_parser = non_empty, help_heading = "Target")]
    pub list_id: String,
}

pub(super) async fn execute(
    args: GetArgs,
    client_factory: &WekanClientFactory,
    credential_store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(client_factory, credential_store)?;
    let redactor = Redactor::with_secret(context.record().token());
    let list = context
        .client()
        .list(&args.board_id, &args.list_id, context.record().token())
        .await
        .map_err(|error| {
            map_client_error_with_not_found(
                error,
                &redactor,
                "list lookup",
                "the requested Wekan list was not found on that board",
            )
        })?;
    Ok(CommandSuccess::ListShown(list_detail(list)))
}

fn list_detail(list: ListDocument) -> ListDetail {
    ListDetail {
        revision: list.revision,
        entry_requirements: list.entry_requirements,
        import_sync_status: list.import_sync_status.map(Into::into),
        policy: list.policy,
        split: list.split,
        scrum: list.scrum,
        role_exceptions: list.role_exceptions,
        sync_source: list.sync_source,
        scrum_revision: list.scrum_revision,
        cards_use_list_color: list.cards_use_list_color,
        linked_board_id: list.linked_board_id,
        linked_list_id: list.linked_list_id,
        sync_revision: list.sync_revision,
        sync_credential_generation: list.sync_credential_generation,
        sync_credential_fence: list.sync_credential_fence,
        sync_write_back_error: list.sync_write_back_error,
        sync_credential_incarnation: list.sync_credential_incarnation,
        list_id: list.list_id,
        title: list.title,
        watchers: list.watchers,
        starred: list.starred,
        archived: list.archived,
        archived_at: list.archived_at,
        deleted_at: list.deleted_at,
        deleted_by: list.deleted_by,
        delete_batch_id: list.delete_batch_id,
        board_id: list.board_id,
        swimlane_id: list.swimlane_id,
        created_at: list.created_at,
        sort: list.sort,
        updated_at: list.updated_at,
        modified_at: list.modified_at,
        position_updated_at: list.position_updated_at,
        wip_limit: list.wip_limit.map(|limit| ListWipLimitDetail {
            value: limit.value,
            enabled: limit.enabled,
            soft: limit.soft,
        }),
        color: list.color,
        list_type: list.list_type,
        width: list.width,
    }
}
