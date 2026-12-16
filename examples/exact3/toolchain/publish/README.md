# Release publisher

Run `./publish/check.sh` from the toolchain directory. The pinned Rust
package supplies public types and SHA-256 results. The harness lifts the
private predicates from the source pin. For command dispatch it retains
the original arm patterns and guards and records the selected operation
without executing the command. The unmodified Cargo tests separately
exercise the application through the [scratch adapter](oracle/publish_overlay.py).

## Operations

* `xtc_publish_step` borrows concatenated UTF-8 arguments and their
  exclusive u32 ends. A zero tag selects usage. Tags 1 and 2 initialize
  trust, 3 and 4 rotate the root, and 5 backs up a ledger. The second of
  each pair takes an explicit freshness policy. Tags 6 and 7 repair a
  head without and with a pack. Tags 8 and 9 add a trust bridge.
  Tags 10 and 11 publish or withdraw. Tags 12 and 13 add the bridge.
  The six-argument positional form also accepts a flag-like pack name.
* `xtc_publish_freshness` distinguishes unknown mode, automated and
  signed-head. For a known mode zero seconds refuses. `xtc_publish_main`
  returns the exit status and a length for the Windows refusal. Only the
  Unix binary ran here. The Windows branch uses supplied platform flags.
* `xtc_ledger_line` returns the frame length including LF, or zero at
  truncation or overflow. The caller offers at most the first 513 bytes.
  `xtc_ledger_accept` checks contiguous sequences and target continuity.
  `xtc_ledger_next` returns zero at exhaustion.
* `xtc_publish_clock` clamps the bridge time to the signed release time.
  `xtc_publish_floor` compares the two domain and channel pairs, then root,
  targets, timestamp and time. The four counters and two or three digests
  on each side are borrowed. An absent timestamp hash permits an equal
  counter. Refusal leaves both inputs intact.
* `xtc_qualify_command` distinguishes artifact records from commands
  with exit codes. `xtc_qualify_hex` requires exact lowercase hex.
* `xtc_qualify_legs` accepts the hourly status, the number of commands
  not started, the failed, skipped, awaited, refused and passed counts,
  and one K execution result per command. Give each unit a row of four
  u32 offsets for its start and end and its scope's start and end. The
  record supplies a single OS and architecture. K sorts the ordinals
  by unit and scope and refuses empty units and duplicate tuples. Discard
  the entire order on failure. The adapter materializes the public set
  only on success.
* `xtc_publish_name` renders a random ID into a 41-byte name.
  `xtc_publish_backup` hashes the domain, one NUL and the channel.

Rust supplies allocation, argument conversion, JSON decoding, cross-platform
coverage checks, locks, keys, external processes, ledger storage and file operations.
No K call retains a native pointer. The [ledger](coverage.csv) marks
src/origin.rs complete at rung 2. The other production files remain
partial. The binary and library use the same instrumented
archive in scratch. No shipping package or test source is changed.

## Evidence

The [six separate tests](oracle/case-replay.json) must each enter an
operation in this group. The original suite skips populated ledger
loading, stage naming and binary startup. The [standalone check](evidence.json)
covers these with boundary values, seeded inputs and direct reference
comparisons. The private K test checks malformed loans and sentinels.
The [sampled sweep](oracle/mutation-sweep.tsv) uses six edits per source
at seed 1. Regenerate it with `./publish/oracle/sweep.sh`.

## Signer trust receipt

`xtc_publish_receipt` writes exactly 225 bytes. Four big-endian counters
precede the domain and channel digest, root and targets digests, one
presence byte, a timestamp digest or 32 zeroes, and lowercase SHA-256
of the signed trust bytes. The caller retains ownership of all inputs.

`xtc_publish_covered` validates the optional field before inspecting the
signer state. A malformed receipt returns 2. An absent or regressed
signer, a changed identity or conflicting equal-sequence hash returns 3.
An advanced floor returns 0, which requires a new backup. An unchanged
floor returns 1 only when the signed bytes also match. Bad host loans
return 255. The host runs the process. K orders both receipt installs
and directory sync.

## Unix publication stage

