//! Narrow GTK4 C ABI adapter for the Linux desktop shell.
//!
//! GTK objects are created, inspected, and mutated only from the GTK main thread.
//! The signal callback state is owned by `main` until `g_application_run` returns.

use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;

use crate::ui_model::{adjacent_message_index, DemoMessage, ReaderDirection, DEMO_MESSAGES};

type Widget = *mut c_void;
type Application = *mut c_void;
type SignalFn = unsafe extern "C" fn(Widget, Widget);
type ActivateFn = unsafe extern "C" fn(Application, Widget);
type RowFn = unsafe extern "C" fn(Widget, Widget, Widget);

const ORIENTATION_HORIZONTAL: c_int = 0;
const ORIENTATION_VERTICAL: c_int = 1;

#[link(name = "gtk-4")]
unsafe extern "C" {
    fn gtk_application_window_new(application: Application) -> Widget;
    fn gtk_window_set_title(window: Widget, title: *const c_char);
    fn gtk_window_set_default_size(window: Widget, width: c_int, height: c_int);
    fn gtk_window_set_child(window: Widget, child: Widget);
    fn gtk_window_present(window: Widget);

    fn gtk_box_new(orientation: c_int, spacing: c_int) -> Widget;
    fn gtk_box_append(container: Widget, child: Widget);
    fn gtk_label_new(text: *const c_char) -> Widget;
    fn gtk_label_set_text(label: Widget, text: *const c_char);
    fn gtk_label_set_xalign(label: Widget, xalign: f32);
    fn gtk_label_set_wrap(label: Widget, wrap: c_int);
    fn gtk_label_set_selectable(label: Widget, selectable: c_int);

    fn gtk_button_new_with_label(text: *const c_char) -> Widget;
    fn gtk_check_button_new_with_label(text: *const c_char) -> Widget;
    fn gtk_check_button_set_active(button: Widget, active: c_int);
    fn gtk_check_button_get_active(button: Widget) -> c_int;
    fn gtk_widget_set_sensitive(widget: Widget, sensitive: c_int);
    fn gtk_widget_set_visible(widget: Widget, visible: c_int);
    fn gtk_widget_set_hexpand(widget: Widget, expand: c_int);
    fn gtk_widget_set_vexpand(widget: Widget, expand: c_int);
    fn gtk_widget_set_size_request(widget: Widget, width: c_int, height: c_int);
    fn gtk_widget_set_margin_top(widget: Widget, margin: c_int);
    fn gtk_widget_set_margin_bottom(widget: Widget, margin: c_int);
    fn gtk_widget_set_margin_start(widget: Widget, margin: c_int);
    fn gtk_widget_set_margin_end(widget: Widget, margin: c_int);

    fn gtk_separator_new(orientation: c_int) -> Widget;
    fn gtk_paned_new(orientation: c_int) -> Widget;
    fn gtk_orientable_set_orientation(orientable: Widget, orientation: c_int);
    fn gtk_paned_set_start_child(paned: Widget, child: Widget);
    fn gtk_paned_set_end_child(paned: Widget, child: Widget);
    fn gtk_paned_set_position(paned: Widget, position: c_int);
    fn gtk_scrolled_window_new() -> Widget;
    fn gtk_scrolled_window_set_child(scrolled: Widget, child: Widget);
    fn gtk_list_box_new() -> Widget;
    fn gtk_list_box_set_activate_on_single_click(list: Widget, single: c_int);
    fn gtk_list_box_append(list: Widget, child: Widget);
    fn gtk_list_box_row_get_index(row: Widget) -> c_int;
    fn gtk_list_box_get_row_at_index(list: Widget, index: c_int) -> Widget;
    fn gtk_list_box_select_row(list: Widget, row: Widget);
}

#[link(name = "open_mail_gtk4_shim", kind = "static")]
unsafe extern "C" {
    fn open_mail_application_new(application_id: *const c_char) -> Application;
    fn open_mail_application_on_activate(
        application: Application,
        callback: Option<ActivateFn>,
        user_data: Widget,
    );
    fn open_mail_application_on_window_removed(
        application: Application,
        callback: Option<RowFn>,
        user_data: Widget,
    );
    fn open_mail_connect_signal(
        object: Widget,
        signal: *const c_char,
        callback: Option<SignalFn>,
        user_data: Widget,
    );
    fn open_mail_connect_row_selected(list: Widget, callback: Option<RowFn>, user_data: Widget);
    fn open_mail_connect_row_activated(list: Widget, callback: Option<RowFn>, user_data: Widget);
}

