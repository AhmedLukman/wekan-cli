use clap::{ArgGroup, Args};

use crate::{
    client::WekanClientFactory,
    command_result::{
        BoardCardCollectionSuccess, CardCollectionSuccess, CardSummary, CommandSuccess,
        SwimlaneCardCollectionSuccess, SwimlaneCardSummary,
    },
    commands::{
        authenticated::AuthenticatedContext, client_error::map_client_error_with_not_found,
        transfer::identifier,
    },
    credentials::CredentialStore,
    error::AppError,
    redaction::Redactor,
};

#[derive(Debug, Args)]
#[command(
    after_help = "Omit both selectors for board-wide cards. Use --modified-since to include removed IDs.\n\nExamples:\n  wekan card list --board board-id --list list-id\n  wekan card list --board board-id --swimlane swimlane-id"
)]
#[command(group(ArgGroup::new("scope").args(["list_id", "swimlane_id"])))]
pub struct ListArgs {
    /// Board-wide changes since this ISO timestamp, including removed IDs.
    #[arg(long, conflicts_with_all=["list_id","swimlane_id"])]
    modified_since: Option<String>,
    /// Wekan board ID.
    #[arg(long = "board", value_parser = identifier, help_heading = "Target")]
    pub board_id: String,

    /// Wekan list ID.
    #[arg(long = "list", value_parser = identifier, help_heading = "Target")]
    pub list_id: Option<String>,

    /// Swimlane selector, mutually exclusive with --list.
    #[arg(long = "swimlane", value_parser = identifier, help_heading = "Target")]
    pub swimlane_id: Option<String>,
}

pub(super) async fn execute(
    args: ListArgs,
    client_factory: &WekanClientFactory,
    credential_store: &dyn CredentialStore,
) -> Result<CommandSuccess, AppError> {
    let context = AuthenticatedContext::load(client_factory, credential_store)?;
    let redactor = Redactor::with_secret(context.record().token());
    if let Some(swimlane_id) = args.swimlane_id {
        let cards = context
            .client()
            .swimlane_cards(&args.board_id, &swimlane_id, context.record().token())
            .await
            .map_err(|e| {
                map_client_error_with_not_found(
                    e,
                    &redactor,
                    "swimlane card collection",
                    "The requested board was not found.",
                )
            })?;
        return Ok(CommandSuccess::SwimlaneCards(
            SwimlaneCardCollectionSuccess {
                board_id: args.board_id,
                swimlane_id,
                cards: cards
                    .into_iter()
                    .map(|card| SwimlaneCardSummary {
                        comments_count: card.comments_count,
                        last_comment_at: card.last_comment_at,
                        checklist_items_total: card.checklist_items_total,
                        checklist_items_finished: card.checklist_items_finished,
                        attachments_count: card.attachments_count,
                        board_id: card.board_id,
                        modified_at: card.modified_at,
                        date_last_activity: card.date_last_activity,
                        label_ids: card.label_ids,
                        members: card.members,
                        custom_fields: card.custom_fields,
                        assignee_effort: card.assignee_effort.map(Into::into),
                        card_id: card.card_id,
                        title: card.title,
                        description: card.description,
                        list_id: card.list_id,
                        received_at: card.received_at,
                        start_at: card.start_at,
                        due_at: card.due_at,
                        end_at: card.end_at,
                        assignees: card.assignees,
                        sort: card.sort,
                    })
                    .collect(),
            },
        ));
    }
    let Some(list_id) = args.list_id else {
        let result = context
            .client()
            .board_cards(
                &args.board_id,
                args.modified_since.as_deref(),
                context.record().token(),
            )
            .await
            .map_err(|error| {
                map_client_error_with_not_found(
                    error,
                    &redactor,
                    "board cards",
                    "The requested board was not found.",
                )
            })?;
        return Ok(CommandSuccess::BoardCards(BoardCardCollectionSuccess {
            cards: result.cards.into_iter().map(Into::into).collect(),
            removed_ids: result.removed_ids,
        }));
    };
    let cards = context
        .client()
        .board_list_cards(&args.board_id, &list_id, context.record().token())
        .await
        .map_err(|error| {
            map_client_error_with_not_found(
                error,
                &redactor,
                "board list card collection",
                "The requested board was not found.",
            )
        })?;
    Ok(CommandSuccess::CardCollection(CardCollectionSuccess {
        board_id: args.board_id,
        list_id,
        cards: cards
            .into_iter()
            .map(|card| CardSummary {
                comments_count: card.comments_count,
                last_comment_at: card.last_comment_at,
                checklist_items_total: card.checklist_items_total,
                checklist_items_finished: card.checklist_items_finished,
                attachments_count: card.attachments_count,
                board_id: card.board_id,
                modified_at: card.modified_at,
                date_last_activity: card.date_last_activity,
                label_ids: card.label_ids,
                members: card.members,
                custom_fields: card.custom_fields,
                assignee_effort: card.assignee_effort.map(Into::into),
                card_id: card.card_id,
                title: card.title,
                description: card.description,
                swimlane_id: card.swimlane_id,
                received_at: card.received_at,
                start_at: card.start_at,
                due_at: card.due_at,
                end_at: card.end_at,
                assignees: card.assignees,
                sort: card.sort,
            })
            .collect(),
    }))
}