`xtc_publish_stage` keeps the request, ticket, first error, size,
written prefix, publication bit, mode, generation and role in a nine-word
loan. Actions 0, 5 and 6 start creation, inspection and commits
directory creation. Action 1 completes the pending request. A prepared
stage waits for action 2 to install, 3 to replace the head or 4 to
abandon. Every request carries a new ticket. A stale response, excess
write count or attempted reuse of a terminal job returns 255.
Drop on an already consumed lease returns no operation. K checks the
file and name generations through [the shared lease](../shared/lease.lsrk).
The Rust shim passes the requested syscall result back with its ticket.
The check tries both skipping and replacing each call to xtc_publish_stage,
xtc_publish_name and xtc_stage_text. A wrong result must fail the
corresponding operation or argument assertion.

Operations 1 to 5 request entropy, exclusive no-follow creation,
write, file sync and close. On a short write K advances the prefix.
An interruption retries the same prefix. An ordinary error requests
unlink before close. At operation 13 the caller owns the prepared
name. Operations 6 and 7 rename into the supplied directory or over
the head. Only the latter requests directory sync at operation 8.
Operation 9 unlinks the old name even after rename, preserving the
earlier result. Operation 10 inspects without following links. Operations
11 and 12 create and open the commits directory. The platform bridge
translates the raw flags, handles and error values. K selects modes
0644 and 0755. The publish bit remains set after a failed directory
sync. A subsequent attempt must reopen the visible head.

The pinned Rust source and K adapter run with the same controlled
operations and with real Unix files in separate temporary directories.
See [controlled completions](oracle/stage_host.rs) and
[live comparisons](oracle/live_stage.rs).

## Signer ledger receipts and backup confirmation

`xtc_backup_receipt` writes a big-endian length and 64 lowercase
SHA-256 digits into a 72-byte loan. Start `xtc_backup_check` with
two zeroed words and event 0 for a missing receipt, 1 for a failed
read or 2 for saved bytes. Keep the ledger and receipt immutable.
Operation 4 requests the signature at the zero-based index in word 1.
Operation 5 requests a hash observation for the prefix length in word 1.
Reply with the requested operation. K hashes exactly that prefix.

Status 1 means the backup covers the current ledger. Status 0 requires
another backup, including when a legacy signature matches one row.
Status 2 rejects a malformed receipt and 3 rejects a ledger behind
its backup. Status 255 rejects an invalid operation or loan. The caller
still checks the trust receipt even when the ledger needs a fresh backup.
Use a fresh job for each check.

After a successful backup process, `xtc_backup_ack` rejects truncation,
an oversized response and invalid UTF-8 anywhere in the output. It
matches a whole line after trimming Unicode whitespace at both ends.
The host drains excess output and waits for the process.
After acknowledgement, xtc_receipt_install requests private staging,
persistence and directory sync before observing completion. The comparison includes
the exact prefix observed, both receipt encodings, line endings, invalid
bytes following an otherwise good line and 65,535 to 65,537 output bytes.

## Shared state and callbacks

The [shared interfaces](../EXPORTS.md) describe each field and its
lifetime. The following operations are linked in the scratch publisher.

* `xtc_signer_load` and `xtc_signer_name` sequence acquisition and
  check the public key. The signing object stays in Rust.
* `xtc_publish_lookup` scans authenticated ledger rows newest first.
  `xtc_publish_frame` appends a signed head and one newline.
  `xtc_publish_durable` requires successful staging and sync, or three
  successful syncs in recovery, before head exposure.
* `xtc_trust_step` keeps the old floor and signed bytes together until
  sync succeeds. The signature operations still use ring.
* `xtc_publish_held` compares the full observed size and reads only
  a candidate of the right size. `xtc_publish_staged` orders observation
  and rename. Only a successful replacement can print a notice.
* The record and page drivers select current or stored bytes, then
  install the immutable pages before switching the catalog head.

The controlled comparisons use scripted signing and file completions.
The 16 live Unix pairs separately exercise the publication stage.
The three stage bindings each have both omission and substituted-answer
controls. These checks do not fill missing calls in the original suite.