#[link(name = "gio-2.0")]
unsafe extern "C" {
    fn g_application_run(application: Application, argc: c_int, argv: *mut *mut c_char) -> c_int;
}

#[link(name = "gobject-2.0")]
unsafe extern "C" {
    fn g_object_unref(object: Widget);
}

#[derive(Default)]
struct UiState {
    application: Application,
    window: Widget,
    shortcuts_panel: Widget,
    folders_panel: Widget,
    shortcuts_toggle: Widget,
    folders_toggle: Widget,
    folder_list: Widget,
    message_list: Widget,
    content_paned: Widget,
    preview_pane: Widget,
    below_button: Widget,
    right_button: Widget,
    hide_button: Widget,
    preview_sender: Widget,
    preview_subject: Widget,
    preview_body: Widget,
    selected_index: usize,
    active_folder: usize,
    readers: Vec<ReaderState>,
}

struct ReaderState {
    window: Widget,
    message_index: usize,
    sender: Widget,
    subject: Widget,
    body: Widget,
    previous_button: Widget,
    next_button: Widget,
}

pub fn run() -> Result<(), String> {
    let application_id = c_string("org.openmail.Client");
    let application = unsafe { open_mail_application_new(application_id.as_ptr()) };
    if application.is_null() {
        return Err("GTK could not create the desktop application".into());
    }

    let state = Box::into_raw(Box::new(UiState {
        application,
        ..UiState::default()
    }));
    unsafe {
        open_mail_application_on_activate(application, Some(activate), state.cast());
        open_mail_application_on_window_removed(application, Some(window_removed), state.cast());
        let exit = g_application_run(application, 0, ptr::null_mut());
        g_object_unref(application);
        drop(Box::from_raw(state));
        if exit != 0 {
            return Err(format!("GTK application exited with status {exit}"));
        }
    }
    Ok(())
}

unsafe extern "C" fn activate(application: Application, user_data: Widget) {
    let window = {
        let state = &mut *(user_data.cast::<UiState>());
        state.application = application;
        if state.window.is_null() {
            build_main_window(state);
        }
        state.window
    };
    gtk_window_present(window);
}

// GtkApplication removes a destroyed window while other application windows
// may keep its process alive. Drop all borrowed main-window/widget handles
// when this happens, rather than presenting a stale handle on reactivation.
unsafe extern "C" fn window_removed(application: Application, window: Widget, user_data: Widget) {
    let state = user_data.cast::<UiState>();
    if (*state).window == window {
        let readers = std::mem::take(&mut (*state).readers);
        *state = UiState {
            application,
            readers,
            ..UiState::default()
        };
    } else {
        (*state).readers.retain(|reader| reader.window != window);
    }
}

unsafe fn build_main_window(state: &mut UiState) {
    let window = gtk_application_window_new(state.application);
    state.window = window;
    gtk_window_set_title(window, c_string("OPEN Mail — Synthetic Inbox").as_ptr());
    gtk_window_set_default_size(window, 1120, 680);

    let root = gtk_box_new(ORIENTATION_VERTICAL, 0);
    gtk_window_set_child(window, root);
    add_menu_labels(root);
    add_toolbar(root, state);

    let separator = gtk_separator_new(ORIENTATION_HORIZONTAL);
    gtk_box_append(root, separator);

    let workspace = gtk_box_new(ORIENTATION_HORIZONTAL, 0);
    gtk_widget_set_vexpand(workspace, 1);
    gtk_box_append(root, workspace);

    state.shortcuts_panel = make_shortcuts_panel();
    gtk_widget_set_size_request(state.shortcuts_panel, 132, -1);
    gtk_box_append(workspace, state.shortcuts_panel);

    state.folders_panel = make_folders_panel(state);
    gtk_widget_set_size_request(state.folders_panel, 190, -1);
    gtk_box_append(workspace, state.folders_panel);

    state.content_paned = gtk_paned_new(ORIENTATION_VERTICAL);
    gtk_widget_set_hexpand(state.content_paned, 1);
    gtk_widget_set_vexpand(state.content_paned, 1);
    gtk_box_append(workspace, state.content_paned);

    let list_area = make_message_list(state);
    gtk_paned_set_start_child(state.content_paned, list_area);

    state.preview_pane = make_preview_pane(state);
    gtk_paned_set_end_child(state.content_paned, state.preview_pane);
    gtk_paned_set_position(state.content_paned, 300);

    let footer = gtk_label_new(
        c_string("Offline  ·  3 synthetic messages  ·  Mail actions disabled").as_ptr(),
    );
    gtk_label_set_xalign(footer, 0.0);
    gtk_widget_set_margin_top(footer, 6);
    gtk_widget_set_margin_bottom(footer, 6);
    gtk_widget_set_margin_start(footer, 10);
    gtk_widget_set_margin_end(footer, 10);
    gtk_box_append(root, footer);

    for index in 0..DEMO_MESSAGES.len() as c_int {
        let row = gtk_list_box_get_row_at_index(state.message_list, index);
        let visible =
            (DEMO_MESSAGES[index as usize].folder == folder_name(state.active_folder)) as c_int;
        gtk_widget_set_visible(row, visible);
    }
    let first = gtk_list_box_get_row_at_index(state.message_list, 0);
    gtk_list_box_select_row(state.message_list, first);
    let inbox = gtk_list_box_get_row_at_index(state.folder_list, 0);
    gtk_list_box_select_row(state.folder_list, inbox);
    update_preview(state);
    connect_rows(state);
    connect_folder_rows(state);
}

