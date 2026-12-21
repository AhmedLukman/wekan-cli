use crate::command_result::AttachmentCollectionSuccess;

pub(super) fn list(data: &AttachmentCollectionSuccess) -> String {
    if data.count == 0 {
        return "No attachments found.".to_owned();
    }
    let noun = if data.count == 1 {
        "attachment"
    } else {
        "attachments"
    };
    let mut lines = vec![format!("{} {noun}", data.count)];
    for attachment in &data.attachments {
        lines.push(format!(
            "{}  {}  {} {}",
            super::formatting::escape_terminal_controls(&attachment.attachment_id),
            super::formatting::escape_terminal_controls(&attachment.file_name),
            attachment.file_size,
            if attachment.file_size == 1 {
                "byte"
            } else {
                "bytes"
            }
        ));
    }
    lines.join("\n")
}

pub(super) fn detail<T: serde::Serialize>(data: &T) -> String {
    serde_json::to_string_pretty(data).expect("typed attachment output serializes")
}
