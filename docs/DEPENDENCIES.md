# Dependency sovereignty and cryptographic boundary

Decision date: 2026-11-29. The maintainer directed all application functionality to be built in-house, as lightweight as possible, with no reach into other repositories. Security exception review requested. This policy replaces the earlier candidate Rust library list. The GTK4 system C ABI is approved for P02 implementation only under ADR 0001. Other proposed native/security integrations require explicit approval and qualification; this policy does not certify an observed desktop runtime.

## Enforceable application-code policy

- Zero crates.io or git dependencies, external path crates, vendored upstream application source, submodules, cloned frameworks or downloads in build scripts.
- Rust standard library and repository-local code only for the active core. Repository-owned modules may become local path crates when justified.
- No implicit network access in Cargo, CI or build scripts. Use a pre-provisioned local compiler, linker, OS headers and test tools. Do not pull images or invoke external repository-based CI actions during an offline build.
- Record native shared libraries and indirect runtime dependencies separately from Cargo graph. A zero-crate build is not a zero-system-dependency build. System ABI integration, toolchain and platform packages require inventory and review. Do not copy their source into this repo.
- Existing GTK Rust-binding prototype remains at src/bin/desktop.rs as a historical design reference, excluded from Cargo's target graph. Do not resurrect gtk4 as a Cargo dependency. Implement original native UI behavior only via the approved GTK4 system C ABI, a narrow repository-authored C shim and safe Rust wrapper, as specified in [ADR 0001](adr/0001-native-ui-gtk4-c-abi.md). This approval excludes the CLI, transport, credentials and cryptography; actual Linux runtime, accessibility, ABI/link inventory and release qualification remain required. Any alternative toolkit or expanded ABI scope requires a new decision.
- Prefer simple data structures and std::fs/std::io; measure executable size, RSS, startup time and mailbox-search performance before expanding dependencies. Do not rewrite a full database engine prematurely.

## Security dependency decision register

| ID | Facility | Proposed scope | Gate |
|---|---|---|---|
| SEC-01 | OS OpenSSL libssl + libcrypto, preferably supported 3.5 LTS distro package | TLS, cryptographic random bytes, SHA-256, certificate/ASN.1 processing; later CMS as needed | Required before authenticated remote mail; pending ABI/security review |
| SEC-02 | System CA trust store | Trust anchors, certificate chain validation | Required before network enablement |
| SEC-03 | Secret Service via approved system libsecret or equivalent reviewed API | OAuth refresh tokens and passwords; no plaintext fallback | Required before persistent credentials; session-only use must be explicitly scoped |
| SEC-04 | System libcurl HTTPS-only adapter | Optional proposed exception for token endpoint HTTP/TLS; prevents writing a custom security-critical HTTP stack | Evaluate; OAuth remains blocked without a qualified transport |
| SEC-05 | GnuPG / GPGME or gpgsm | Optional OpenPGP and S/MIME, key management, independent verification | Deferred; do not add to base runtime |
| SEC-06 | OS PKCS #11/p11-kit and token middleware | Optional hardware credentials | Deferred; physical test required |
| SEC-07 | OS encrypted filesystem/volume | Mail cache at-rest protection; document threat model and user setup | Deployment option; no encryption claim for default cache |

These are distribution-provided local facilities, not remote repository dependencies. Use patched supported system builds, including distributor-maintained security backports when documented. Never pin a vulnerable patch indefinitely. OpenSSL upstream 3.5 support through 2030-04-08, verified against https://www.openssl-library.org/roadmap/index.html on 2026-11-29. Check exact package release, ABI, vendor security support, licenses and transitive shared objects before release. OpenSSL is not automatically a FIPS-qualified configuration.

## In-house security integration

Implement mail protocol state machines, MIME, header/attachment parsing, OAuth request orchestration and encoding internally against public standards. Do not implement cryptographic primitives, TLS handshake/record processing, certificate path validation, signature algorithms, random generators or a custom encrypted key vault. Keep native FFI declarations minimal, isolated and reviewed. Prefer a small repository-authored C shim compiled against the installed platform headers for macros and lifetime-sensitive calls; no generated/downloaded binding crates. Safe Rust wrapper owns handles, checks return values, enforces limits and never permits secret logging. Fail closed if required system service or library is missing.

Transport: TLS >= 1.2, prefer TLS 1.3, implicit TLS first (IMAPS 993, submission 465); mandatory validated STARTTLS on supported alternative submission ports only. No cleartext authentication or certificate/hostname bypass. Verify DNS/IP reference identity and certificate chain, use appropriate SNI, reject unsupported version, untrusted, wrong-host and expired certs, and handle timeout/EOF/cancellation safely. Do not equate TLS transport with end-to-end encryption. Do not send credentials until validated transport succeeds.

OAuth: system browser authorization code + PKCE S256, OS/crypto CSPRNG for verifier/state, constant-time secret comparison where appropriate, exact redirect/issuer and account binding, bounded token response parser, token expiration/revocation handling, no bundled client secret, no token in shell arguments/logs, no redirect of credentials to a different origin. Provider registration and user consent separate gates. Never assume exchange support from an IMAP test.

Credential storage: use authorized user session's secure keyring; minimize nonsecret metadata, avoid tokens in logs, config, environment and command line. Locked or unavailable service -> no persistent credentials, no insecure fallback. Cache files restricted to user with safe paths; encryption-at-rest claims require actual deployment evidence.

Optional signing: verify signed bytes, certificate/key trust, revocation and signature status separately; no generic "trusted sender" badge merely because a signature validates mathematically.

## Qualification sequence

1. Confirm platform ABI and system package policy; no remote fetch.
2. Inventory local package versions, security support and linked dependencies, license notices; record exact commands and versions.
3. Build isolated security adapter and run known-answer hash/random API/error tests; run a local synthetic TLS fixture (trusted, wrong hostname, expired, untrusted, downgrade refused). Generate only test keys, never publish reusable private keys.
4. Exercise offline credential handling and failure without keyring. Test OAuth with local fake provider, replay/state mismatch, wrong redirect and consent refusal; keep all real tokens outside CI.
5. Security reviewer approves boundary; then allow limited authorized mail-provider testing. No external account integration until the gates pass.

References:
- https://www.rfc-editor.org/rfc/rfc8314.html
- https://www.rfc-editor.org/rfc/rfc8252.html
- https://www.rfc-editor.org/rfc/rfc7636.html
- https://www.openssl-library.org/roadmap/index.html
- https://docs.openssl.org/3.5/man3/SSL_set1_host/
- https://specifications.freedesktop.org/secret-service/latest/
- https://curl.se/libcurl/c/CURLOPT_SSL_VERIFYPEER.html
- https://curl.se/libcurl/c/CURLOPT_SSL_VERIFYHOST.html
- https://gnupg.org/documentation/manuals/gpgme/Introduction.html

Status: P02 GTK4 C ABI approved for implementation only; GUI integration and runtime qualification are separate gates. All security-facility selections remain under review; no crypto, credential or authenticated networking integration is authorized by this decision.