unsafe fn add_menu_labels(root: Widget) {
    let bar = gtk_box_new(ORIENTATION_HORIZONTAL, 14);
    gtk_widget_set_margin_top(bar, 5);
    gtk_widget_set_margin_bottom(bar, 5);
    gtk_widget_set_margin_start(bar, 10);
    let labels = ["File", "Edit", "View", "Go", "Tools", "Actions", "Help"];
    for text in labels {
        let label = gtk_label_new(c_string(text).as_ptr());
        gtk_box_append(bar, label);
    }
    gtk_box_append(root, bar);
}

unsafe fn add_toolbar(root: Widget, state: &mut UiState) {
    let toolbar = gtk_box_new(ORIENTATION_HORIZONTAL, 6);
    gtk_widget_set_margin_top(toolbar, 5);
    gtk_widget_set_margin_bottom(toolbar, 5);
    gtk_widget_set_margin_start(toolbar, 8);
    gtk_widget_set_margin_end(toolbar, 8);

    for label in ["New", "Reply", "Forward", "Send / Receive"] {
        let button = button(label);
        gtk_widget_set_sensitive(button, 0);
        gtk_box_append(toolbar, button);
    }
    gtk_box_append(toolbar, gtk_separator_new(ORIENTATION_VERTICAL));

    state.shortcuts_toggle = check_button("Shortcuts");
    gtk_check_button_set_active(state.shortcuts_toggle, 1);
    open_mail_connect_signal(
        state.shortcuts_toggle,
        c_string("toggled").as_ptr(),
        Some(toggle_panel),
        state_ptr(state),
    );
    gtk_box_append(toolbar, state.shortcuts_toggle);

    state.folders_toggle = check_button("Folders");
    gtk_check_button_set_active(state.folders_toggle, 1);
    open_mail_connect_signal(
        state.folders_toggle,
        c_string("toggled").as_ptr(),
        Some(toggle_panel),
        state_ptr(state),
    );
    gtk_box_append(toolbar, state.folders_toggle);

    state.below_button = button("Below");
    state.right_button = button("Right");
    state.hide_button = button("Hide");
    for preview_button in [state.below_button, state.right_button, state.hide_button] {
        open_mail_connect_signal(
            preview_button,
            c_string("clicked").as_ptr(),
            Some(change_preview),
            state_ptr(state),
        );
        gtk_box_append(toolbar, preview_button);
    }

    let reader = button("Open Reader");
    open_mail_connect_signal(
        reader,
        c_string("clicked").as_ptr(),
        Some(open_reader),
        state_ptr(state),
    );
    gtk_box_append(toolbar, reader);
    gtk_box_append(root, toolbar);
}

unsafe fn make_shortcuts_panel() -> Widget {
    let panel = gtk_box_new(ORIENTATION_VERTICAL, 6);
    gtk_widget_set_margin_top(panel, 10);
    gtk_widget_set_margin_start(panel, 8);
    gtk_widget_set_margin_end(panel, 8);
    gtk_box_append(panel, left_aligned_label("Shortcuts"));
    gtk_box_append(panel, left_aligned_label("Mail"));
    for label in ["Calendar", "Contacts", "Tasks"] {
        let button = button(label);
        gtk_widget_set_sensitive(button, 0);
        gtk_box_append(panel, button);
    }
    panel
}

