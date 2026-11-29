# Build OPEN Mail on Linux

OPEN Mail is a standalone Rust mail and groupware client using an original Outlook 2000-inspired desktop interaction model. P01's offline build foundation is accepted. The default target is still a read-only `.eml` inventory CLI; the optional GTK4 desktop target is a synthetic inbox shell with inert message previews. **This is not yet a usable mail client:** mailbox persistence, compose/drafts, credentials, mail transport, and sending are not implemented. P02 remains in REVIEW pending desktop interaction/accessibility evidence, and P03 remains IN PROGRESS pending maintainer acceptance. See [ROADMAP.md](../ROADMAP.md), [UI_OUTLOOK2000.md](UI_OUTLOOK2000.md), and [STATUS.md](STATUS.md) for current scope and acceptance status.

## Build requirements

Use a pre-provisioned Linux host with:

- Stable Rust compiler and Cargo (`rustc`, `cargo`). The repository does not pin an exact toolchain version.
- Rust formatting and lint tools (`rustfmt`, `cargo clippy`).
- Python 3.9 or newer for the dependency-graph check in `scripts/check-offline.sh` (`Path.is_relative_to` requires Python 3.9+).
- POSIX `sh`, `mktemp`, and the native linker/toolchain needed by Rust for the host target.
- For the optional desktop target: GTK4 development headers, `pkg-config`, a C compiler, and a system archiver (`ar`, or the tool selected by `AR`).

No registry or Git dependencies are declared. The default CLI does not link GTK. The optional `desktop` feature builds a separate GTK4 target through the approved system C ABI, a repository-owned C shim, and a Rust adapter. The old GTK Rust prototype at `src/bin/desktop.rs` remains excluded from Cargo targets. The listed GTK4 development headers, `pkg-config`, C compiler, and system archiver must already be installed for the desktop build. Do not install or fetch a toolchain or package as part of the offline build; pre-provisioning the host is separate.

Confirm the local tools before starting:

```sh
rustc --version
cargo --version
rustfmt --version
cargo clippy --version
python3 --version
```

The lockfile and Cargo configuration are part of the build contract. Keep Cargo offline and locked; do not run `cargo update`, remove `--locked`, or add a crates.io/Git dependency to get past a failure. Native OS libraries, when considered for later passes, require the review described in [DEPENDENCIES.md](DEPENDENCIES.md).

## Get the source

For a normal checkout of the upstream repository:

```sh
git clone https://github.com/pskeffington/open_mail.git
cd open_mail
```

## Build the current CLI

From the repository root, build the active binary without network access or lockfile changes:

```sh
cargo build --offline --locked --bin open_mail
```

Cargo writes the debug executable to `target/debug/open_mail`. To create an optimized local executable instead:

```sh
cargo build --offline --locked --release --bin open_mail
```

That command writes `target/release/open_mail`. It does not create an installer or distribution package; packaging is a later release pass.

## Run the available command

Show usage and version information:

```sh
./target/debug/open_mail --help
./target/debug/open_mail --version
```

Inventory the synthetic sample fixture:

```sh
./target/debug/open_mail inventory fixtures
```

Or point it at a directory of local EML files:

```sh
./target/debug/open_mail inventory /path/to/mail-export
```

The command examines only immediate directory entries that are regular files with a lowercase `.eml` extension. It reports file size and path; it does not read message contents, parse MIME, recurse into subdirectories, change messages, or connect to a mail server. Use synthetic mail while developing and do not put real messages or account data in the repository.

## Run the P01 build and quality gate

The repository's end-to-end P01 helper is:

```sh
sh scripts/check-offline.sh
```

The script creates a temporary Cargo home and target directory, then runs locked offline Cargo metadata checks, verifies that the Cargo graph is repository-local, checks formatting, runs Clippy with warnings denied, builds all default targets, executes the tests, and runs the fixture inventory command. Temporary build outputs are removed when the script exits. P01 is accepted; its isolated-runner evidence is recorded in [STATUS.md](STATUS.md) and [evidence/P01-run.md](../evidence/P01-run.md). Run a standalone `cargo build` afterward when you want to retain the CLI binary under `target/`.

Cargo's offline setting prevents Cargo from fetching crates. It does **not** enforce process-level network isolation. P01's accepted evidence includes a separate runner restriction and socket probes. A local build pass does not prove desktop runtime, security, or mail-protocol behavior. The current gate states are recorded in [STATUS.md](STATUS.md) and [GATE_REGISTER.tsv](GATE_REGISTER.tsv); retain `PENDING` for checks that have not run.

## Desktop and release build status

Build the optional GTK4 shell on a pre-provisioned Linux GTK4 development host:

```sh
cargo build --offline --locked --features desktop --bin open_mail_desktop
./target/debug/open_mail_desktop
```

The shell shows synthetic in-memory messages, folder and panel controls, and inert text previews. P02's GTK4 C ABI decision is recorded in [ADR 0001](adr/0001-native-ui-gtk4-c-abi.md). P02 is still under review because actual Linux interaction, keyboard/layout, screenshot, and accessibility checks have not passed. Launch the command from a logged-in graphical session; a headless terminal or process without access to the active display will fail with `Gtk-WARNING: Failed to open display`.

P03 adds bounded message parsing and inert preview but remains in progress pending maintainer acceptance. P04 adds local storage after P03 acceptance and filesystem/CSPRNG decisions. P05 adds offline compose/drafts after P02 and P04. P06 security approval and P07–P09 transport/provider passes gate authenticated network behavior and sending. P12 is the release/package pass. Follow each entry and exit gate in [PHASE_GATES.md](PHASE_GATES.md). Do not describe the current shell as a usable mail client or claim unimplemented persistence, compose, sending, provider, or groupware features.

## Troubleshooting

- **Cargo reports a lockfile or offline-resolution error:** stop and inspect `Cargo.toml`, `Cargo.lock`, and the offline graph check. Do not update the lockfile by fetching dependencies.
- **`rustfmt` or `cargo clippy` is missing:** use a host with those tools already provisioned; this build procedure does not download toolchains.
- **The binary is missing after `scripts/check-offline.sh`:** this is expected because the script deletes its temporary target directory. Run the standalone debug build to create `target/debug/open_mail`.
- **GTK reports `Failed to open display`:** launch from the logged-in graphical session and ensure the process can access that session; do not treat a successful build as runtime acceptance.
- **A mail feature is unavailable:** confirm its roadmap pass and gate. The current desktop has synthetic messages only and does not persist, compose, synchronize, or send mail.
