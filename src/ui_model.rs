//! Small synthetic desktop model used while local mail storage is under development.

use open_mail::message_format::{build_text_preview, parse_mime, DecodeError};

pub struct DemoMessage {
    pub sender: &'static str,
    pub subject: &'static str,
    pub received: &'static str,
    pub folder: &'static str,
    pub raw: &'static [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReaderDirection {
    Previous,
    Next,
}

/// Return the adjacent message in the current synthetic message's folder.
/// The reader never navigates into a different folder or wraps at a boundary.
pub fn adjacent_message_index(current_index: usize, direction: ReaderDirection) -> Option<usize> {
    let current = DEMO_MESSAGES.get(current_index)?;
    let adjacent = match direction {
        ReaderDirection::Previous => DEMO_MESSAGES
            .iter()
            .enumerate()
            .take(current_index)
            .rev()
            .find(|(_, message)| message.folder == current.folder),
        ReaderDirection::Next => DEMO_MESSAGES
            .iter()
            .enumerate()
            .skip(current_index + 1)
            .find(|(_, message)| message.folder == current.folder),
    };
    adjacent.map(|(index, _)| index)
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
    use super::{adjacent_message_index, ReaderDirection, DEMO_MESSAGES};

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

    #[test]
    fn reader_navigation_stays_in_folder_and_stops_at_boundaries() {
        assert_eq!(adjacent_message_index(0, ReaderDirection::Next), Some(1));
        assert_eq!(
            adjacent_message_index(1, ReaderDirection::Previous),
            Some(0)
        );
        assert_eq!(adjacent_message_index(0, ReaderDirection::Previous), None);
        assert_eq!(adjacent_message_index(1, ReaderDirection::Next), None);
        assert_eq!(adjacent_message_index(2, ReaderDirection::Previous), None);
        assert_eq!(adjacent_message_index(2, ReaderDirection::Next), None);
        assert_eq!(
            adjacent_message_index(usize::MAX, ReaderDirection::Next),
            None
        );
    }
}
