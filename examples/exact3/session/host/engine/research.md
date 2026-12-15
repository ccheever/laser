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
The adapter calls the foreign crates for these operations. The snapshot of
session/host lacks admits_event. se_journal uses the engine API verdict table.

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
SHA implementation and base 002 UTF-8 code unchanged.

The 160 tests comprise 44 verdict checks, 16 seeded source hashes, 92
observations and eight private checks. They agreed across optimized native,
forced sanitizer, Pilot and Wasm builds. Lean approved 257 sites with 115
residual checks. All 28 mutations were rejected. Both integrated suites
passed, with 14 and 36 cases. The evidence file records the commands.

The observer compares journal length, first secure index, applied and
presented watermarks after successful actions. It supplies outcome facts,
including disposition and the last revision, to the K reducer. Those
facts alone cannot demonstrate correct dispatch. Only the integrated
tests exercise the full transport and replay ordering. No independent
oracle covers every intermediate I/O error or all out-of-memory paths.

K selects the main requests and diagnostic text. Rust still converts
response variants and foreign errors, enumerates designs, supplies storage for the
K capture table, performs replay iteration and live work traversal,
and executes session actions using exact-session. A slice cannot keep a
Client, Snapshot, FnOnce or OS path alive. The adapter still has some
policy for those objects, including the conversion of host errors,
typed response matching and path resolution. This keeps lib.rs partial.

## Timing and memory

The declared admission workload cycles through the 22 verdicts and a
deterministic checkpoint predicate one million times per arm. The two
arms include the Rust host predicate and the generated K boundary
respectively. The relevant Rust crates and the caller use opt-level 3.
Each pair checks the admitted count (90,907). Nine pairs alternate order.
Median Rust time was 2.749 ms and K took 5.262 ms. The median paired
regression was 101.5%, with individual changes from +69.5% to +165.3%.
Separate single-arm processes both peaked at 1,536 KiB RSS. Each call
uses scalar storage. This measures a very small predicate across an ABI
and says little about full replay cost. No end-to-end speed or heap parity
claim follows. See oracle/bench.csv for the raw samples.
