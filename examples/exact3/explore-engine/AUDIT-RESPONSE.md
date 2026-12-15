# Response to the independent explore-engine audit

The audit reviewed aa1a78cb3 and found gaps in a partial port. I kept
the five production rows partial. All 24 Rust file paths and line counts
match the pinned source tree and each occurs once across the coverage
tables. The current compiler pin and test counts come from evidence.json.

## F1 and F2. Mutations and edge cases

oracle/edges.lsrk now belongs to the same join as the Rust snapshots
in the main three-arm suite, targeted edits, Wasm and sampled subsets.
The first seven new tests for the incorrect results below ran before
the production changes and all seven failed. Their names start with
test_ee_audit_. All seven passed after the fixes.

| Mutation | Test or implementation change |
|---|---|
| M1 | audit_config exercises app 9 and 10, policies 1 and 2, and zero. |
| M2, M10 | audit_utf8 checks invalid UTF-8 in either argument of both formatters, including surrogate and overlong sequences. It also checks a short text loan and exact fit. |
| M3 | names checks a+65535 and a65536. |
| M4, M5, M13 | names and audit_scalars exercise invalid input, ASCII, two-, three- and four-byte scalars, including a€ and an incomplete scalar. |
| M6 | frontier checks invalid app 10. The Rust BFS cases include app 9. |
| M7 | arm and arm_reissue vary serial and due time independently. |
| M8 | The insertion shift was removed. publication and directory_runs check ordering at publication, duplicate replacement, and reverse insertions crossing run boundaries. |
| M9 | audit_wrap checks the increment before and at u64::MAX. Changing the wrapping operator to a checked add fails this test. |
| M11 | slots_ includes the exact signed minimum. |
| M12 | gate_ exercises the lifecycle cutoff on the explorer alphabet. |

The first 56-fault sample found nine further gaps. All nine were given
tests and targeted edits. No sample was dismissed as an equivalent edit.

| File and original lines | New test | Behavior |
|---|---|---|
| prepared 25, 74, 87 | decode_boundaries | Empty TOML event capacity, unknown tag text, exact and one-short schedule scratch |
| bfs 43, 54 | frontier_loans | Exact and one-short observation size with zero and nonzero capabilities |
| host 119, 181 | directory_invalid | Slot prefix, output length and malformed control spans |
| subject 139 | dispatch_visibility | Retirement, lifecycle and the adjacent create tag with no sender |
| check 48 | report_preview | Distinguish the queued verdict from the final synchronous action |

## F3. Rust answers without K calls

The generated Rust bindings in scratch now report a marker once per
function per test binary after the native function has returned success.
Cargo captures these via --show-output. oracle/calls.py checks the
adapter log before comparing test names or considering exit status.
The required set covers all five modules and the live model. The negative
control substitutes the actual stock suite log, where every original
body returns the Rust answer. The same guard must reject it. Dropping
each required marker separately also has to fail. The pre-change log
with matching outcomes but no markers failed this guard. The observed
set and negative controls are recorded in rung3.call_guard.

This detects bypass independently of the six stock census failures.
The instrumentation is confined to the generated test bindings.
It establishes execution, while the differential tests check results.
Rust still does the work named in coverage.csv. No adapter uses serde
derives to replace a K parser.

## F4. Checkpoints and refusal text

ee_decode_schedule now publishes canonical checkpoint spans for tag 15
instead of returning -100. It uses the K model's checkpoint parser,
validator and writer. A negative return locates the public diagnostic
in scratch words 5 and 6. The Rust adapter decodes those bytes, including
the offending tag, and no longer formats a numeric error. It still uses
the model constructor to reconstitute private DurableState fields from
the validated output.

audit_restore checks a checkpoint with state followed by Drain.
audit_error and decode_boundaries check the exact unsupported-header
and unknown-tag messages. The generated comparison uses the original
Schedule::from_text for one million inputs. It checks command fields,
image text and error text. The grammar also includes mixed line endings,
Unicode whitespace, missing fields and malformed checkpoint bytes.

## F5. TOML capacity

ee_findings now takes event and text loans from the caller. Insufficient
capacity is distinct from a malformed document. audit_toml exercises
a valid 600-byte document and reads the name. The generator checks
large comments, nesting, decoded Unicode, multiline strings and invalid
documents against toml::Value. Only the pinned 424-byte literal has a
statically sized caller. Exact TOML error strings for hypothetical
replacement documents remain outside the public catalogue evidence.

## F6. Malformed state keys

ee_state_key checks the trailing NUL before taking the prefix. audit_key
checks that unterminated abc returns zero and leaves a canary intact.
The terminated sequence produces exactly abc. bad_text_key_loan
also checks an empty input, multiple commands and a short destination.

## F7. Short loans and growth

audit_end, audit_activity and audit_timer require an ordinary false
result for a short loan. They also check exact fit. The queue is a
growable ring. Sorted runs replace per-insertion shifting for settlement
and ticket storage, and full scans for controls. Run growth, wraparound,
FIFO preservation and directory lookup have direct K tests. The separate
storage probe checks every lookup and pop through 20,000 entries.
See research.md and oracle/scaling.csv for bounds, timings and commands.

## F8. Reproduction time

check.sh no longer consults a lane path. It takes its tools and trees
from the environment. The oracle shares the host-dev Cargo profile
with the reference suite and locates libraries from Cargo JSON. This
removes a second build of the Rust test graph. Once immutable answers
agree, Cargo, the seeded sample and the main K checks can overlap.
The wrapper waits for both child processes even after an error. The
Rust test sources and fixture bytes are compared with the pin. The
six vendored base files are checked against snapshot 006 and committed
digests. The three stale files were number, radix and the TOML reader.

### Recorded runs

The complete check took 13m31.784s with existing artifacts. A standalone
Git export of the crate at 004b632f9 with empty Cargo target and Laser
cache directories, no sibling K sources and the lane variables unset
took 16m02.835s. It used the existing offline Cargo registry. The two
runs wrote byte-identical evidence.json. Both completed within the
audit's approximate 45-minute window on this Linux host. Shared load
varies and neither duration is a guarantee for another machine.

All 294 cases passed on native O3, forced ASan/UBSan, Pilot and Wasm.
The generator matched Rust on a million cases per exercised entry. All
103 targeted edits produced test failures. The 56 sampled changes were
refused with zero timeouts, including two invalid range edits. The
adapter produced 58 distinct return markers including all 42 required
by the guard. The Rust-only experiment failed that guard as intended.

Both complete checks exited 1 at integration. Stock and adapter each
returned 101 with 95 tests passing, the same six census failures and
one ignored case. The recorded names and diagnostic excerpts agree.
Cargo metadata found no dependent. The five missing K operations still
give LSR0102. See research.md for the affected regions in each file.
No row claims complete implementation or rung 3.
