# Build OPEN Mail on Linux

OPEN Mail is a standalone Rust mail and groupware client using the Outlook 2000 desktop interaction model. The repository is still in its foundation pass. **The build available today produces a read-only `.eml` inventory command-line program, not the desktop mail client.** The native UI, mail parsing, local mailbox, network transport, and package are later roadmap passes. See [ROADMAP.md](../ROADMAP.md), [UI_OUTLOOK2000.md](UI_OUTLOOK2000.md), and [STATUS.md](STATUS.md) for scope and acceptance status.

## Build requirements

Use a pre-provisioned Linux host with:

- Stable Rust compiler and Cargo (`rustc`, `cargo`). The repository does not pin an exact toolchain version.
- Rust formatting and lint tools (`rustfmt`, `cargo clippy`).
- Python 3.9 or newer for the dependency-graph check in `scripts/check-offline.sh` (`Path.is_relative_to` requires Python 3.9+).
- POSIX `sh`, `mktemp`, and the native linker/toolchain needed by Rust for the host target.

No registry or Git dependencies are declared. The current active build does not require GTK or another desktop toolkit: the historical GTK Rust prototype at `src/bin/desktop.rs` is excluded from Cargo targets. Do not install or fetch a toolchain or package as part of the offline build. Pre-provisioning the host is a separate operation.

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

The script creates a temporary Cargo home and target directory, then runs locked offline Cargo metadata checks, verifies that the Cargo graph is repository-local, checks formatting, runs Clippy with warnings denied, builds all targets, executes the tests, and runs the fixture inventory command. Temporary build outputs are removed when the script exits. Run the standalone `cargo build` command above afterward when you want to retain the binary under `target/`.

Cargo's offline setting prevents Cargo from fetching crates. It does **not** enforce process-level network isolation. P01 acceptance also requires repeating the gate in a runner that independently blocks network access and recording the isolation method. A local build pass alone does not accept P01 or prove desktop, security, or mail-protocol behavior. The current P01 gate state is recorded in [STATUS.md](STATUS.md) and [GATE_REGISTER.tsv](GATE_REGISTER.tsv); retain `PENDING` for checks that have not run.

## Desktop and release build status

There is no active desktop target yet. `autobins = false` in `Cargo.toml` means `src/bin/desktop.rs` is not built; it is a historical design reference, not an executable. There is therefore no command that currently builds or launches the Outlook-inspired desktop UI.

The next desktop work is P02, which requires an explicit native platform ABI decision before implementing a UI adapter. P03–P05 add message parsing, local storage, and offline mail workflow; P06 security approval and P07–P09 transport/provider passes gate any authenticated network behavior. P12 is the release/package pass. Follow each entry and exit gate in [PHASE_GATES.md](PHASE_GATES.md). Do not describe the current CLI as a usable mail client or claim unimplemented Outlook, provider, security, or groupware features.

## Troubleshooting

- **Cargo reports a lockfile or offline-resolution error:** stop and inspect `Cargo.toml`, `Cargo.lock`, and the offline graph check. Do not update the lockfile by fetching dependencies.
- **`rustfmt` or `cargo clippy` is missing:** use a host with those tools already provisioned; this build procedure does not download toolchains.
- **The binary is missing after `scripts/check-offline.sh`:** this is expected because the script deletes its temporary target directory. Run the standalone debug build to create `target/debug/open_mail`.
- **A desktop or mail feature is unavailable:** confirm its roadmap pass and gate have been accepted; the current executable is only the read-only inventory CLI.
