# ADR 0004: local mailbox store proposal

- Status: **PROPOSED; implementation blocked until P03 is accepted**
- Date: 2026-11-29
- Scope: P04 local persistence design only; no code or on-disk format is approved by this proposal.

## Context

P04 needs durable local message bytes, mutable folder/flag state, search, and recovery. The repository policy prefers standard-library filesystem operations and requires immutable originals, account isolation, explicit crash behavior, and safe handling of untrusted paths. P03a–P03f are merged, but P03 remains in progress pending explicit maintainer acceptance. This is preparatory design, not authorization to implement storage before the parser contract is accepted.

## Proposed direction

Use an account-scoped directory store with opaque, fixed-format account and message identifiers. Never derive identifiers from Message-ID, sender, date, filename, or message content. Message IDs must come from an approved operating-system cryptographically secure random source; predictable fallback IDs are not acceptable. Until that adapter is approved and qualified, production ID generation is blocked.

Store each imported EML as immutable bytes in a non-overwriting create operation. Keep authoritative mutable folder/flag state in versioned metadata, separate from the EML; recovery must preserve this user state rather than reconstruct or discard it from parser output. Parser-derived display fields may be rebuilt from the immutable EML after validating the accepted parser contract. Search indexes are disposable and reconstructible from validated message data and authoritative metadata.

Stage files on the same filesystem in a private account directory, flush and sync staged file contents, then publish without replacing an existing message. Sync the containing directory where the supported platform permits it. Publish metadata through a staged atomic replacement. Since EML and metadata are separate publications, document the crash window and recover orphan EML/metadata conservatively; never silently delete records during recovery.

Validate each identifier as a strict single path component before constructing paths. Reject symlinks and non-regular files. Use directory-handle-relative no-follow operations if an approved platform adapter is available. Plain `std::fs` path checks have a path-substitution race; absent a reviewed no-follow boundary, constrain claims to a trusted user-owned directory and a documented single-writer model.

Begin with one process holding exclusive writer ownership for an account. A second writer must fail closed. Do not remove a lock merely because it is old; define owner validation and stale-lock recovery before implementation. Readers may consume only fully published metadata and immutable EML.

Backup must define a consistent point-in-time snapshot, coordinated with the exclusive writer lock, and validate all records and sizes. Restore should stage on the destination filesystem, validate before publication, use a documented no-overwrite/swap strategy, and preserve the previous store until the restored copy is accepted. If the supported filesystem cannot provide atomic whole-store publication, document the crash states and recovery path. Do not claim at-rest encryption.

## Proposed interfaces and first implementation slice

After P03 acceptance, introduce a `src/mailbox/` module with explicit operations for import, byte-exact retrieval/export, move, flags, search, validation/recovery, and backup/restore. Keep account credentials, transport, attachment saving, and remote synchronization out of P04. Define the metadata schema and migration policy before committing an on-disk format.

## Qualification required

Use temporary synthetic fixtures to test byte-exact import/export, no-overwrite collisions, account isolation, malformed or corrupted metadata, orphan records, interrupted publication, injected I/O failures, permissions, path substitution/symlinks, concurrent writer rejection, index rebuild equivalence, and backup/restore validation. Record filesystem and platform assumptions. Independent QA and security review are required.

## Decision blockers

1. Explicit P03 parser and metadata contract acceptance by the maintainer.
2. Approved and tested OS CSPRNG interface for opaque identifiers.
3. Reviewed no-follow filesystem boundary or explicit, narrowly scoped trusted-directory threat model.
4. Chosen versioned metadata encoding and migration/recovery rules.
5. Defined file and directory durability behavior on supported Linux filesystems, plus backup snapshot consistency and restore publication/recovery behavior.

## Consequences

This design avoids coupling folder changes to rewriting original EML and makes indexes rebuildable. Separate metadata and message publication requires explicit orphan recovery. Strong race-resistant path safety and durable opaque IDs may require narrowly reviewed system adapters; the implementation must remain blocked if those boundaries are unresolved.
