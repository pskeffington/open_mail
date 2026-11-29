//! Native Outlook-2000-inspired layout prototype.
//! Synthetic records only: no authentication, persistence, network or sending.
use gtk4 as gtk;
use gtk::{gio, prelude::*};

#[derive(Clone, Copy)]
struct DemoMessage {
    folder: &'static str,
    sender: &'static str,
    subject: &'static str,
    received: &'static str,
    body: &'static str,
}

const MESSAGES: &[DemoMessage] = &[
    DemoMessage { folder: "Inbox", sender: "Office Administration", subject: "Weekly schedule", received: "09:42", body: "Good morning,\n\nPlease review the weekly schedule before Monday's meeting.\n\nSynthetic message — no actual mailbox is connected." },
    DemoMessage { folder: "Inbox", sender: "Finance", subject: "Invoice review", received: "09:15", body: "Please review the example invoice. This demonstration contains no real attachment." },
    DemoMessage { folder: "Inbox", sender: "Research", subject: "Project update", received: "08:31", body: "The local workspace is ready for interface testing." },
    DemoMessage { folder: "Sent Items", sender: "Local Demo", subject: "Example sent message", received: "Yesterday", body: "Synthetic record. Nothing was transmitted." },
    DemoMessage { folder: "Archive", sender: "Records", subject: "Archived example", received: "Friday", body: "Synthetic archived message." },
];
const FOLDERS: &[&str] = &["Inbox", "Drafts", "Sent Items", "Outbox", "Deleted Items", "Archive"];

fn label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label
}

fn action<F: Fn() + 'static>(window: &gtk::ApplicationWindow, name: &str, callback: F) {
    let action = gio::SimpleAction::new(name, None);
    action.connect_activate(move |_, _| callback());
    window.add_action(&action);
}

fn reader(app: &gtk::Application, message: DemoMessage) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(message.subject)
        .default_width(620)
        .default_height(420)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    content.set_margin_top(12);
    content.set_margin_bottom(12);
    content.set_margin_start(12);
    content.set_margin_end(12);
    content.append(&label(&format!("From: {}", message.sender)));
    content.append(&label(&format!("Subject: {}", message.subject)));
    let body = label(message.body);
    body.set_wrap(true);
    body.set_selectable(true);
    content.append(&body);
    window.set_child(Some(&content));
    window.present();
}

fn matching(folder: &str) -> Vec<DemoMessage> {
    MESSAGES.iter().copied().filter(|message| message.folder == folder).collect()
}

fn show_folder(
    folder: &str,
    current: &std::cell::RefCell<String>,
    messages: &gtk::ListBox,
    preview: &gtk::Label,
    status: &gtk::Label,
) {
    *current.borrow_mut() = folder.to_owned();
    while let Some(child) = messages.first_child() {
        messages.remove(&child);
    }
    preview.set_text("Select a message.");
    let records = matching(folder);
    for message in &records {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let from = label(message.sender);
        from.set_width_chars(23);
        let subject = label(message.subject);
        subject.set_hexpand(true);
        row.append(&from);
        row.append(&subject);
        row.append(&label(message.received));
        messages.append(&row);
    }
    status.set_text(&format!("{folder} | {} items | Offline synthetic demo", records.len()));
    if let Some(row) = messages.row_at_index(0) {
        messages.select_row(Some(&row));
    }
}

