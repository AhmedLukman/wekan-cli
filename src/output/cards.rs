use std::fmt::Write;

use super::formatting::{
    escape_terminal_controls, push_terminal_text, render_named_value_complete, render_object,
};
use crate::command_result::{
    CardArchiveSuccess, CardCollectionSuccess, CardCreateSuccess, CardCustomFieldQuerySuccess,
    CardCustomFieldSetSuccess, CardDeleteSuccess, CardDetail, CardRestoreSuccess,
    CardUpdateSuccess, MissingCardField,
};

pub(super) fn render_missing_fields(fields: &[MissingCardField]) -> String {
    fields
        .iter()
        .map(|field| {
            let id = escape_terminal_controls(&field.id);
            match &field.name {
                Some(name) => format!("Missing field: {id} ({})", escape_terminal_controls(name)),
                None => format!("Missing field: {id}"),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn render_batch(batch: &crate::command_result::CardBatchResult) -> String {
    use crate::command_result::CardBatchResult;
    match batch {
        CardBatchResult::CardBulkUpdate(data) => {
            let updated = data.results.iter().filter(|item| item.updated).count();
            format!(
                "Bulk card update: {updated} updated, {} failed.\n{}",
                data.results.len() - updated,
                render_object(data)
            )
        }
        CardBatchResult::CardBulkCreate(data) => format!(
            "Bulk card creation: {} created, {} failed.\n{}",
            data.results
                .iter()
                .filter(|item| item.card_id.is_some())
                .count(),
            data.results
                .iter()
                .filter(|item| item.error.is_some())
                .count(),
            render_object(data)
        ),
        CardBatchResult::CardBulkDelete(data) => format!(
            "Bulk card deletion: {} deleted, {} not found.\n{}",
            data.deleted.len(),
            data.not_found.len(),
            render_object(data)
        ),
        CardBatchResult::CardBulkLabels(data) => format!(
            "Bulk card labels: {} updated, {} not found.\n{}",
            data.updated.len(),
            data.not_found.len(),
            render_object(data)
        ),
    }
}

// The three projections have different fields. Keep the same layout and show
// each projection's own details without requiring a terminal-wide table.
fn card_rows<T: serde::Serialize>(cards: &[T]) -> String {
    let mut output = String::new();
    for card in cards {
        let value = serde_json::to_value(card).expect("card summaries are serializable");
        let fields = value.as_object().expect("card summaries are objects");
        if !output.is_empty() {
            output.push('\n');
        }
        push_terminal_text(
            &mut output,
            value["card_id"].as_str().expect("string card ID"),
        );
        output.push_str("  ");
        push_terminal_text(&mut output, value["title"].as_str().unwrap_or("(untitled)"));
        for (name, value) in fields {
            if matches!(name.as_str(), "card_id" | "title")
                || value.is_null()
                || value.as_array().is_some_and(Vec::is_empty)
            {
                continue;
            }
            output.push_str("\n  ");
            output.extend(name.chars().map(|c| if c == '_' { ' ' } else { c }));
            output.push_str(": ");
            match value {
                serde_json::Value::String(s) => push_terminal_text(&mut output, s),
                serde_json::Value::Number(n) => write!(output, "{n}").expect("writing to a string"),
                other => push_terminal_text(&mut output, &other.to_string()),
            }
        }
    }
    output
}

pub(super) fn render_board_cards(
    data: &crate::command_result::BoardCardCollectionSuccess,
) -> String {
    let mut output = if data.cards.is_empty() {
        "No cards found.".to_owned()
    } else {
        card_rows(&data.cards)
    };
    if !data.removed_ids.is_empty() {
        output.push_str(&format!(
            "\nRemoved card IDs: {}",
            escape_terminal_controls(&data.removed_ids.join(", "))
        ));
    }
    output
}

pub(super) fn render_card_collection(data: &CardCollectionSuccess) -> String {
    if data.cards.is_empty() {
        return format!(
            "No cards found in list {} on board {}.",
            escape_terminal_controls(&data.list_id),
            escape_terminal_controls(&data.board_id)
        );
    }
    card_rows(&data.cards)
}

pub(super) fn render_card_count(data: &crate::command_result::CardCountSuccess) -> String {
    let noun = if data.count == 1 { "card" } else { "cards" };
    let scope = data
        .list_id
        .as_ref()
        .map(|id| format!(" in list {}", escape_terminal_controls(id)))
        .unwrap_or_default();
    format!(
        "{} active {noun}{scope} on board {}.",
        data.count,
        escape_terminal_controls(&data.board_id)
    )
}

pub(super) fn render_swimlane_cards(
    data: &crate::command_result::SwimlaneCardCollectionSuccess,
) -> String {
    if data.cards.is_empty() {
        return format!(
            "No cards found in swimlane {} on board {}.",
            escape_terminal_controls(&data.swimlane_id),
            escape_terminal_controls(&data.board_id)
        );
    }
    card_rows(&data.cards)
}

pub(super) fn render_card_detail<E: serde::Serialize>(data: &CardDetail<E>) -> String {
    let value = serde_json::to_value(data).expect("card documents are always serializable");
    let serde_json::Value::Object(mut fields) = value else {
        unreachable!("card documents serialize as objects")
    };
    fields.remove("card_id");

    let mut lines = vec![format!(
        "Card ID: {}",
        escape_terminal_controls(&data.card_id)
    )];
    for (name, value) in fields {
        render_named_value_complete(&mut lines, 0, &name, &value);
    }
    lines.join("\n")
}

pub(super) fn render_card_created(data: &CardCreateSuccess) -> String {
    format!(
        "Created card {} in list {} on board {}.",
        escape_terminal_controls(&data.card_id),
        escape_terminal_controls(&data.list_id),
        escape_terminal_controls(&data.board_id)
    )
}

pub(super) fn render_card_updated(data: &CardUpdateSuccess) -> String {
    let fields = data
        .submitted_fields
        .iter()
        .map(|field| {
            serde_json::to_value(field)
                .expect("submitted card fields are always serializable")
                .as_str()
                .expect("submitted card fields serialize as strings")
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Card update request accepted for {} using source list {} on board {}; submitted fields: {}.",
        escape_terminal_controls(&data.card_id),
        escape_terminal_controls(&data.list_id),
        escape_terminal_controls(&data.board_id),
        escape_terminal_controls(&fields)
    )
}

pub(super) fn render_card_deleted(data: &CardDeleteSuccess) -> String {
    format!(
        "Deleted card {} from list {} on board {}.",
        escape_terminal_controls(&data.card_id),
        escape_terminal_controls(&data.list_id),
        escape_terminal_controls(&data.board_id)
    )
}

pub(super) fn render_card_archived(data: &CardArchiveSuccess) -> String {
    format!(
        "Archived card {} in list {} on board {} at {}.",
        escape_terminal_controls(&data.card_id),
        escape_terminal_controls(&data.list_id),
        escape_terminal_controls(&data.board_id),
        escape_terminal_controls(&data.archived_at)
    )
}

pub(super) fn render_card_restored(data: &CardRestoreSuccess) -> String {
    format!(
        "Restored card {} in list {} on board {}.",
        escape_terminal_controls(&data.card_id),
        escape_terminal_controls(&data.list_id),
        escape_terminal_controls(&data.board_id)
    )
}

pub(super) fn render_card_custom_field_set(data: &CardCustomFieldSetSuccess) -> String {
    let serde_json::Value::Object(fields) =
        serde_json::to_value(data).expect("card custom-field results serialize as objects")
    else {
        unreachable!()
    };
    let mut lines = Vec::new();
    for (name, value) in fields {
        render_named_value_complete(&mut lines, 0, &name, &value);
    }
    lines.join("\n")
}
pub(super) fn render_card_custom_field_query(data: &CardCustomFieldQuerySuccess) -> String {
    if data.cards.is_empty() {
        return format!(
            "No matching cards found on board {}.",
            escape_terminal_controls(&data.board_id)
        );
    }
    data.cards
        .iter()
        .map(render_card_detail)
        .collect::<Vec<_>>()
        .join("\n\n")
}
