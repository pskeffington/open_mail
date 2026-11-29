# P01 build-instructions evidence

Status at the time of this documentation update: documentation PASS; P01 execution was PENDING. Subsequent execution and independent QA evidence supersede this point-in-time gate status; see `evidence/P01-run.md` and `evidence/P01-qa-review.md`.

Task: document the reproducible Linux build for OPEN Mail and clearly distinguish the available CLI from the planned desktop application.

Owner: Codex `/root` session.

Source baseline: upstream `pskeffington/open_mail` `main` at commit `e76d749be7ebcc0414e945a0cdfcb7ac0a314c76`; root tree `5635fdbc71b262801f10cd418feb7ab25807c009`. The local tracked tree matched this root tree. Local work branch `codex/build-instructions` uses snapshot baseline commit `afc0592a2427506ddbeba68fbc7bd815f6fcae9d`; it is not descended from upstream history because `git clone` could not resolve `github.com` in this environment.

Changed paths: `README.md`, `docs/BUILDING.md`, `docs/STATUS.md`, `evidence/P01-build-instructions.md`.

Environment: Linux 7.3.5-zen1-1-zen x86_64 GNU/Linux; stable `rustc 1.100.0 (0ef1bc386 2026-11-09)`; `cargo 1.100.0 (3acc79c0c 2026-11-05)`; `rustfmt 1.11.0-stable`; `cargo clippy 0.1.100`; Python `3.14.10`.

Observed command and result:

- `cargo build --offline --locked --bin open_mail` — exit 0. Cargo compiled `open_mail v0.1.0`; output executable `target/debug/open_mail` was confirmed as an x86_64 ELF executable.
- Upstream source tree comparison — local `git write-tree` returned `5635fdbc71b262801f10cd418feb7ab25807c009`, matching the inspected upstream root tree.

Not run: `sh scripts/check-offline.sh`; Clippy; unit tests; fixture inventory runtime command; release build; independent process-level network isolation; Linux desktop launch, interaction, or accessibility checks. These remain PENDING. The successful debug build verifies only the current CLI target and does not satisfy the P01 exit gate or desktop acceptance.

Unresolved risks: the repository has no active native desktop target, mail transport, MIME parser, persistence, authentication, or package. The local source setup lacks upstream Git ancestry due the host DNS failure. No external dependencies, secrets, or real mail were used.

Next action: run the complete P01 entry/exit gate on a pre-provisioned Linux runner with independent network isolation; record all exact outputs before advancing to P02 or any dependent pass.
