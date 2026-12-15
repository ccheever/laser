# Engine host study

The first 44 cases pair each verdict with both checkpoint outcomes.
They isolate the Rust host admission predicate. An actual session trace
is required for replay, typing and publication ordering. The K predicate
uses the unchanged engine API verdict table.

The scratch observer redirects send calls only in copies of the test
modules to log state on both sides of the original implementation.
The observer is removed before integration. 92 transitions from 14 cases
cover both field policies, a second client, a bad journal injection,
commit and reply refusals, cancellation, retry and reminting.
The C ABI borrows five words per host. K controls append, reset, presentation
and candidate validation. Rust executes requests and retains foreign
Reply and Scroll objects, scene, descriptors, app snapshots and diagnostic payloads.
The exact-session port has no client, edit or embed implementation here.
The adapter calls the foreign crates for these operations. The journal now calls the session host’s host_admits for delivery verdicts.
The checkpoint comparison stays in se_journal.

## State and transfer

The K journal stores text and verdicts in caller-provided arrays and
retains foreign payloads by number. An owner built with --owner
produces a host::Session whose NonNull pointer fails Rust's Send bound.
The slice version needs a separate allocation request, but it can cross
that boundary safely. Temporary slice loans used for comparisons needed
explicit lexical blocks before reusing a test buffer. The lane blockers
file has both reproducers. All persistent K state uses fixed-width words.
There are no shared plain record declarations to import. Joined private
helpers reuse the engine API verdict table, host revision hash, diagnostic
SHA implementation and base 004 UTF-8 code unchanged. The hash used by
se_preimage is host_revision. Its source file also declares host_apply,
which needs the host build file for host_boundary. Both are joined to
avoid unresolved calls even outside the paths used by this port.

The file effects in effects.lsrk issue open, read-next, read-file and
pop requests. Tests include a high byte in a filename, an empty stack,
the .forma dotfile, ignored .exact directories and a nested directory
whose own name ends in .forma. The revision path uses host_design,
host_revision_request, host_read_failure and host_revision at run time.
The carrier performs the OS reads and holds open handles. The host
stage file and diagnostic SHA implementation are unchanged files from
e1c90be60. The other 11 joined vendor files match 57ddbe47c. The
newer stage code in 57ddbe47c
calls base_json_number from base 003, absent in 004. The earlier file
provides the same manifest helpers against this join. Its stage-file
protocol is outside the engine interface.

The old carrier encoded missing clock readings with all bits set.
That was also a possible f64 payload. The presence span is now separate
from the bits. A private test replays the all-ones value and a missing
clock event consecutively, checking both the scalar and span length.

The 168 tests comprise 44 verdict checks, 16 seeded source hashes, 92
observations and 16 private checks. The public cases are committed as
oracle/vectors.lsrk and checked against fresh answers before each run.
Both integrated suites passed, with 14 and 36 cases. See evidence.json
for verification, replay commands and mutation failures. Each of the
35 directed mutations failed at least one test. Wasm ran all 168 tests.
Lean approved 1,024 sites and retained 555 runtime checks.

The observer compares journal length, first secure index, applied and
presented watermarks after successful actions. It supplies outcome facts,
including disposition and the last revision, to the K reducer. Those
facts alone cannot demonstrate correct dispatch. Only the integrated
tests exercise the full transport and replay ordering. No independent
oracle covers every intermediate I/O error or all out-of-memory paths.

K selects the main requests and diagnostic text. Rust still converts
response variants and foreign errors, steps OS iterators, supplies storage
for the K capture table and executes session actions using exact-session.
K drives journal order, skips style records and requests pending work
entries by index. The host resolves the foreign kind and transfers the
selected object. A slice cannot keep a Client, Snapshot, FnOnce or OS
path alive. The adapter still has some
policy for those objects, including the conversion of host errors,
typed response matching and path resolution. This keeps lib.rs partial.

## Timing and memory

The declared admission workload cycles through the 22 verdicts and a
deterministic checkpoint predicate one million times per arm. The two
arms include the Rust host predicate and the generated K boundary
respectively. The relevant Rust crates and the caller use opt-level 3.
Each pair checks the admitted count (90,907). Nine pairs alternate order.
The median took 4.772 ms in Rust and 9.928 ms in K. The median paired
change was +101.8%, ranging from +16.1% to +296.2%.
Separate single-arm processes both peaked at 1,536 KiB RSS. Each call
uses scalar storage. This measures a very small predicate across an ABI
and says little about full replay cost. No end-to-end speed or heap parity
claim follows. See oracle/bench.csv for the raw samples.

## Linking both libraries

Both units include the same base snapshot. The additional pair run
gives each native archive its own symbol prefix and installs both in
the same copy. Separate source trees sharing a Cargo target initially
reused the wrong build script output when switching back to a standalone
check. The unified build script tracks both K_ABI and SESSION_PAIR_ABI.
The source hashes in oracle/paired.json identify the exact pair tested.

The paired run passed 1 API test, 14 engine tests and 36 conformance
tests. A further exact-session --lib run with both adapters reproduced
the baseline 265 passes, eight failures and 17 ignores. The lane blockers
file records the failed tests and their output.

## Independent fault seeding tool

The external kmutate tool rejected 50 changes across all six local
implementation files. The first journal sample accepted a narrowed
clock tag range and a weakened state-length guard. The private checks
now exercise tags 8 and 9, a short loan, a bad disposition and an
out-of-range tag. Repeating all ten journal seeds rejected both edits.
The final rows in oracle/kmutate.tsv use seed 1 and one job. Each copy
runs python3 -B oracle/replay.py against the committed vectors. Use
--max 10 for journal.lsrk and --max 8 for every other local source.
These are samples. They do not prove that every possible fault is caught.
