# P06 security-facility readiness inventory

State: **BLOCKED pending maintainer facility decisions and security qualification**. This is a local inventory, not approval to link or use any facility.

## Provenance and scope

- Inspected baseline: `9c8d4a3e321d527178d7ebe0203d8be7bd5d0a1d`.
- Host: Garuda Linux, Arch-derived, x86_64; host distribution and GTK inventory are recorded in ADR 0001.
- Read-only review; no files were accessed outside public package metadata, no credentials or keys were inspected, no network request was made by the inventory, no package was installed, and no TLS/keyring/OAuth test was run.

## Local facility inventory

| Facility | Observed local package/interface | Qualification state |
|---|---|---|
| OpenSSL | `openssl 4.1.0-1`; `pkg-config openssl` reports `4.1.0`; package build date 2026-10-24, installed 2026-11-17 | Available, not approved or qualified |
| CA roots | `ca-certificates 20240618-1`; CA bundle paths exist | Available, freshness/trust policy not qualified |
| Secret Service client | `libsecret 0.21.8.2-1`; `pkg-config libsecret-1` reports `0.21.8.2` | Available, session service behavior not tested or approved |
| HTTPS transport | `curl 8.23.0-2`; `pkg-config libcurl` reports `8.23.0` | Available, optional SEC-04 facility not selected or qualified |

Commands and observed results:

- `pkg-config --modversion openssl libsecret-1 libcurl` — exit 0; `4.1.0`, `0.21.8.2`, `8.23.0`.
- `openssl version` — exit 0; `OpenSSL 4.1.0 23 Oct 2026 (Library: OpenSSL 4.1.0 23 Oct 2026)`.
- `pkg-config --libs openssl` — exit 0; `-lssl -lcrypto`.
- `pkg-config --libs libsecret-1` — exit 0; `-lsecret-1 -lgio-2.0 -lgobject-2.0 -lglib-2.0`.
- `pkg-config --libs libcurl` — exit 0; `-lcurl`.
- `pacman -Qi openssl libsecret curl ca-certificates` filtered to package name/version/build/install/license — exit 0; package versions listed above; OpenSSL build date 2026-10-24 and install date 2026-11-17; CA package version `20240618-1`.
- `pacman -Si openssl` — exit 0; cached distribution metadata reports `4.1.0-1` as the package version.

## Security and approval findings

The only maintainer-approved native ABI remains GTK4 for P02. It does not authorize transport, CA trust, CSPRNG, credential storage, or OAuth. SEC-01 through SEC-04 remain proposals; no authenticated networking or persistent credentials are allowed.

The installed OpenSSL is `4.1.0-1`. OpenSSL's official vulnerability records list releases from 4.1.0 before 4.1.1 as affected by advisories published on 2026-11-24, including issues in QUIC, DANE-client, and CRL-processing paths. Applicability of each issue to a narrowly configured SMTP TLS profile depends on enabled features, but the installed build has not been qualified against those advisories and the local package metadata does not show a fixed version. Do not admit this library for production transport until the supported vendor package/backport and applicable advisories are reviewed. OpenSSL's roadmap lists 4.1 as non-LTS with support through 2027-11-23 and 3.5 as LTS with support through 2030-04-08. See [official 4.1 vulnerability records](https://www.openssl-library.org/news/vulnerabilities-4.1/) and [OpenSSL release roadmap](https://www.openssl-library.org/roadmap/index.html).

The local CA bundle package is versioned `20240618-1`; its presence alone does not establish current root coverage, hostname validation, or vendor update policy. It requires separate qualification. Availability of libsecret and libcurl likewise does not prove an unlocked Secret Service session, secure failure behavior, credential rotation, or correct HTTPS hostname/certificate checks.

## Decisions required before implementation

1. **P04 opaque IDs:** approve a narrowly scoped Linux OS CSPRNG API (for example, kernel `getrandom(2)` through a reviewed wrapper) or select a supported, patched OpenSSL `RAND_bytes` API. The implementation must have no predictable fallback and must pass known-answer/failure/short-read tests.
2. **P04 filesystem boundary:** approve either a reviewed directory-relative no-follow adapter or a narrow threat model that trusts a private user-owned root and excludes same-user path substitution; specify writer-lock and crash-recovery rules.
3. **P06 TLS and CA:** select a supported vendor-maintained OpenSSL package/ABI and CA trust source, after reviewing current package advisories and update policy. Qualify trusted-host success and wrong-host, expired, untrusted, downgrade, timeout, truncation, and service-error cases. No TLS exception or certificate bypass.
4. **P06 credentials:** separately approve Secret Service usage and failure behavior before storing provider credentials. Locked/unavailable service must fail closed; no plaintext fallback.
5. **P06 OAuth HTTPS:** decide whether to approve libcurl as the HTTPS-only token adapter; it is optional but must pass certificate and hostname failure tests if selected.

P04 implementation remains gated on accepted P03 and items 1–2. Authenticated networking remains gated on P06; IMAP and SMTP remain gated on P07/P08. Synthetic local tests must use test-only identities and must not contact external recipients.
