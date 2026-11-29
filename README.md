# OPEN Mail

A standalone Rust mail client for Linux, built around the compact native desktop interaction model of Microsoft Outlook 2000. Part of Operation: OPENsource. No mandatory client subscription, OPEN Mail account, telemetry or cloud service.

## Current implementation

Uncompiled source prototype: a dependency-free read-only local EML inventory CLI and an optional GTK4 desktop demonstration using synthetic messages. The desktop uses a menu bar, compact toolbar, independent shortcut and folder panels, a message list, bottom preview pane and native message windows. A right-side preview is optional. No live mailbox, MIME parsing, credential handling, persistent drafts, actual sending or groupware is implemented. Do not use real mail until the relevant validation gates pass.

## Build on Linux

Install stable Rust and the distribution's GTK4 development package (for the desktop feature). Verify the exact toolchain and dependencies, generate and commit Cargo.lock before accepting P01.

```sh
cargo generate-lockfile
cargo fmt --all
cargo build --locked
cargo test --locked
cargo run --locked --bin open_mail -- inventory fixtures
cargo build --locked --features desktop --bin open-mail-desktop
cargo run --locked --features desktop --bin open-mail-desktop
```

Compilation and interaction checks are PENDING; authoring environment has no cargo, rustc or GTK4 development package. The desktop is an original functional layout prototype, not an Outlook binary, clone of proprietary artwork, or evidence of compatibility.

## Engineering
- [AGENTS.md](AGENTS.md)
- [ROADMAP.md](ROADMAP.md)
- [Classic interface specification](docs/UI_OUTLOOK2000.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Protocol and reference register](docs/REFERENCES.md)
- [Status](docs/STATUS.md)

MIT license. Existing third-party licenses apply separately.
