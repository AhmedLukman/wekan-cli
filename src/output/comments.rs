use super::formatting::{escape_terminal_controls, push_terminal_text, render_named_value};
use crate::command_result::{
    CommentCollectionSuccess, CommentCreateSuccess, CommentDeleteSuccess, CommentDetail,
};

pub(super) fn render_board_comments(data: &crate::command_result::BoardComments) -> String {
    if data.comments.is_empty() {
        return format!(
            "No comments found on board {}.",
            escape_terminal_controls(&data.board_id)
        );
    }
    let mut output = "ID  TEXT  AUTHOR  CARD  PARENT  CREATED  MODIFIED".to_owned();
    for comment in &data.comments {
        output.push('\n');
        push_terminal_text(&mut output, &comment.comment_id);
        for field in [
            comment.text.as_str(),
            comment.author_id.as_str(),
            comment.card_id.as_str(),
            comment.parent_id.as_str(),
            comment.created_at.as_deref().unwrap_or(""),
            comment.modified_at.as_deref().unwrap_or(""),
        ] {
            output.push_str("  ");
            push_terminal_text(&mut output, field);
        }
        output.truncate(output.trim_end().len());
    }
    output
}

pub(super) fn render_comment_collection(data: &CommentCollectionSuccess) -> String {
    if data.comments.is_empty() {
        return format!(
            "No comments found on card {} on board {}.",
            escape_terminal_controls(&data.card_id),
            escape_terminal_controls(&data.board_id)
        );
    }
    let mut output = "ID  TEXT  AUTHOR".to_owned();
    for comment in &data.comments {
        output.push('\n');
        push_terminal_text(&mut output, &comment.comment_id);
        output.push_str("  ");
        push_terminal_text(&mut output, &comment.text);
        output.push_str("  ");
        push_terminal_text(&mut output, &comment.author_id);
    }
    output
}

pub(super) fn render_comment_detail(data: &CommentDetail) -> String {
    let value = serde_json::to_value(data).expect("comment documents are always serializable");
    let serde_json::Value::Object(mut fields) = value else {
        unreachable!("comment documents serialize as objects")
    };
    fields.remove("comment_id");
    fields.remove("text");

    let mut lines = vec![
        format!("Comment ID: {}", escape_terminal_controls(&data.comment_id)),
        format!("Text: {}", escape_terminal_controls(&data.text)),
    ];
    for (name, value) in fields {
        if !value.is_null() {
            render_named_value(&mut lines, 0, &name, &value);
        }
    }
    lines.join("\n")
}

pub(super) fn render_comment_created(data: &CommentCreateSuccess) -> String {
    format!(
        "Created comment {} on card {} on board {}.",
        escape_terminal_controls(&data.comment_id),
        escape_terminal_controls(&data.card_id),
        escape_terminal_controls(&data.board_id)
    )
}

pub(super) fn render_comment_deleted(data: &CommentDeleteSuccess) -> String {
    format!(
        "Permanently deleted comment {} from card {} on board {}.",
        escape_terminal_controls(&data.comment_id),
        escape_terminal_controls(&data.card_id),
        escape_terminal_controls(&data.board_id)
    )
}
