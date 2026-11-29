# OPEN Mail

A lightweight standalone Rust mail client for Linux, based on the classic Outlook 2000 desktop interaction model. Part of Operation: OPENsource. No mandatory client subscription, OPEN Mail account, telemetry or cloud service.

## Current implementation

The default Cargo build contains the read-only local EML inventory CLI and its tests. An optional `desktop` feature adds the native GTK4 synthetic inbox shell for review. No external Cargo dependencies. The earlier synthetic GTK Rust desktop prototype is retained at src/bin/desktop.rs as a reference, excluded from the active build. The new desktop target uses a repository-owned GTK4 C ABI shim and Rust adapter. Actual Linux launch, interaction and accessibility qualification remain pending; see [P02 evidence](evidence/P02.md). No live transport, authentication, cryptography integration, full MIME parsing, persistence or sending.

## Offline build

Use a preinstalled Rust compiler, Cargo, rustfmt, Clippy and Python 3.9+. Do not fetch code or packages during build. The full prerequisites, command sequence, CLI usage and current desktop limitations are in the [Linux build guide](docs/BUILDING.md).

```sh
sh scripts/check-offline.sh
cargo build --offline --locked --bin open_mail
cargo run --offline --locked --bin open_mail -- inventory fixtures
```

To build the optional shell on a pre-provisioned Linux GTK4 development host:

```sh
cargo build --offline --locked --features desktop --bin open_mail_desktop
```

P01's offline build and test gate is accepted after independent QA and code review. See [P01 execution evidence](evidence/P01-run.md), [QA review](evidence/P01-qa-review.md), [maintainer acceptance](evidence/P01-maintainer-acceptance.md) and [status](docs/STATUS.md). A successful CLI build is not a desktop application acceptance result.

## Engineering policy

Application code must be built in-house, using standard Rust and repository-local modules. No git/registry dependencies or third-party application-source imports. See the [security and platform dependency review](docs/DEPENDENCIES.md) for necessary system crypto and credential exceptions, all pending qualification. No custom cryptography.

- [AGENTS.md](AGENTS.md)
- [ROADMAP.md](ROADMAP.md)
- [Classic UI specification](docs/UI_OUTLOOK2000.md)
- [Architecture](docs/ARCHITECTURE.md)
- [References](docs/REFERENCES.md)
- [Status](docs/STATUS.md)

MIT license. Any approved native system dependency retains its own license and update requirements.

## Engineering and maintenance gates

[Phase gates](docs/PHASE_GATES.md) · [QA matrix](docs/QA.md) · [Code review](docs/CODE_REVIEW.md) · [Maintainer handbook](docs/MAINTAINER.md) · [Agent responsibilities](docs/AGENT_WORKFORCE.md) · [Gate register](docs/GATE_REGISTER.tsv)