unsafe fn make_folders_panel(state: &mut UiState) -> Widget {
    let panel = gtk_box_new(ORIENTATION_VERTICAL, 6);
    gtk_widget_set_margin_top(panel, 10);
    gtk_widget_set_margin_start(panel, 8);
    gtk_widget_set_margin_end(panel, 8);
    gtk_box_append(panel, left_aligned_label("Folders"));
    state.folder_list = gtk_list_box_new();
    for name in ["Inbox", "Archive"] {
        gtk_list_box_append(state.folder_list, left_aligned_label(name));
    }
    gtk_box_append(panel, state.folder_list);
    panel
}

unsafe fn make_message_list(state: &mut UiState) -> Widget {
    let area = gtk_box_new(ORIENTATION_VERTICAL, 0);
    let headers = gtk_box_new(ORIENTATION_HORIZONTAL, 12);
    for (name, width) in [("From", 160), ("Subject", 480), ("Received", 130)] {
        let label = left_aligned_label(name);
        gtk_widget_set_size_request(label, width, -1);
        gtk_box_append(headers, label);
    }
    gtk_widget_set_margin_top(headers, 7);
    gtk_widget_set_margin_bottom(headers, 7);
    gtk_widget_set_margin_start(headers, 10);
    gtk_box_append(area, headers);
    gtk_box_append(area, gtk_separator_new(ORIENTATION_HORIZONTAL));

    let scrolled = gtk_scrolled_window_new();
    gtk_widget_set_vexpand(scrolled, 1);
    state.message_list = gtk_list_box_new();
    // Selection changes preview; only explicit row activation opens a reader.
    gtk_list_box_set_activate_on_single_click(state.message_list, 0);
    for message in DEMO_MESSAGES.iter() {
        let row = make_message_row(message);
        gtk_list_box_append(state.message_list, row);
    }
    gtk_scrolled_window_set_child(scrolled, state.message_list);
    gtk_box_append(area, scrolled);
    area
}

unsafe fn make_message_row(message: &DemoMessage) -> Widget {
    let row = gtk_box_new(ORIENTATION_HORIZONTAL, 12);
    gtk_widget_set_margin_top(row, 5);
    gtk_widget_set_margin_bottom(row, 5);
    gtk_widget_set_margin_start(row, 10);
    gtk_widget_set_margin_end(row, 10);
    for (text, width) in [
        (message.sender, 160),
        (message.subject, 480),
        (message.received, 130),
    ] {
        let label = left_aligned_label(text);
        gtk_widget_set_size_request(label, width, -1);
        gtk_box_append(row, label);
    }
    row
}

unsafe fn make_preview_pane(state: &mut UiState) -> Widget {
    let preview = gtk_box_new(ORIENTATION_VERTICAL, 8);
    gtk_widget_set_margin_top(preview, 12);
    gtk_widget_set_margin_bottom(preview, 12);
    gtk_widget_set_margin_start(preview, 14);
    gtk_widget_set_margin_end(preview, 14);

    state.preview_sender = left_aligned_label("");
    state.preview_subject = left_aligned_label("");
    state.preview_body = gtk_label_new(c_string("").as_ptr());
    gtk_label_set_xalign(state.preview_body, 0.0);
    gtk_label_set_wrap(state.preview_body, 1);
    gtk_label_set_selectable(state.preview_body, 1);
    gtk_widget_set_hexpand(state.preview_body, 1);
    gtk_widget_set_vexpand(state.preview_body, 1);

    gtk_box_append(preview, state.preview_sender);
    gtk_box_append(preview, state.preview_subject);
    gtk_box_append(preview, gtk_separator_new(ORIENTATION_HORIZONTAL));
    gtk_box_append(preview, state.preview_body);
    preview
}

unsafe fn connect_rows(state: &mut UiState) {
    open_mail_connect_row_selected(state.message_list, Some(select_message), state_ptr(state));
    open_mail_connect_row_activated(state.message_list, Some(activate_message), state_ptr(state));
}

unsafe fn connect_folder_rows(state: &mut UiState) {
    open_mail_connect_row_selected(state.folder_list, Some(select_folder), state_ptr(state));
}

