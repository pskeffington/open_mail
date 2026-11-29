# References

Historical functional references (not current security instructions):
- https://jrm.phys.k-state.edu/Tutorial/outlook2000.html
- https://jrm.phys.ksu.edu/Tutorial/outlook2000.html
- https://jrm.phys.ksu.edu/Tutorial/outlook-archive.html

Free comparison baseline: https://www.thunderbird.net/

Implement in-house from standards, without copying external repository source:
- RFC 5322 Internet Message Format; RFC 2045–2049 MIME.
- RFC 9051 IMAP; RFC 5321 SMTP; RFC 6409 submission.
- RFC 8314 mail TLS; RFC 8252 native OAuth; RFC 7636 PKCE.
- RFC 5545 iCalendar; RFC 6350 vCard; RFC 4791 CalDAV; RFC 6352 CardDAV.
- https://developers.google.com/workspace/gmail/imap/xoauth2-protocol
- https://learn.microsoft.com/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth/

No external mail/parser/SMTP library is authorized. See DEPENDENCIES.md for security/platform API documentation and qualification. Provider acceptance requires authorized test account and consent. Reference URLs are research inputs, not build dependencies.
