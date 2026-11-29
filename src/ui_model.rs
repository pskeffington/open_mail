//! Small synthetic desktop model used while local mail storage is under development.

use open_mail::message_format::{build_text_preview, parse_mime, DecodeError};

pub struct DemoMessage {
    pub sender: &'static str,
    pub subject: &'static str,
    pub received: &'static str,
    pub folder: &'static str,
    pub raw: &'static [u8],
}

impl DemoMessage {
    pub fn preview_text(&self) -> Result<String, DecodeError> {
        let parsed = parse_mime(self.raw).map_err(|_| DecodeError::NoPreviewText)?;
        build_text_preview(&parsed)
    }
}

pub const DEMO_MESSAGES: [DemoMessage; 3] = [
    DemoMessage {
        sender: "Alex Example",
        subject: "Welcome to the sample inbox",
        received: "09:14 AM",
        folder: "Inbox",
        raw: b"From: Alex Example <alex@example.test>\r\nSubject: Welcome to the sample inbox\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nThis synthetic message demonstrates the reader window.\r\n\r\nNo account, mailbox, or network connection is configured.",
    },
    DemoMessage {
        sender: "Pat Example",
        subject: "Project notes",
        received: "Yesterday",
        folder: "Inbox",
        raw: b"From: Pat Example <pat@example.test>\nSubject: Project notes\nContent-Type: text/plain; charset=us-ascii\nContent-Transfer-Encoding: quoted-printable\n\nA second row exercises selection and preview updates.\nIt is decoded by the same bounded text pipeline.\n",
    },
    DemoMessage {
        sender: "Morgan Example",
        subject: "Weekend plans",
        received: "Mon 10:32 AM",
        folder: "Archive",
        raw: b"From: Morgan Example <morgan@example.test>\r\nSubject: Weekend plans\r\nContent-Type: multipart/alternative; boundary=demo\r\n\r\n--demo\r\nContent-Type: text/plain; charset=iso-8859-1\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nA caf=E9 plan for Saturday.\r\n--demo\r\nContent-Type: text/html\r\n\r\n<b>HTML is not rendered.</b>\r\n--demo--\r\n",
    },
];

#[cfg(test)]
mod tests {
    use super::DEMO_MESSAGES;

    #[test]
    fn each_synthetic_folder_has_messages() {
        for folder in ["Inbox", "Archive"] {
            assert!(DEMO_MESSAGES.iter().any(|message| message.folder == folder));
        }
        assert!(DEMO_MESSAGES
            .iter()
            .all(|message| ["Inbox", "Archive"].contains(&message.folder)));
    }

    #[test]
    fn synthetic_messages_use_bounded_inert_preview_pipeline() {
        assert!(DEMO_MESSAGES[0]
            .preview_text()
            .unwrap()
            .contains("synthetic"));
        assert!(DEMO_MESSAGES[1]
            .preview_text()
            .unwrap()
            .contains("bounded text pipeline"));
        assert!(DEMO_MESSAGES[2].preview_text().unwrap().contains("café"));
        assert!(!DEMO_MESSAGES[2].preview_text().unwrap().contains("HTML"));
    }
}