unsafe extern "C" fn toggle_panel(button: Widget, user_data: Widget) {
    let state = &mut *(user_data.cast::<UiState>());
    if button == state.shortcuts_toggle {
        gtk_widget_set_visible(state.shortcuts_panel, gtk_check_button_get_active(button));
    } else if button == state.folders_toggle {
        gtk_widget_set_visible(state.folders_panel, gtk_check_button_get_active(button));
    }
}

unsafe extern "C" fn change_preview(button: Widget, user_data: Widget) {
    let state = &mut *(user_data.cast::<UiState>());
    if button == state.below_button {
        gtk_orientable_set_orientation(state.content_paned, ORIENTATION_VERTICAL);
        gtk_paned_set_position(state.content_paned, 300);
        gtk_widget_set_visible(state.preview_pane, 1);
    } else if button == state.right_button {
        gtk_orientable_set_orientation(state.content_paned, ORIENTATION_HORIZONTAL);
        gtk_paned_set_position(state.content_paned, 670);
        gtk_widget_set_visible(state.preview_pane, 1);
    } else if button == state.hide_button {
        gtk_widget_set_visible(state.preview_pane, 0);
    }
}

unsafe extern "C" fn open_reader(_button: Widget, user_data: Widget) {
    let state = &mut *(user_data.cast::<UiState>());
    let index = {
        if state.window.is_null() {
            return;
        }
        state.selected_index
    };
    show_reader(state, index);
}

unsafe extern "C" fn navigate_reader(button: Widget, user_data: Widget) {
    let state = &mut *(user_data.cast::<UiState>());
    let Some(reader) = state
        .readers
        .iter_mut()
        .find(|reader| reader.previous_button == button || reader.next_button == button)
    else {
        return;
    };
    let direction = if reader.previous_button == button {
        ReaderDirection::Previous
    } else {
        ReaderDirection::Next
    };
    let Some(index) = adjacent_message_index(reader.message_index, direction) else {
        return;
    };
    reader.message_index = index;
    update_reader(reader);
}

unsafe extern "C" fn select_message(list: Widget, row: Widget, user_data: Widget) {
    if row.is_null() {
        return;
    }
    let index = gtk_list_box_row_get_index(row);
    if (0..DEMO_MESSAGES.len() as c_int).contains(&index) {
        let state = &mut *(user_data.cast::<UiState>());
        if state.window.is_null()
            || list != state.message_list
            || DEMO_MESSAGES[index as usize].folder != folder_name(state.active_folder)
        {
            return;
        }
        state.selected_index = index as usize;
        update_preview(state);
    }
}

unsafe extern "C" fn select_folder(list: Widget, row: Widget, user_data: Widget) {
    if row.is_null() {
        return;
    }
    let folder_index = gtk_list_box_row_get_index(row);
    if !(0..2).contains(&folder_index) {
        return;
    }

    let state_ptr = user_data.cast::<UiState>();
    let (message_list, first_message) = {
        let state = &mut *state_ptr;
        if state.window.is_null() || list != state.folder_list {
            return;
        }
        state.active_folder = folder_index as usize;
        let first_message = DEMO_MESSAGES
            .iter()
            .position(|message| message.folder == folder_name(state.active_folder))
            .expect("each synthetic folder has at least one message");
        state.selected_index = first_message;
        (state.message_list, first_message)
    };
    let selected_row = gtk_list_box_get_row_at_index(message_list, first_message as c_int);

    // Hide/show can synchronously emit row-selected(NULL); that callback returns
    // before borrowing UiState. The exclusive state borrow above has ended.
    for index in 0..DEMO_MESSAGES.len() as c_int {
        let message_row = gtk_list_box_get_row_at_index(message_list, index);
        let visible =
            (DEMO_MESSAGES[index as usize].folder == folder_name(folder_index as usize)) as c_int;
        gtk_widget_set_visible(message_row, visible);
    }
    gtk_list_box_select_row(message_list, selected_row);
}

fn folder_name(index: usize) -> &'static str {
    match index {
        0 => "Inbox",
        1 => "Archive",
        _ => "Inbox",
    }
}

