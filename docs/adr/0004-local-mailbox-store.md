# ADR 0004: local mailbox store proposal

- Status: **PROPOSED; implementation blocked until P03 is accepted**
- Date: 2026-11-29
- Scope: P04 local persistence design only; no code or on-disk format is approved by this proposal.

## Context

P04 needs durable local message bytes, mutable folder/flag state, search, and recovery. The repository policy prefers standard-library filesystem operations and requires immutable originals, account isolation, explicit crash behavior, and safe handling of untrusted paths. P03 remains in progress, so this is preparatory design, not authorization to implement storage against unsettled parser metadata.

## Proposed direction

Use an account-scoped directory store with opaque, fixed-format account and message identifiers. Never derive identifiers from Message-ID, sender, date, filename, or message content. Message IDs must come from an approved operating-system cryptographically secure random source; predictable fallback IDs are not acceptable. Until that adapter is approved and qualified, production ID generation is blocked.

Store each imported EML as immutable bytes in a non-overwriting create operation. Keep mutable folder/flag state in versioned metadata, separate from the EML. Metadata may contain parser-derived fields but must be rebuildable and must not replace the original bytes. Indexes are disposable and reconstructible from validated metadata.

Stage files on the same filesystem in a private account directory, flush and sync staged file contents, then publish without replacing an existing message. Sync the containing directory where the supported platform permits it. Publish metadata through a staged atomic replacement. Since EML and metadata are separate publications, document the crash window and recover orphan EML/metadata conservatively; never silently delete records during recovery.

Validate each identifier as a strict single path component before constructing paths. Reject symlinks and non-regular files. Use directory-handle-relative no-follow operations if an approved platform adapter is available. Plain `std::fs` path checks have a path-substitution race; absent a reviewed no-follow boundary, constrain claims to a trusted user-owned directory and a documented single-writer model.

Begin with one process holding exclusive writer ownership for an account. A second writer must fail closed. Do not remove a lock merely because it is old; define owner validation and stale-lock recovery before implementation. Readers may consume only fully published metadata and immutable EML.

Backup and restore should copy to a staging location, validate all records and sizes, then publish the restored store as a unit while preserving the previous copy until validation succeeds. Do not claim at-rest encryption.

## Proposed interfaces and first implementation slice

After P03 acceptance, introduce a `src/mailbox/` module with explicit operations for import, byte-exact retrieval/export, move, flags, search, validation/recovery, and backup/restore. Keep account credentials, transport, attachment saving, and remote synchronization out of P04. Define the metadata schema and migration policy before committing an on-disk format.

## Qualification required

Use temporary synthetic fixtures to test byte-exact import/export, no-overwrite collisions, account isolation, malformed or corrupted metadata, orphan records, interrupted publication, injected I/O failures, permissions, path substitution/symlinks, concurrent writer rejection, index rebuild equivalence, and backup/restore validation. Record filesystem and platform assumptions. Independent QA and security review are required.

## Decision blockers

1. P03 parser and metadata contract acceptance.
2. Approved and tested OS CSPRNG interface for opaque identifiers.
3. Reviewed no-follow filesystem boundary or explicit, narrowly scoped trusted-directory threat model.
4. Chosen versioned metadata encoding and migration/recovery rules.
5. Defined file and directory durability behavior on supported Linux filesystems.

## Consequences

This design avoids coupling folder changes to rewriting original EML and makes indexes rebuildable. Separate metadata and message publication requires explicit orphan recovery. Strong race-resistant path safety and durable opaque IDs may require narrowly reviewed system adapters; the implementation must remain blocked if those boundaries are unresolved.
