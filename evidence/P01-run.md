# P01 — offline build foundation execution

Status: **ACCEPTED**. Platform execution passed, independent QA recommended acceptance, and the maintainer accepted P01 on 2026-11-29. See `evidence/P01-maintainer-acceptance.md` for the exact accepted merge revision; the original execution baseline below is retained for provenance.

Date: 2026-11-29.

Owner: Platform role, performed by the current Codex session (`/root`). Reviewer: QA role, not independently performed in this session.

Source baseline: upstream `pskeffington/open_mail` `main` commit `e76d749be7ebcc0414e945a0cdfcb7ac0a314c76`, root tree `5635fdbc71b262801f10cd418feb7ab25807c009`. Local source tree matched that tree. Local work branch is `codex/build-instructions`, rooted at snapshot commit `afc0592a2427506ddbeba68fbc7bd815f6fcae9d`; upstream history could not be fetched because the host could not resolve `github.com`.

Environment: Linux 7.3.5-zen1-1-zen x86_64 GNU/Linux; stable `rustc 1.100.0 (0ef1bc386 2026-11-09)`; Cargo `1.100.0 (3acc79c0c 2026-11-05)`; rustfmt `1.11.0-stable`; Clippy `0.1.100`; Python `3.14.10`.

## Build, graph, formatting and test results

- `sh scripts/check-offline.sh` — exit 0. Ran twice; the second run was performed under the command runner's network-restricted sandbox. Output reported `Cargo graph: repository-local only`.
- The helper completed `cargo fmt --all -- --check`, `cargo clippy --offline --locked --all-targets -- -D warnings`, `cargo build --offline --locked --all-targets`, and `cargo test --offline --locked --all-targets` successfully.
- Tests: 2 passed, 0 failed (`inventories_synthetic_fixture`, `rejects_missing_directory`). Library and binary unit-test targets contain 0 tests.
- Helper runtime smoke check: `cargo run --offline --locked --bin open_mail -- inventory fixtures` exited 0 and reported `297 bytes\t"fixtures/demo.eml"`.
- `cargo build --offline --locked --bin open_mail` — exit 0; debug executable is `target/debug/open_mail`.
- `cargo build --offline --locked --release --bin open_mail` — exit 0; release executable is `target/release/open_mail`.

## Network-isolation evidence

The command runner applies a network restriction outside the Cargo process. A Python socket probe attempted to create IPv4 (`AF_INET`), IPv6 (`AF_INET6`) and packet (`AF_PACKET`) sockets; all three were denied with `EPERM` / `Operation not permitted` (probe exit 0). This is independent of Cargo's `net.offline` setting. The full P01 helper was run in that same restricted command runner and passed.

Additional namespace mechanisms were unavailable in this host: `unshare --net -- sh scripts/check-offline.sh` exited 1 (`Operation not permitted`); Bubblewrap could not create a route socket; a user systemd scope could not connect to the user bus. The external command-runner network restriction remained active and was positively checked by the socket probe above.

## Runtime and native dependency baseline

- Release binary size: 479,952 bytes (`stat -c 'bytes=%s mode=%a' target/release/open_mail`).
- `ldd target/release/open_mail` showed `libgcc_s.so.1`, `libc.so.6`, the system ELF loader and `linux-vdso`; no GTK or other desktop toolkit is linked.
- Synthetic fixture: `fixtures/demo.eml`, 297 bytes, SHA-256 `94383bc5d42ae55e4e326379694fd6633d332eccf70da6c1b4bed3e4750820b9`.
- One-fixture CLI measurement using Python `time.monotonic` and `resource.getrusage(RUSAGE_CHILDREN)`: 0.004241 seconds elapsed and 16,856 KiB child peak RSS on this host. This is a one-fixture baseline, not a performance claim.
- `/usr/bin/time` was absent; Python's standard library supplied the timing/resource observation. No packages were installed and no network libraries were added.

## Scope, review and next action

P01 demonstrates only the repository-local read-only EML inventory CLI. No native desktop, parser, persistence, mail transport, authentication or package is accepted by this pass. No real mail, secrets or credentials were used.

Independent QA reran the P01 helper and regression checks, found no blocking findings, and recommended acceptance; see `evidence/P01-qa-review.md`. Independent code review found and corrected one status inconsistency, with no remaining blocking findings; see `evidence/P01-code-review.md`. The maintainer accepted P01 on 2026-11-29; the record is `evidence/P01-maintainer-acceptance.md`. The user also approved GTK4's system C ABI candidate for P02 via a narrow repository-owned shim; see `docs/adr/0001-native-ui-gtk4-c-abi.md` for the bounded decision. This does not claim a running desktop or approve any additional native ABI.
