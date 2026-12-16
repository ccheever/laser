# Audit response for game/durable

The independent run found no wrong answer. The additional cases
guard behaviors that its mutations changed without failing a check.

## F2 and F3. Inputs and mutations

The README distinguishes the game Store from the byte-store interface.
test_gdur_name_edges checks 64 bytes and the backtick and colon gaps.
test_gdur_targeted_seeds checks CommitButError before and at its target,
then exercises a page write under DoneAtWrite. test_gdur_max_quota
checks all 20 digits. The added mutations fail in the three-arm test,
including the length mutation formerly caught only by names.sh.

## F4 and F5. Native storage and limits

gdur_plan sizes native writes and copies before conversion to u32.
SapiBacking allocates and releases the K arena. Rust owns the handle
and public result copies. Clone and reopen copy bytes through K.
test_gdur_capacity_edges checks exact fit and overflow arithmetically,
then tests a failed replacement, call count and required read length
on a small store. A conservative reservation can refuse earlier
than Rust. Wasm uses caller storage. No physical 4 GiB run is claimed.

## F8. Inventory and run time

The sources have 226 and 14 lines and the 105-line test is replayed.
The Rust table is a constant. K produces its entries and gdur_code_index
now calls K at runtime for code selection. The adapter comparison runs
all debug frames through the public methods. Native and Wasm also
replay the release subset with the debug seeds omitted. K retains the
seed controls in both builds. F1 and F7 concern the files and API crates.

## F6. Reproduction

The entry script resolves its own checkout and reads tool, tree and
output settings from the environment. The K-only run reads committed
vectors. The full run regenerates and compares them before integration.
The shared scripts use portable sed output and wait4 peak RSS. Native
and Wasm counts come from separate replays. Missing wasm-ld on Linux
is recorded as a skip. New evidence stays under CARGO_TARGET_DIR.
The measured run was on macOS arm64. Linux was not rerun here.

[Evidence](evidence.json) records 22 tests on all three K arms,
27 refused mutations, 46 integration passes and 0 ignored.
Both targets passed Lean verification and both Wasm traces ran.

## Round 2

**N1 and N4.** The new Rust trace puts, page-writes, reopens and
drops names of 63, 64 and 65 copies of `z`. K replay calls `gdur_plan`
before both writes. The 64-byte name succeeds. The 65-byte name fails
with Name. The `planner-name-64` mutation rejects the valid endpoint
and now fails the frozen-vector test. The same trace reaches FaultStore
through `full_trace_through_adapter`. The K source and host bindings
use `gdur_`, `Gdur` and `GDUR_` to avoid gpu/device.

The extra K tests cover the upper-case alphabet edge, full-length
and short output buffers, failed clone, reset on reopen, invalid codes,
list preflight and the packed adapter fields. The owner smoke test
includes an allocation failure and retry in each arena. At round 2 the
adapter used a store-sized output buffer for reads. Round 3 removes it. A value of
4 GiB or more can produce Quota before Name for an invalid short name.
This size lies outside the u32 loan model.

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

I reran the edits that passed after adding the new tests. Of 229 seeds,
225 returned a nonzero exit code and 0 timed out.
[The survivor list](mutation-survivors.tsv) explains the remaining
4 equivalent edits.

## Store v1 follow-up

The session and changed ABI each received a 40-edit `kmutate` sample.
All 40 ABI edits and 39 session edits failed. The harmless change to
the initial read flag moved from the adapter to the session. Both read
branches overwrite it. The survivor list now names the current location.
Four additional seeded checks cover request ordering, stale tickets,
releasing a failed request and the length returned for a short buffer.
The full run also passed the archive consumer test in all three arms.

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

**C3.** At 03cc742837, joining store.lsrk before store_test.lsrk
reproduces 8ab9fc0b. Reversing the pair reproduces the audit's 6bc28766.
Forward calls change the Lean counts. The same commit gave both hashes.
The join now sets LC_ALL=C before expanding the filenames.

**C5 and N7.** The old Debug derive exposed the backing address and
metadata words. gdur_inspect walks the occupied K rows. The adapter
lends their names and values and the decoded schedule to Rust's standard
formatter. The side-by-side test covers the reported put, empty and
multi-row stores, each stop and seed, targeted indices, clone, reopen,
pretty and hex output. The inspect-value mutation must fail. A get or
names request now uses K's short-loan reply to size its output exactly.

The generated tests compare a million names and a million quota messages.
The 3214567e sweep rejected all 40 sampled edits of the changed ABI.
The 335a4d45 session sweep and the unchanged implementation results
from 378c10b8 above stand.

## Round 4

F1 exposed a blind spot in the entry counters. Calling K and returning
a separately computed answer advanced the counter. The full check now
runs 20 clean probes over 8 entries, then replays each probe in a fresh
process against a separately instrumented archive. It changes one
logical status or output after the K function succeeds. Each invocation
must observe the injected reply and produce a different public answer.
A crash, a missing call or the original answer fails this control.
A scratch valid_name that called K and ignored its answer failed with
`adapter ignored laser_gdur_valid_name`.

The proposed inspect equivalence holds on shorter valid buffers. At
the terminal cursor of a UINT32_MAX-byte loan, pos + 1 overflows.
oracle/adapter/edge.c reserves a zero-filled virtual buffer, writes one
header and a one-byte name, and checks both the live and terminal
cursors. The shipped guard passed. A scratch build changing only the
guard to pos+1>=data.len exited 4 on the terminal check. This mutant
is refused and is absent from the survivor table. The test does not
allocate and populate a whole store. Its packed arena still has u32
offsets and can refuse a reservation with Quota.

The joined K, tests and vectors are unchanged. The earlier per-file
kmutate sweeps retain their recorded pins. The separate seeded checks
on 3214567e rejected 16 edits in the frozen replay and 11 in the three-arm
suite. The full check verifies their input hashes and compiler pin in
evidence.json. A change invalidates reuse and reruns the seeds.
