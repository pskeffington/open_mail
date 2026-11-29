# ADR 0004: local mailbox store proposal

- Status: **PROPOSED; implementation blocked until P03 is accepted**
- Date: 2026-11-29
- Scope: P04 local persistence design only; no code or on-disk format is approved by this proposal.

## Context

P04 needs durable local message bytes, mutable folder/flag state, search, and recovery. The repository policy prefers standard-library filesystem operations and requires immutable originals, account isolation, explicit crash behavior, and safe handling of untrusted paths. P03a–P03f are merged, but P03 remains in progress pending explicit maintainer acceptance. This is preparatory design, not authorization to implement storage before the parser contract is accepted.

## Proposed direction

Use an account-scoped directory store with opaque, fixed-format account, generation, and message identifiers. Never derive identifiers from Message-ID, sender, date, filename, or message content. The recommended CSPRNG candidate is Linux `getrandom(2)` behind a small reviewed wrapper, not the currently unqualified OpenSSL package. This is a recommendation, not approval. For a 128-bit identifier, request exactly 16 bytes with blocking readiness semantics, handle `EINTR` and short reads, and fail on a zero-byte return. Bound request sizes, discard partial output on error, and provide no predictable fallback. A future UI must keep any potentially blocking randomness request off the GTK main thread.

Store each imported EML as immutable bytes in a non-overwriting create operation. Keep authoritative mutable folder/flag state in versioned metadata, separate from the EML; recovery must preserve this user state rather than reconstruct or discard it from parser output. Parser-derived display fields may be rebuilt from the immutable EML after validating the accepted parser contract. Search indexes are disposable and reconstructible from validated message data and authoritative metadata.

### Proposed on-disk layout (not approved)

The proposal uses an account root containing a lock file, a regular-file `CURRENT` pointer, and a `generations/` directory. Each generation contains `messages/`, `metadata/`, and rebuildable `indexes/` directories. EML, authoritative metadata, and indexes all live inside the active generation. Proposed directory mode is 0700; proposed EML, metadata, lock, `CURRENT`, and staging-file mode is 0600. File encodings, exact metadata schema, and migrations remain undecided. A fixed-format 128-bit generation identifier is 32 lowercase hexadecimal characters; `CURRENT` contains exactly that identifier followed by one LF and no other bytes.

The trusted application-data directory must be established and validated before opening the account root; its exact XDG/default path policy remains a decision blocker. Resolve it from a trusted user-directory handle, traverse every path component without following symlinks, and verify ownership and that no untrusted group/other write permission can alter the path. The process then pins the account-root directory handle. Every directory component, including `generations/` and the selected generation, is opened relative to an already pinned parent handle with directory-only and no-follow flags. The initial account root must be verified as owned by the current user and private (mode 0700 or stricter). `CURRENT` must be opened without following symlinks, checked as a regular owned file with no group/world write bits, read with a strict bound, and rejected if its exact syntax does not match. Readers read `CURRENT` once, open the selected generation relative to the root handle, and retain that generation handle for the operation.

### Proposed publication and recovery protocol

- **Acquire writer lock:** Open or create the private account root relative to the trusted application-data handle, verify owner/mode, then open or create its lock file without following symlinks. Verify the lock file is a regular owned file with safe mode, then acquire the kernel-released exclusive lock.
- **Initialize:** While holding that lock, if the account is new, create `generations/` and an initial empty generation through directory-relative no-follow operations. Sync the directory hierarchy, then publish `CURRENT` as a complete synced file with no-overwrite semantics and sync the account root. If `CURRENT` is absent but store data already exists, fail closed into recovery; never overwrite an existing valid account root. A failed sync after pointer publication has an indeterminate result.
- **Resolve active generation:** While holding the lock for writes, open and strictly validate `CURRENT`, then open that generation relative to the pinned root handle. Resolve it once per operation; all imports and updates target this pinned active-generation handle. Read-only operations also resolve `CURRENT` once and retain the opened generation handle.
- **Import EML:** In the active generation's `messages/` directory, create a same-directory staging file exclusively without following symlinks, write the original bytes, sync it, publish the final `.eml` name atomically without replacement, then sync the directory. Never modify a published EML.
- **Initial metadata:** After the EML is durable, create a same-directory metadata staging file exclusively without following symlinks; write and sync the complete authoritative folder/flag record; publish it atomically without replacement; then sync the metadata directory. A collision never replaces an existing message or record. Readers treat the final metadata record as the visibility record and never read staging files.
- **Metadata updates:** For later folder/flag changes, write a complete replacement to a same-directory staging file created exclusively without following symlinks, sync it, atomically replace the old metadata record, then sync its directory. Readers see either the prior complete record or the new complete record.
- **Recovery:** If a crash leaves EML without metadata, preserve and report the orphan for explicit recovery or adoption; never silently delete it or infer mutable user state from parsed content. If metadata refers to missing or invalid EML, fail closed and report the record for recovery. Incomplete staging files are never treated as records. Under the writer lock, recovery reports and preserves them for explicit disposition; it must not delete them based only on a filename or age. An import is not acknowledged as durable until EML, initial metadata, and the relevant containing directories have been synced.
- **Indeterminate durability:** If a rename succeeds but the following directory sync fails, the mutation may or may not survive a crash. Return an indeterminate result; do not blindly retry initialization/import/update/restore or remove related data. Re-read and validate state under the writer lock, then use the recovery procedure before accepting new writes.

