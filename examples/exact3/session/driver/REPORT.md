# Hostless driver audit rerun

Both assigned rows are at rung 2. The implementation has 623 Rust lines
and remains partial. The test file has 972 lines and is replayed. The
other rungs have zero files and lines. The two rows occur once in the
session group inventories. The full audit response is in AUDIT-RESPONSE.md.

## What changed

K now owns empty-list message selection, paged edit distance and ranking,
the streamed clock, 64-bit publication counts and command positions
across loans. These extend the cursor, event state, diagnostic slots,
HTTP stream and hit selection. The installed driver calls the landed
checks and launch providers in a single native archive. The portable
control compiles the adapter itself. Both audit bypasses now fail at
their individual ignored-answer checks.

## Verification

The run used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 and
rustc 1.100.1 on Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The environment and executable agree. COMPILER.md still lists a
different hash in the heading. Every new result uses the executable.
Vendor comparisons passed against the newest base snapshot, 007.

| Check | Result |
|---|---|
| Lean native64 and wasm32 | 212 approved and 91 residual per target |
| Frozen primitive observations | 40 layout and 51 private |
| K replay | 284 passed per optimized, sanitized, interpreter and Node Wasm run |
| Differential generation | 16 comparisons with 1,000,000 inputs each |
| Rust Debug quoting | 1,112,064 scalar cases and a 1 MiB boundary |
| Targeted changes | 152 rejected by completed tests |
| Operator sweep | 275 of 280 rejected, five equivalent, zero timeouts |
| Binding and caller controls | 41 skips, 41 substitutions and 41 changed adapter observations |
| Repository gate | All seven budget categories, 22 cap tests, issue format and 2,475 references passed |

The first sweep accepted 20 changes. New witnesses rejected 15 of those.
The five equivalence arguments are in mutation-survivors.tsv. The
manifest covers every file's vectors, implementation, providers,
scripts and observed results. The final K-only run passed without
RUST_TREE. The first repository check hit the reference-check deadline
at 60.01 seconds. The retry passed in 42.65 seconds.

The median over 11 layout samples of 350,000 calls was 424,333 ns for
K and 393,292 ns for Rust. Both used 1,680 bytes of input and zero
extra heap per call. The control median was 393,250 ns. These timings
apply only to the layout predicate.

## Clean-checkout comparison

The complete check ran at bfaf2f1ea5 in a clean local clone with the
lane's Cargo cache. It exited 0 after 15 minutes 8 seconds. The 32
harvest records were identical to the committed vectors on both runs.
The two unfiltered packages had matching pass, failure, ignore and
child counts and identical lists of failing tests. All four Cargo
test commands exited 101. The evidence records check_passed true
and rung3_passed false.

| Suite in each run | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Driver subset | 18 | 1 | 0 |
| exact-session including driver | 427 | 16 | 76 |
| exact-session-verify | 114 | 6 | 16 |


## Blockers

* The public reader requires a caller-supplied FnOnce returning an
  arbitrary T. On the pinned compiler, checking repro/reader.lsrk
  reports LSR0105 because a function parameter requires a private
  function. K uses a private operation for the closed reply filter.
  Rust retains the generic result, Step and Answer payloads, backing
  allocations, traversal of authored attributes, fault lock, service
  calls, filesystem operations, hashing and thread join.
* The original Notes assertion at test_driver_tests.rs line 734 expects
  three successes. The pinned fixture runs four. Five web cases cannot
  launch Bun. Other failures include CLI replay, selection, records,
  app fixtures, properties and inventory checks. The tests and fixtures
  are unchanged. See evidence.json for names, statuses and diagnostics.
* The checks group's stale Contract member is refreshed in scratch only.
  The lead's separate 17-group join stops on editing's stale Forma packet
  after 49 shared record checks. Further sibling conflicts are in NOTES.md.
  This wider join is independent of the driver, checks and launch archive.

The size regression uses high counters, forced small loans and real
page boundaries. It does not allocate a multi-gigabyte input. Available
memory and general quadratic edit-distance cost remain practical limits.
