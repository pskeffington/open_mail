# OPEN Mail

A lightweight standalone Rust mail client for Linux, based on the classic Outlook 2000 desktop interaction model. Part of Operation: OPENsource. No mandatory client subscription, OPEN Mail account, telemetry or cloud service.

## Current implementation

The active Cargo build contains only the read-only local EML inventory CLI and its tests. No external Cargo dependencies. The earlier synthetic GTK Rust desktop prototype is retained at src/bin/desktop.rs as a reference, excluded from the active build. Native desktop implementation using repository-owned code and reviewed OS APIs is pending. No live transport, authentication, cryptography integration, full MIME parsing, persistence or sending.

## Offline build

Use a preinstalled Rust compiler, Cargo, rustfmt, Clippy and Python 3.9+. Do not fetch code or packages during build. The full prerequisites, command sequence, CLI usage and current desktop limitations are in the [Linux build guide](docs/BUILDING.md).

```sh
sh scripts/check-offline.sh
cargo build --offline --locked --bin open_mail
cargo run --offline --locked --bin open_mail -- inventory fixtures
```

The P01 clean-cache helper, tests and synthetic fixture run pass under the network-restricted command runner. Independent QA recommends acceptance; maintainer acceptance remains pending. See [P01 execution evidence](evidence/P01-run.md), [QA review](evidence/P01-qa-review.md) and [status](docs/STATUS.md). A successful CLI build is not a desktop application acceptance result.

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
