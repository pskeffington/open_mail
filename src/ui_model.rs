//! Small synthetic desktop model used while local mail storage is under development.

pub struct DemoMessage {
    pub sender: &'static str,
    pub subject: &'static str,
    pub received: &'static str,
    pub folder: &'static str,
    pub preview: &'static str,
    pub body: &'static str,
}

pub const DEMO_MESSAGES: [DemoMessage; 3] = [
    DemoMessage {
        sender: "Alex Example",
        subject: "Welcome to the sample inbox",
        received: "09:14 AM",
        folder: "Inbox",
        preview: "This message is synthetic and stored in the desktop demo.",
        body: "This synthetic message demonstrates the reader window.\n\nNo account, mailbox, or network connection is configured.",
    },
    DemoMessage {
        sender: "Pat Example",
        subject: "Project notes",
        received: "Yesterday",
        folder: "Inbox",
        preview: "A second row exercises selection and preview updates.",
        body: "This is another local sample message. The content is plain text and is not fetched from anywhere.",
    },
    DemoMessage {
        sender: "Morgan Example",
        subject: "Weekend plans",
        received: "Mon 10:32 AM",
        folder: "Archive",
        preview: "A third row keeps the message list visibly populated.",
        body: "A third synthetic message. Reply, compose, send, and synchronization are not enabled in this shell.",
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
}