### Proposed filesystem and writer boundary

For race-resistant containment, prefer a narrowly scoped Linux directory-handle shim over repeated `std::fs` path checks. Pin the private account-root handle and open every component relative to an already pinned parent using `O_DIRECTORY|O_NOFOLLOW` (or equivalent); validate each identifier as a strict single path component and reject symlinks and non-regular files. Keep the shim limited to root-relative open, exclusive staging creation, no-replace publication, atomic replacement, file/directory sync, and writer-lock operations. This is not an approved ABI; implementation and threat model require independent review. A same-user process with write access remains inside the stated trust boundary.

Use an account-root lock file that is opened without following symlinks, checked for owner/mode, and locked exclusively with a kernel-released advisory lock. A second cooperating writer must fail closed. The lock file may remain after process exit; lock ownership is kernel state, so do not treat file age as evidence of a stale lock or delete it during recovery. Readers consume only fully published metadata and immutable EML from a generation handle resolved once from `CURRENT`.

### Proposed backup and restore protocol

Backup holds the exclusive writer lock for a consistent point-in-time snapshot, copies the active generation message and metadata records, validates all records and sizes, and syncs the staged backup before publishing it without replacement. Disposable indexes may be omitted and rebuilt after restore. Do not claim cryptographic integrity until an approved hash facility is qualified, and do not claim at-rest encryption.

For restore, hold the account writer lock, stage and validate the complete restored generation under `generations/` on the destination filesystem, sync its files and directories, publish the generation directory without replacement, and sync `generations/`. Then write the strict `CURRENT` contents to an exclusive same-directory staging file, sync it, atomically replace `CURRENT`, and sync the account root. If the pointer replacement succeeds but the root sync fails, report an indeterminate result and retain both generations until recovery validates which generation is current. Readers retain the generation directory handle they opened; after a successful pointer switch, new readers select the new generation and existing readers may finish on the old one. Keep old generations; garbage collection and retention require a separate policy. This layout remains a proposal, not an approved on-disk format.

## Proposed interfaces and first implementation slice

After P03 acceptance, introduce a `src/mailbox/` module with explicit operations for import, byte-exact retrieval/export, move, flags, search, validation/recovery, and backup/restore. Keep account credentials, transport, attachment saving, and remote synchronization out of P04. Define the metadata schema and migration policy before committing an on-disk format.

## Qualification required

Use temporary synthetic fixtures to test byte-exact import/export; no-overwrite collisions for EML and initial metadata; old-or-new complete metadata after interruption; account isolation; malformed or corrupted metadata and `CURRENT`; orphan/staging records; injected failures around every write, sync, rename and pointer switch; indeterminate-result recovery; owner/mode and path substitution/symlink checks; concurrent writer rejection and kernel lock release; index rebuild equivalence; backup snapshot consistency; and restore validation/rollback. CSPRNG tests inject bounded requests, short reads, `EINTR`, zero returns, and failures; discard partial output and do not assert deterministic random output. Record filesystem and kernel assumptions. Independent QA and security review are required.

## Decision blockers

1. Explicit P03 parser and metadata contract acceptance by the maintainer.
2. Maintainer/security approval and independent qualification of the OS CSPRNG wrapper; `getrandom(2)` is the recommended candidate, not an approval.
3. Maintainer/security approval and independent review of the directory-handle/no-follow shim, or approval of a narrowly scoped trusted-directory threat model.
4. Chosen versioned metadata encoding and migration/recovery rules, including authoritative user state versus rebuildable parser data.
5. Defined file and directory durability behavior on supported Linux filesystems, writer-lock/crash rules, backup snapshot consistency, restore publication/rollback, generation retention, staging-file disposition, and how the trusted application-data root is established.

## Consequences

This proposal avoids coupling folder changes to rewriting original EML and makes indexes rebuildable. Separate metadata and message publication requires explicit orphan recovery. A generation pointer can make restore publication atomic while retaining the prior store, but introduces a proposed layout and retention policy that must be decided before implementation. Race-resistant path safety and durable opaque IDs require narrowly reviewed system adapters; the implementation remains blocked until those boundaries and P03 acceptance are recorded.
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
