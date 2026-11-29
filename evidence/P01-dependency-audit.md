# P01 — dependency audit and offline scaffold

Baseline: 5561a006ae3370505f5905c34b327dcfd3ab727e.
Observed repository contained Cargo.toml declaring optional gtk4 0.10, src/bin/desktop.rs and read-only CLI. No Cargo.lock in baseline tree. The desktop source remains byte-identical as reference; only CLI is declared as active target. Cargo.toml has no external dependencies, .cargo/config.toml requests offline mode, minimal lockfile and scripts/check-offline.sh authored. Lockfile has not been generated or verified by Cargo.

Environment checks: command -v cargo and command -v rustc returned no paths; command -v cc and command -v pkg-config returned installed tools. No actual Cargo resolution, build or test run. All runtime and numerical/security qualification pending. Check script uses preinstalled Python standard library to inspect Cargo metadata and an isolated temporary cache; actual network isolation must be enforced by runner.

Decision: REVIEW, not ACCEPTED. No cryptographic library added. Review and qualify security/platform exceptions before linking; no homemade cryptography. Preserve MIT license. If P01 fails, fix only local graph/lockfile/code and rerun; never fetch dependencies or relax TLS. Evidence of commit/tree and toolchain execution must be recorded separately.
