# Native interaction specification — Outlook 2000

Reference: Kansas State University Physics, [Using Outlook 2000](https://jrm.phys.k-state.edu/Tutorial/outlook2000.html) (alternate host for user-supplied https://jrm.phys.ksu.edu/Tutorial/outlook2000.html), and [Outlook 2000 Archiving & Rules](https://jrm.phys.ksu.edu/Tutorial/outlook-archive.html). Reviewed 2026-11-29. These are historical usage references. Do not reproduce Microsoft's proprietary artwork or instructions for obsolete authentication. Original OPEN Mail identity and assets.

## Layout (default)

Top: File, Edit, View, Go, Tools, Actions, Help; compact toolbar and contextual commands.
Left: independent shortcut bar and collapsible folder list (local and provider folders).
Center/right: dense sortable message table (sender, subject, date, status, attachment/flag); lower resizable preview pane by default. Optional side-by-side or hidden preview. Status bar at bottom: current folder, unread count, connection/sync status.
Double-click or keyboard activation opens an independent reader. New/reply opens native compose; draft and send state visible. Use native widgets, scalable font, keyboard focus, accessibility names and user-configurable pane dimensions. GTK4 system C ABI is approved for P02 implementation under ADR 0001; actual P02 runtime and accessibility checks remain pending.

## Capability crosswalk

| ID | Historical workflow | Engineering gate |
|---|---|---|
| UI-01 | Configurable shortcut bar | Independently toggle; later small/large icons and custom shortcuts persist |
| UI-02 | Folder List | Independently toggle; account hierarchy, create/move/copy with reversible operations |
| UI-03 | Preview Pane | Below list by default; right/hidden optional; resize, preserve selected message |
| UI-04 | AutoPreview | Optional first lines; sanitized text, no remote fetch |
| UI-05 | Message reader | Independent window, previous/next in current sort order, shortcuts |
| UI-06 | Toolbar customization | Compact icon/text commands, enabled only when implemented, persisted user settings |
| UI-07 | Mail format and signature | Plain text default; optional safe HTML; locally stored text signature |
| UI-08 | Send/Receive | Explicit sync, visible connection/outbox status and account choice |
| UI-09 | Address Book | Contact sort including surname-first, groups and recipient validation |
| UI-10 | Personal Folders | Portable local archive open/close, restore and export without server |
| UI-11 | Rules Wizard | Ordered conditions/actions/exceptions, dry-run, local/server capability labels |
| UI-12 | AutoArchive | Explicit per-folder opt-in age policy, preview, move to archive, restore; no automatic irreversible delete |
| UI-13 | Attachments | Save explicitly with safe path/name, never run automatically |
| UI-14 | Settings | Plain text/HTML, sync intervals, preview/layout, font, signature and account preferences |
| UI-15 | Groupware | Mail, Calendar, Contacts, Tasks; notes/journal deferred until core accepted |

## P02 prototype acceptance

Test actual GTK4 desktop on Linux: open with synthetic mailbox; click message, verify preview; toggle shortcut bar and folder list independently; change preview orientation and hide/show; activate message to open reader; select folder and verify only matching items; confirm offline status and no network; keyboard navigate; resize and check focus. Missing commands disabled or absent. Compare to source behavior, not pixel-for-pixel UI. Save screenshot and runtime evidence. Later test persistence, localization, high DPI, screen reader, toolbar customization and full native compose. No accepted runtime evidence yet.
