# Audit response for store/memory

The independent run found no wrong answer. The additional cases
guard behaviors that its mutations changed without failing a check.

## F2 and F3. Shared requests and refused mutations

protocol.lsrk consumes SapiRequest from the single API source.
test_sm_nested_opens distinguishes rooted, relative and leading-dot
paths, tries shared opens while pinned and while admitting, and checks
that an invalid many-key input wins over an unknown token. The five
corresponding mutations now fail. The full Rust trace also runs through
the public adapter, including admission and visitor callbacks.

## F4. Native storage

SapiBacking owns three K arenas for the registry, lease slots and shared
merge or read work. sm_plan computes capacities before narrowing.
sm_call requests another slot only after exhausting free ones. A
short read reports a larger size in K and requests a retry before
publication. Rust has no registry, lease or merge Vec and never
doubles a loan. It retains a reference-counted owner handle, packed
metadata, input marshaling, result copies and drop guards. C allocates
the generated owner slot and reborrows the three arena views. The
generated destructor releases the buffers.

test_sm_growth checks header and merge sizes, lease expansion and
overflow of each byte loan. growth_preserves_held_leases_and_repeated_reads
crosses the inline arena boundary with 41 held leases, values through
8 KiB and 17 copies per read. The conformance and SQLite tests also run.

## F5 and F8. Limits and inventory

A registry has u32 offsets, including all paths, headers and rows.
Planning can refuse before the exact limit. Tests use synthetic sizes
at 4 GiB. No physical allocation that large was attempted. The README
documents linear lookup, suffix moves and quadratic reverse iteration.
A pinned finish retains the lease so the caller can end the cursor
and retry. Existing misuse tests check close while pinned, reuse and
rollback. The high water mark survives individual closes and ends with
the owner. Portable Wasm uses loans. The 4,096-row integrated benchmark
in [research.md](research.md) measures the lookup and scan costs. The source has 306 lines including
inline tests. F1 and F7 concern the files and API crates.

## F6. Reproduction

The entry script resolves its own checkout and reads tool, tree and
output settings from the environment. The K-only run reads committed
vectors. The full run regenerates and compares them before integration.
The shared scripts use portable sed output and wait4 peak RSS. Native
and Wasm counts come from separate replays. Missing wasm-ld on Linux
is recorded as a skip. New evidence stays under CARGO_TARGET_DIR.
The measured run was on macOS arm64. Linux was not rerun here.

[Evidence](evidence.json) records 9 tests on all three K arms,
26 refused mutations, 34 integration passes and 3 ignored.
Both targets passed Lean verification and both Wasm traces ran.

## Round 2

**N4 and N5.** The consumer now joins the renamed `sapi_` interface.
`test_sm_protocol` visits two rows with a limit of one in both directions.
It checks the remaining count after advancing, then requests one more
row and verifies exhaustion. The `remaining-limit` mutation loses that
write-back and fails the K test before any dependent runs.

The additional cases check stale and unpinned cursors, insufficient
loans, exact fit, failed admission, invalid batches, metadata and
planner arithmetic at the u32 limit. Synthetic short loans exercise
the retry paths for single reads and cursor advance even though the
native planner already provides space for them. The owner test also
exercises failure and retry. Under N7 a key too large for a u32 loan
can produce Full before KeyOutOfBounds. The same loan bound applies
to all packed keys in one read.

**N3 and N5.** The common check requires K_PIN and EXACT3_PIN for a
full run, records both and captures `rustc --version`. It locates rlibs
through Cargo artifact messages. The stage runner terminates the
process group on timeout. A seeded mutation has 60 seconds and must
produce a failing test. Timeouts fail the check. A one-second probe
of a ten-second sleep exited 124. The reference and integration stages
each have a 600-second limit.

### Mutation sweep

I ran `kmutate` with its default seed and up to 40 edits per implementation
file, including the K adapter. Each copy joined the source and tests with
the frozen Rust vectors and ran all three K test arms.

I reran the edits that passed after adding the new tests. Of 240 seeds,
229 returned a nonzero exit code and 2 timed out.
[The survivor list](mutation-survivors.tsv) explains the remaining
9 equivalent edits. The
30-second sweep timeout is separate from the check's seeded tests. Two
loop edits prevented path comparison from making progress.

## Round 3

**C2 and N3.** The check regenerates the hashes and counts from the
joined source under K_PIN, checks every requested test entry for
completion and compares the new report to the committed evidence.
Stale pins, joins, proof totals or required counts cause a nonzero exit
after all stages. The fresh report stays in the build directory.
The host and optional suites are recorded separately.

**C4.** The [adapter probes](oracle/adapter/generated.rs) link the
staged adapter beside the original crate. A separate instrumented build
counts calls inside the emitted K entries. Each probe first supplies
the correct Rust answer without calling K and requires rejection.
It then requires equal results and a call to the named entry during
the operation. The test also checks that every declared K entry was
probed. The normal Cargo tests and native and Wasm replays use the
unmodified build. The seeded generator prints the first differing
case and input. See rungs.3.adapter in [evidence](evidence.json).

**C3.** At 03cc742837, joining protocol.lsrk before protocol_test.lsrk
reproduces ce3d8038. Reversing the pair reproduces the audit's 4979392d.
The same committed files gave both hashes. Setting LC_ALL=C before
globbing fixes the order. The new trace includes 490 frames.

**C6.** Added 11 open_next and close pairs to the unmodified Rust
oracle, then regenerated both frozen byte streams and their K encoding.
The empty path precedes a lone root, then // and /. check its aliases.
The script opens ., ./., ./.. and .//../. and repeats the distinction
under a. The lone-root and parent-component edits now each fail
test_sm_rust_vectors. The adapter also compares a million Unix paths
with control bytes, invalid UTF-8, dotted components, extra separators
and intermittent destroys. It compares the returned epochs.

All seven implementation files including the ABI were resampled with
3214567e. Of 240 edits, 229 failed and 9 equivalent survivors are in
[the list](mutation-survivors.tsv). The two 30-second timeouts at
registry.lsrk lines 38 and 48 prevent cursor progress. They are excluded
from the failure count.

## Round 4

F1 exposed a blind spot in the entry counters. Calling K and returning
a separately computed answer advanced the counter. The full check now
runs 12 clean probes over 2 entries, then replays each probe in a fresh
process against a separately instrumented archive. It changes one
logical status or output after the K function succeeds. Each invocation
must observe the injected reply and produce a different public answer.
A crash, a missing call or the original answer fails this control.
A scratch maintain that called K and ignored its answer failed with
`adapter ignored laser_sm_call`.

F2 concerns cost. The README now states the quadratic total for opening
n distinct directories and records the reviewer's measurements at
100,000 and 640,000 calls. The directory algorithm is unchanged.

get_many now sends separate bounded requests. It preserves order,
misses, duplicates, key error precedence and the original length of a
too-long key. The 513-key comparison covers a hit in the second part
and errors on both sides of the first split. This removes the limit
on the packed key list. The registry itself still uses a single u32
address space and can return Full when its reservation exceeds it.

The joined K, tests and vectors are unchanged. The earlier per-file
kmutate sweeps retain their recorded pins. The separate seeded checks
on 3214567e rejected 17 edits in the frozen replay and 9 in the three-arm
suite. The full check verifies their input hashes and compiler pin in
evidence.json. A change invalidates reuse and reruns the seeds.
