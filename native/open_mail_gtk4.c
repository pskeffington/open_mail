#include "open_mail_gtk4.h"

GtkApplication *open_mail_application_new(const char *application_id) {
    return gtk_application_new(application_id, G_APPLICATION_DEFAULT_FLAGS);
}

void open_mail_application_on_activate(GtkApplication *application,
                                       OpenMailActivateFn callback,
                                       void *user_data) {
    g_signal_connect_data(application, "activate", G_CALLBACK(callback),
                          user_data, NULL, 0);
}

void open_mail_application_on_window_removed(GtkApplication *application,
                                             OpenMailRowFn callback,
                                             void *user_data) {
    g_signal_connect_data(application, "window-removed", G_CALLBACK(callback),
                          user_data, NULL, 0);
}

void open_mail_connect_signal(void *object, const char *signal,
                              OpenMailSignalFn callback, void *user_data) {
    g_signal_connect_data(object, signal, G_CALLBACK(callback), user_data, NULL, 0);
}

void open_mail_connect_row_selected(GtkListBox *list, OpenMailRowFn callback,
                                    void *user_data) {
    g_signal_connect_data(list, "row-selected", G_CALLBACK(callback), user_data,
                          NULL, 0);
}

void open_mail_connect_row_activated(GtkListBox *list, OpenMailRowFn callback,
                                     void *user_data) {
    g_signal_connect_data(list, "row-activated", G_CALLBACK(callback), user_data,
                          NULL, 0);
}
