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
  `xtc_publish_name` renders a random ID into a 41-byte name.
  `xtc_publish_backup` hashes the domain, one NUL and the channel.

Rust supplies allocation, argument conversion, JSON decoding, evidence
sets, locks, keys, external processes, ledger storage and file operations.
No K call retains a loan. The [ledger](coverage.csv) records partial
ownership per file. The binary and library use the same instrumented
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
return 255. The adapter retains process execution and durable receipt
publication.

## Unix publication stage

`xtc_publish_stage` keeps the request, ticket, first error, size,
written prefix, publication bit and creation mode in a seven-word
loan. Actions 0, 5 and 6 start creation, inspection and commits
directory creation. Action 1 completes the pending request. A prepared
stage waits for action 2 to install, 3 to replace the head or 4 to
abandon. Every request carries a new ticket. A stale response, excess
write count or attempt to reuse a terminal job returns 255.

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
