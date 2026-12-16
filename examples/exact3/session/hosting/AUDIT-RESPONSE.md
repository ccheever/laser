# Hosting audit response

The audit used 9103dc16d5. This pass merged through 31a620780c and
tested hosting commit e9e5c2c0eb with Laser 3214567e and Exact3
fa6a2bcc. All three source rows remain partial. The test rows retain
one replayed and two partial files.

## F1. Shared host edit interface

I reproduced the missing SesHostVisit, stale argument signature and
duplicate ses_host_link during native verification. Hosting now imports
SesHostVisit, SesHostLink and the shared link builder, and passes a u64
point to ses_host_argument. A positive result selects a one-based splice
slot within a page. Zero stops at the first shadow, and −1 requests
another page. The local alias function is ses_host_alias_insert. The
candidate completion and offer record now use ses_host_launch_complete
and SesHostingOffer to avoid two more collisions.

The first clean run of cfc3aac33a had 426 passes and 17 failures
in the linked suite. The extra failure exposed a stale snapshot.
`seeded_a_declaration_replay_of_an_argument_edit_is_refused` replaces
the saved splice with an undo barrier. The original adapter retained
a stale flag and panicked with “an inverse has a source splice”.
The corrected adapter stores the checkpoint at publication and
refreshes presence and the private argument flag before replay from
undo::argument_splice on just the new edit. Only the splice projection
crosses this boundary. Rust keeps inverse metadata. The K tests
test_ses_host_rewind and test_ses_host_visit_shadow cover matching,
missing, shadowed and high-point lookups. The native generator compares
the lookup and rewind against the reference Rust functions.

That run also failed to compile the negative control because
oracle/projections.tsv still constructed SesHostOffer (Rust E0422).
The control now constructs SesHostingOffer. Both errors were corrected
before the full rerun.

The clean clone ran `./check.sh library` with a nonexistent RUST_TREE
and no LANE_ROOT. The normal check uses the caller's RUST_TREE and the
live sibling lookup. Both standalone targets build. All six base files
match snapshot 007. STALE-BASE.tsv was absent, so I checked every
file against that latest snapshot directly. I replaced the slice
model with engine/api's model, dropping the unused EaCapabilityInfo and EaSource declarations.

## F2. Release keys above the checked multiplication boundary

M01 passed the old replay. test_ses_host_high_session now inserts
sessions 2^24 − 1, 2^24 and u64::MAX into one bucket, repeats the middle
key, finds the rows, grows the index, then shortens it. The Rust control
uses the original release_key and BTreeMap entry semantics. The generator
checks those inputs and generated keys. Replacing the wrapping multiply
with a checked multiply now fails `./check.sh mutant` and is a permanent
seed named “checked session hash”.

## F3. Preserve failing tests

Unexpected command failures write the full command and output to
`$CARGO_TARGET_DIR/hosting/failed-command.log`. The exception lists
failed or invalidated test names before its abbreviated tail. The
independent M01 run exited 1 and printed test_ses_host_high_session.
The normal run records the witnesses for each seed in
`evidence.json` under `rung2.fault_witnesses`.

## F4. Decisions at the Rust boundary

K checks the secure barrier before the driver polls readiness. The
driver passes the actual error status from held.ready() into
ses_host_reopen and propagates the refusal on its busy route.
test_ses_host_reopen_order checks secure, busy, unknown, scoped, in-place
and replacement routes. Rust still polls the carrier, validates the
candidate and supplies result.is_ok() and the two slots to
ses_host_replace. It also classifies Answered in project and serializes
Identity with serde_json::to_vec for byte comparison. coverage.csv and
research.md describe the remaining typed data and callback work.

## F5. Large journals and long events

Before the change, test_ses_host_long_history failed at the old turn
limit. Checkpoint prefixes, observations, secure cuts and edit points
are now u64. K publishes one event in a two-point window. The bridge
splits its digest input into ABI-sized pages. Later pages extend the
same hash and leave turns, release count, answer and cursor unchanged.
test_ses_host_digest_pages covers a zero intermediate hash and a
secure marker followed by additional bytes. test_ses_host_short_spans
checks short loans. The native differential crosses u32::MAX with
synthetic prior points and compares split inputs with Rust's digest.
The linked restored_routes test sends a long Press record through
17-byte pages and checks the resulting checkpoint. Production uses
u32::MAX-byte pages. No physical 4 GiB event or four-billion-entry
journal was allocated.

## Mutation samples

| Changed input | Refused | Sample |
|---|---:|---:|
| Release vectors | 40 | 40 |
| Replay | 16 | 16 |
| Operations | 16 | 16 |
| Hosts | 16 | 16 |
| Tables | 40 | 40 |

The initial hosts sweep missed a mutation that cleared the secure cut
after any ordinary event. test_ses_host_secure_prefix checks a normal
event and a reset after secure input. The initial tables sweep missed
two kind comparisons and three continuation bounds checks. The alias
test varies only kind, and the short-spans test varies buffer lengths
independently. The repeated samples refused all six. The sweeps used
two jobs, a focused Wasm replay and the three-arm replay for survivors.

The unchanged diagnostics, journal, names and paths samples retain
their original pins, input hashes and results. Of their 42 changes,
40 were refused. mutation-survivors.tsv explains the other two.
The manifest checks their earlier model hash and separately checks
the current assembly context. These are historical samples.

## Combined replay

`python3 -B oracle/join.py --dependencies --replay` passed 298 hosting
cases on each of four arms. This uses the lead assembler with waits,
carriers, jobs, editing/lines.lsrk, host_edits and hosting. The full
`python3 -B oracle/join.py --replay` stopped at the checks group's
`AssertionError: vendor/contract/syntax/members/test_steps.lsrk`.
Staging all of editing separately stopped at
`AssertionError: vendor/forma/edit/packet.lsrk`. Neither sibling was
modified. joined.json identifies the tested subset.

## Clean check

The default check exited 0 on macOS. Linux was not run here. Standalone Lean approved 314
sites with 117 residual per target. Native optimized,
native ASan/UBSan, Pilot and Wasm each passed 298 cases.
Both harvests matched all 230 journal vectors.
The native differential ran 1,000,000 iterations. Tests caught all 17
permanent mutations and all four candidate omissions. The negative
controls detected both omission and Rust substitution for every one
of the 53 direct K calls. The repository metadata check
timed out once and passed on retry.

| Package | Build | Passed | Failed | Ignored | Exit |
|---|---|---:|---:|---:|---:|
| exact-session | stock | 427 | 16 | 76 | 101 |
| exact-session | linked | 427 | 16 | 76 | 101 |
| exact-session-host-engine | stock | 14 | 0 | 0 | 0 |
| exact-session-host-engine | linked | 14 | 0 | 0 | 0 |

The two inventories and failure names match. The regression gate
passed and integrated remains false. These five owned cases failed
at Bun startup on both builds.

- `reader_a4_web_text_reads_retain_the_bound_value`
- `reader_a5_web_checkpoint_retains_the_request_body`
- `reader_b4_a_publication_reset_starts_a_reopenable_history`
- `seeded_real_carriers_keep_secure_typing_in_the_outer_journal`
- `web_carrier_keeps_secure_typing_out_of_the_outer_journal`

The remaining failures and original messages are in evidence.json.
Rung 2 covers three partial sources and one replayed test file
(2,656 original lines). Two partial test files remain at rung 0
(1,513 original lines). No file reached rung 3.
