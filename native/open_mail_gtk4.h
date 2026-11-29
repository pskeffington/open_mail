#ifndef OPEN_MAIL_GTK4_H
#define OPEN_MAIL_GTK4_H

#include <gtk/gtk.h>

typedef void (*OpenMailSignalFn)(void *object, void *user_data);
typedef void (*OpenMailRowFn)(void *list, void *row, void *user_data);
typedef void (*OpenMailActivateFn)(void *application, void *user_data);

GtkApplication *open_mail_application_new(const char *application_id);
void open_mail_application_on_activate(GtkApplication *application,
                                       OpenMailActivateFn callback,
                                       void *user_data);
/* GtkApplication::window-removed has the same three-pointer callback ABI. */
void open_mail_application_on_window_removed(GtkApplication *application,
                                             OpenMailRowFn callback,
                                             void *user_data);
void open_mail_connect_signal(void *object, const char *signal,
                              OpenMailSignalFn callback, void *user_data);
void open_mail_connect_row_selected(GtkListBox *list, OpenMailRowFn callback,
                                    void *user_data);
void open_mail_connect_row_activated(GtkListBox *list, OpenMailRowFn callback,
                                     void *user_data);

#endif
