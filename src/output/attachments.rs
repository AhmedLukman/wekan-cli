use crate::command_result::AttachmentCollectionSuccess;

pub(super) fn list(data: &AttachmentCollectionSuccess) -> String {
    let mut lines = vec![format!("{} attachment(s)", data.count)];
    for attachment in &data.attachments {
        lines.push(format!(
            "{}  {}  {} bytes",
            super::formatting::escape_terminal_controls(&attachment.attachment_id),
            super::formatting::escape_terminal_controls(&attachment.file_name),
            attachment.file_size
        ));
    }
    lines.join("\n")
}

pub(super) fn detail<T: serde::Serialize>(data: &T) -> String {
    serde_json::to_string_pretty(data).expect("typed attachment output serializes")
}
