# P01 independent QA review

Decision: **PASS — recommend ACCEPT; maintainer acceptance remains pending.**

Reviewer: independent QA/verifier subagent (`/root/p01_qa`), separate from the implementation session.

Review date: 2026-11-29.

## Baseline and scope

- Local baseline commit: `afc0592a2427506ddbeba68fbc7bd815f6fcae9d` (`Snapshot upstream main tree e76d749`). Its tree is `5635fdbc71b262801f10cd418feb7ab25807c009`, matching the upstream tree hash recorded for `pskeffington/open_mail` main commit `e76d749be7ebcc0414e945a0cdfcb7ac0a314c76`.
- The staged candidate changes documentation and evidence only. No diff was present in application source, Cargo manifest/lockfile, build script, fixtures, or tests.
- Environment: Linux x86_64; `rustc 1.100.0 (0ef1bc386 2026-11-09)`, Cargo `1.100.0 (3acc79c0c 2026-11-05)`, rustfmt `1.11.0-stable`, Clippy `0.1.100`, Python `3.14.10`.

## Commands and observed results

- `sh scripts/check-offline.sh` — exit 0. The helper created a temporary Cargo home and target directory, ran locked offline metadata and repository-local dependency graph checks, formatting, Clippy with warnings denied, all-target build and tests, and the fixture inventory command. Result: 2 tests passed, 0 failed; inventory reported `297 bytes\t"fixtures/demo.eml"`.
- Network isolation probe — a Python standard-library probe attempted to create IPv4 (`AF_INET`), IPv6 (`AF_INET6`) and packet (`AF_PACKET`, raw) sockets, then attempted a TCP connection to `1.1.1.1:443`. All four operations were denied with `EPERM` / `Operation not permitted`; the probe exited 0. The probe ran in the same command runner as the P01 helper, so the result is evidence of runner-level network restriction independent of Cargo offline mode.
- Synthetic inventory regression — a Python harness created a temporary directory containing one immediate regular lowercase `.eml`, a `.txt`, a nested directory with an `.eml`, and a symlink to the regular `.eml`; it ran `cargo run --offline --locked --quiet --bin open_mail -- inventory <synthetic-temp-dir>`. Exit 0; only the immediate regular `.eml` appeared. This confirms non-EML, symlink, and nested-file exclusion.
- `cargo build --offline --locked --release --bin open_mail` — exit 0. `stat` reported `bytes=479952 mode=755`; `ldd` listed `libgcc_s.so.1`, `libc.so.6`, the ELF loader and `linux-vdso`, with no GTK library. `sha256sum fixtures/demo.eml` matched `94383bc5d42ae55e4e326379694fd6633d332eccf70da6c1b4bed3e4750820b9`.

## Findings and limits

No blocking findings for P01. The offline graph, clean temporary Cargo home, build/test helper, runner network restriction, CLI behavior and recorded release dependency/size baseline were verified. The P01 implementation evidence is sufficient for QA to recommend acceptance; the maintainer must record the final gate decision.

This review covers only the P01 foundation and read-only `.eml` inventory CLI. It does not accept or claim a desktop client, MIME parser, persistence, mail transport, authentication, or release. It does not approve GTK4 or any other native platform ABI. P02 remains gated on P01 maintainer acceptance and an explicit ABI decision.
