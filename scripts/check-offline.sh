#!/bin/sh
# Run with a preinstalled Rust toolchain; no installation or network fetch.
set -eu
cd "$(dirname "$0")/.."
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT HUP INT TERM
export CARGO_HOME="$scratch/cargo"
export CARGO_TARGET_DIR="$scratch/target"
export CARGO_NET_OFFLINE=true
mkdir -p "$CARGO_HOME"
cargo metadata --offline --locked --format-version 1 > "$scratch/metadata.json"
# Python is a build/test host utility, not an application dependency.
python3 - "$scratch/metadata.json" "$PWD" <<'PY'
import json
import pathlib
import sys
metadata = json.loads(pathlib.Path(sys.argv[1]).read_text())
root = pathlib.Path(sys.argv[2]).resolve()
for package in metadata["packages"]:
    path = pathlib.Path(package["manifest_path"]).resolve()
    if package["source"] is not None or not path.is_relative_to(root):
        raise SystemExit("External Cargo dependency rejected: " + package["name"])
    for dependency in package["dependencies"]:
        source = dependency.get("source")
        local_path = dependency.get("path")
        if source is not None or not local_path or not pathlib.Path(local_path).resolve().is_relative_to(root):
            raise SystemExit("External or unresolved dependency declaration: " + dependency["name"])
print("Cargo graph: repository-local only")
PY
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo build --offline --locked --all-targets
cargo test --offline --locked --all-targets
cargo run --offline --locked --bin open_mail -- inventory fixtures
