# References and qualification queue

Historical design references:
- https://jrm.phys.k-state.edu/Tutorial/outlook2000.html — Outlook 2000 workflow; alternate host for user-provided https://jrm.phys.ksu.edu/Tutorial/outlook2000.html.
- https://jrm.phys.ksu.edu/Tutorial/outlook-archive.html — archive and rules workflow.

Free baseline: https://www.thunderbird.net/
Candidate Rust foundations (exact versions/licenses pending): https://github.com/pimalaya/himalaya ; https://github.com/stalwartlabs/mail-parser ; https://github.com/lettre/lettre ; https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/
Protocol and provider sources to qualify:
- IMAP RFC 9051: https://datatracker.ietf.org/doc/html/rfc9051
- TLS for mail RFC 8314: https://datatracker.ietf.org/doc/html/rfc8314
- Native OAuth RFC 8252: https://datatracker.ietf.org/doc/html/rfc8252
- Gmail OAuth: https://developers.google.com/workspace/gmail/imap/xoauth2-protocol
- Microsoft OAuth: https://learn.microsoft.com/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth/
- Proton Bridge: https://proton.me/support/bridge-for-linux
- iCalendar RFC 5545, CalDAV RFC 4791, CardDAV RFC 6352, MIME RFC 2045–2049, SMTP RFC 5321, message format RFC 5322.

Provider acceptance requires separate authorized test account and tenant policies. No mandatory paid client license is the goal, not a claim that hosting or provider accounts are free. No exact upstream build, license or compatibility is established here.