unsafe extern "C" fn activate_message(list: Widget, row: Widget, user_data: Widget) {
    if row.is_null() {
        return;
    }
    let Ok(index) = usize::try_from(gtk_list_box_row_get_index(row)) else {
        return;
    };
    let state = &mut *(user_data.cast::<UiState>());
    {
        if state.window.is_null()
            || list != state.message_list
            || !DEMO_MESSAGES
                .get(index)
                .is_some_and(|message| message.folder == folder_name(state.active_folder))
        {
            return;
        }
    }
    // Activation can identify a different row from the selected preview.
    show_reader(state, index);
}

unsafe fn update_preview(state: &UiState) {
    let message = &DEMO_MESSAGES[state.selected_index];
    gtk_label_set_text(state.preview_sender, c_string(message.sender).as_ptr());
    gtk_label_set_text(state.preview_subject, c_string(message.subject).as_ptr());
    let preview = message.preview_text().unwrap_or_else(|_| {
        "Preview unavailable: message text could not be decoded safely.".to_owned()
    });
    gtk_label_set_text(state.preview_body, c_string(&preview).as_ptr());
}

unsafe fn show_reader(state: &mut UiState, index: usize) {
    if DEMO_MESSAGES.get(index).is_none() {
        return;
    }
    let window = gtk_application_window_new(state.application);
    gtk_window_set_title(window, c_string("OPEN Mail — Reader").as_ptr());
    gtk_window_set_default_size(window, 640, 420);
    let content = gtk_box_new(ORIENTATION_VERTICAL, 10);
    gtk_widget_set_margin_top(content, 16);
    gtk_widget_set_margin_start(content, 18);
    gtk_widget_set_margin_end(content, 18);
    gtk_widget_set_margin_bottom(content, 16);
    let sender = left_aligned_label("");
    let subject = left_aligned_label("");
    let body = gtk_label_new(c_string("").as_ptr());
    gtk_label_set_xalign(body, 0.0);
    gtk_label_set_wrap(body, 1);
    gtk_label_set_selectable(body, 1);
    gtk_widget_set_vexpand(body, 1);
    gtk_box_append(content, sender);
    gtk_box_append(content, subject);
    gtk_box_append(content, body);

    let navigation = gtk_box_new(ORIENTATION_HORIZONTAL, 8);
    let previous_button = button("Previous message");
    let next_button = button("Next message");
    open_mail_connect_signal(
        previous_button,
        c_string("clicked").as_ptr(),
        Some(navigate_reader),
        state_ptr(state),
    );
    open_mail_connect_signal(
        next_button,
        c_string("clicked").as_ptr(),
        Some(navigate_reader),
        state_ptr(state),
    );
    gtk_box_append(navigation, previous_button);
    gtk_box_append(navigation, next_button);
    gtk_box_append(content, navigation);

    let mut reader = ReaderState {
        window,
        message_index: index,
        sender,
        subject,
        body,
        previous_button,
        next_button,
    };
    update_reader(&mut reader);
    state.readers.push(reader);
    gtk_window_set_child(window, content);
    gtk_window_present(window);
}

unsafe fn update_reader(reader: &mut ReaderState) {
    let message = &DEMO_MESSAGES[reader.message_index];
    gtk_label_set_text(reader.sender, c_string(message.sender).as_ptr());
    gtk_label_set_text(reader.subject, c_string(message.subject).as_ptr());
    let preview = message
        .preview_text()
        .unwrap_or_else(|_| "Message text could not be decoded safely.".to_owned());
    gtk_label_set_text(reader.body, c_string(&preview).as_ptr());
    gtk_widget_set_sensitive(
        reader.previous_button,
        adjacent_message_index(reader.message_index, ReaderDirection::Previous).is_some() as c_int,
    );
    gtk_widget_set_sensitive(
        reader.next_button,
        adjacent_message_index(reader.message_index, ReaderDirection::Next).is_some() as c_int,
    );
}

unsafe fn left_aligned_label(text: &str) -> Widget {
    let label = gtk_label_new(c_string(text).as_ptr());
    gtk_label_set_xalign(label, 0.0);
    label
}

unsafe fn button(text: &str) -> Widget {
    gtk_button_new_with_label(c_string(text).as_ptr())
}

unsafe fn check_button(text: &str) -> Widget {
    gtk_check_button_new_with_label(c_string(text).as_ptr())
}

fn c_string(text: &str) -> CString {
    CString::new(text).expect("static UI text has no NUL byte")
}

fn state_ptr(state: &mut UiState) -> Widget {
    (state as *mut UiState).cast()
}
