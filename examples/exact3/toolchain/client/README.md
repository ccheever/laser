# Client update and recovery

Run `./client/check.sh` from the toolchain root. The default compares
native results with the pinned source, runs three-arm and Wasm replay,
and checks that each targeted edit reports a wrong result. Use
`build` to build only the K library, `replay` to read the saved vectors
or `harvest` to regenerate them. The combined check runs the unmodified
Cargo cases through a disposable overlay. The adapter does not replace
the outer updater, enrollment or cache publication.

## Client loans

- `xtc_update_receipt` returns 0 for a new release, 1 for an exact
  match, 2 for a malformed saved receipt and 3 for a stale release.
  An equal sequence needs both the same signing time and digest.
- `xtc_update_age` writes age and lead into two unsigned words. Results
  0 and 1 distinguish ordinary from stale time. Result 2 rejects an
  applied release with the wrong pin before changing either word.
  `xtc_update_text` uses the two input string lengths plus 320 bytes.
  The returned byte count excludes unused capacity.
- `xtc_client_confirm` compares the held and named device and inode
  pairs. `xtc_client_step` advances the five-word drain cursor and
  returns one index to restamp or remove. A committed or renamed
  locked directory prevents rollback. The host owns the backing
  arrays of paths and handles, including entries awaiting restamps.
- `xtc_client_exchange` owns the finish and restore order. Give it
  nine private words and start with action 0. Return each operation's
  status with action 1 and the ticket in word 1. The host holds the
  displaced identity, errors by ticket and the one-shot commit guard.
  Only operation 13 disarms the guard. Codes 1 through 12 request the
  observations and effects in oracle/exchange_driver.rs. Completion
  returns 0. Word 3 selects success, saved files, changed contents,
  the original error, failed restoration or incomplete cleanup. Word
  4 identifies the error loan. Keep that error through later syncs.
  Invalid tickets or loans return 255.

## Trust metadata

`xtc_trust_bridge_head` compares both signed hashes and the sequence,
commit and target. An absent signed core hash always fails.
`xtc_trust_bridge_decode` consumes an object or a positional struct.
Provide one input-length byte buffer, 18 words and 64 digest bytes.
The output contains three string spans, counters and flags for both
options. Only status zero publishes it. Errors 1 through 4 preserve
Rust's precedence of malformed JSON, timestamp hash, key history and
targets hash. The release decoder is the same K function used in
transport. No second host call appears for those internal K calls.

`xtc_trust_bridge_encode` accepts domain, channel and root byte loans,
four counters, digests and key spans. A zero-length destination asks
for a reservation. A zero return refuses invalid root UTF-8 and 1
rejects a bad loan. An empty key list is encoded differently from
an absent one. Rust supplies the confined read and transfers fields
between the caller's TrustState and the K loans.

The [case audit](oracle/case-replay.json) shows which operations each
of the eight client integration tests reached. The exchange oracle
runs the original finish and restore bodies with scripted file operations
and retains every distinct transcript from four initial identities
and all 17-bit failure masks. These are simulated failures. They do
not simulate a power cut on a physical disk.

## Loading a saved trust state

With four zeroed u64 words and 64 text bytes, start `xtc_state_load`
with event zero. Operation 1 requests the storage group's optional
confined read. Word 1 gives the cap. Words 2 and 3 give the byte
lengths of the path and invalid-file code in the text loan. Keep the
app handle alive until the read returns. Report 1 for missing, 2 for
a read error and 3 for file bytes. The terminal decision is 0 for
absence, 2 to propagate the saved failure or 3 to decode. A second
completion or a malformed loan returns 255. `xtc_state_reason`
writes the reason selected by the codec. The adapter keeps the Rust
TrustState and its backing vectors for unported callers.

The live oracle compares the public load function and the driver with
the same confined read on Unix. Thirteen observations include missing
directories, a directory at the leaf, symlinks, bad bytes and valid
state padded to 32,767, 32,768 and 32,769 bytes. The controlled
oracle captures the requested path, code and byte cap before returning
an injected answer. The existing codec replay checks the decoded state.