fn build(app: &gtk::Application) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("OPEN Mail — Classic Desktop (Demo)")
        .default_width(1080)
        .default_height(680)
        .build();

    let root = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let menu = gio::Menu::new();
    let file = gio::Menu::new();
    file.append(Some("Exit"), Some("win.close-demo"));
    menu.append_submenu(Some("File"), &file);
    let view = gio::Menu::new();
    for (title, command) in [
        ("Shortcut Bar", "win.toggle-shortcuts"),
        ("Folder List", "win.toggle-folders"),
        ("Preview Below", "win.preview-below"),
        ("Preview Right", "win.preview-right"),
        ("Show / Hide Preview", "win.toggle-preview"),
    ] {
        view.append(Some(title), Some(command));
    }
    menu.append_submenu(Some("View"), &view);
    root.append(&gtk::PopoverMenuBar::from_model(Some(&menu)));

    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    for (text, command) in [
        ("Inbox", "win.inbox"),
        ("Open Message", "win.open-message"),
        ("Folders", "win.toggle-folders"),
        ("Preview", "win.toggle-preview"),
    ] {
        let button = gtk::Button::with_label(text);
        button.set_action_name(Some(command));
        toolbar.append(&button);
    }
    root.append(&toolbar);
    root.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    let workspace = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    workspace.set_vexpand(true);
    let shortcuts = gtk::Box::new(gtk::Orientation::Vertical, 4);
    shortcuts.set_width_request(108);
    shortcuts.append(&label("Shortcuts"));
    let inbox = gtk::Button::with_label("Mail");
    inbox.set_action_name(Some("win.inbox"));
    shortcuts.append(&inbox);
    for name in ["Calendar", "Contacts", "Tasks"] {
        let button = gtk::Button::with_label(name);
        button.set_sensitive(false);
        button.set_tooltip_text(Some("Planned; not implemented in this demo"));
        shortcuts.append(&button);
    }
    workspace.append(&shortcuts);

    let folder_panel = gtk::Box::new(gtk::Orientation::Vertical, 4);
    folder_panel.set_width_request(150);
    folder_panel.append(&label("Local Folders"));
    let folder_list = gtk::ListBox::new();
    folder_list.set_selection_mode(gtk::SelectionMode::Single);
    for folder in FOLDERS {
        folder_list.append(&label(folder));
    }
    folder_panel.append(&folder_list);
    workspace.append(&folder_panel);

    // Outlook 2000 default: list above preview. Horizontal is optional.
    let split = gtk::Paned::new(gtk::Orientation::Vertical);
    split.set_hexpand(true);
    split.set_vexpand(true);
    split.set_position(270);
    let list_panel = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let headings = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let from = label("From");
    from.set_width_chars(23);
    let subject = label("Subject");
    subject.set_hexpand(true);
    headings.append(&from);
    headings.append(&subject);
    headings.append(&label("Received"));
    list_panel.append(&headings);
    let messages = gtk::ListBox::new();
    messages.set_selection_mode(gtk::SelectionMode::Single);
    let list_scroll = gtk::ScrolledWindow::new();
    list_scroll.set_vexpand(true);
    list_scroll.set_child(Some(&messages));
    list_panel.append(&list_scroll);
    split.set_start_child(Some(&list_panel));

    let preview = label("Select a message.");
    preview.set_wrap(true);
    preview.set_selectable(true);
    preview.set_valign(gtk::Align::Start);
    preview.set_margin_top(8);
    preview.set_margin_start(8);
    let preview_scroll = gtk::ScrolledWindow::new();
    preview_scroll.set_child(Some(&preview));
    split.set_end_child(Some(&preview_scroll));
    workspace.append(&split);
    root.append(&workspace);
    root.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let status = label("Offline synthetic demo");
    root.append(&status);
    window.set_child(Some(&root));

    let current = std::rc::Rc::new(std::cell::RefCell::new(String::from("Inbox")));
    {
        let current = current.clone();
        let preview = preview.clone();
        messages.connect_row_selected(move |_, row| {
            let text = row.and_then(|row| matching(&current.borrow()).get(row.index() as usize).copied())
                .map(|message| format!("From: {}\nSubject: {}\n\n{}", message.sender, message.subject, message.body))
                .unwrap_or_else(|| "Select a message.".to_owned());
            preview.set_text(&text);
        });
    }
    {
        let app = app.clone();
        let current = current.clone();
        messages.connect_row_activated(move |_, row| {
            if let Some(message) = matching(&current.borrow()).get(row.index() as usize).copied() {
                reader(&app, message);
            }
        });
    }
    {
        let current = current.clone();
        let messages = messages.clone();
        let preview = preview.clone();
        let status = status.clone();
        folder_list.connect_row_selected(move |_, row| {
            if let Some(folder) = row.and_then(|row| FOLDERS.get(row.index() as usize)) {
                show_folder(folder, &current, &messages, &preview, &status);
            }
        });
    }
    {
        let panel = shortcuts.clone();
        action(&window, "toggle-shortcuts", move || panel.set_visible(!panel.is_visible()));
    }
    {
        let panel = folder_panel.clone();
        action(&window, "toggle-folders", move || panel.set_visible(!panel.is_visible()));
    }
    {
        let pane = preview_scroll.clone();
        action(&window, "toggle-preview", move || pane.set_visible(!pane.is_visible()));
    }
    {
        let split = split.clone();
        let pane = preview_scroll.clone();
        action(&window, "preview-below", move || {
            split.set_orientation(gtk::Orientation::Vertical);
            split.set_position(270);
            pane.set_visible(true);
        });
    }
    {
        let split = split.clone();
        let pane = preview_scroll.clone();
        action(&window, "preview-right", move || {
            split.set_orientation(gtk::Orientation::Horizontal);
            split.set_position(440);
            pane.set_visible(true);
        });
    }
    {
        let folders = folder_list.clone();
        action(&window, "inbox", move || {
            if let Some(row) = folders.row_at_index(0) {
                folders.select_row(Some(&row));
            }
        });
    }
    {
        let app = app.clone();
        let current = current.clone();
        let messages = messages.clone();
        action(&window, "open-message", move || {
            if let Some(row) = messages.selected_row() {
                if let Some(message) = matching(&current.borrow()).get(row.index() as usize).copied() {
                    reader(&app, message);
                }
            }
        });
    }
    {
        let app = app.clone();
        action(&window, "close-demo", move || app.quit());
    }

    if let Some(row) = folder_list.row_at_index(0) {
        folder_list.select_row(Some(&row));
    }
    window.present();
}

fn main() {
    let app = gtk::Application::builder()
        .application_id("org.openmail.Desktop")
        .build();
    app.connect_activate(build);
    app.run();
}
