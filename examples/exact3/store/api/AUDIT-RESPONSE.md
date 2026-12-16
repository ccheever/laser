# Audit response for store/api

The independent run found no wrong answer. The additional cases
guard behaviors that its mutations changed without failing a check.

## F2 and F4. Interface and ownership

The single source store.lsrk defines SapiRequest, read projection,
admission and all operation tags. Memory dispatches those same commands.
The README defines word, buffer and callback lifetimes. K consumers
choose a provider at composition time. Rust keeps its own traits and
the blanket forwarding needed by Rust callers. Complete here means K
implements the protocol and executable behavior. There is no dynamic
trait mechanism in K.

The [vendoring instructions](README.md#for-lanes-that-vendor-this)
identify the earlier API files and the symbol changes. SQLite,
conformance and web retain their upstream snapshots until their
owners adopt the published file. With `store.lsrk` substituted in
scratch, all three consumer joins and the conformance fixture passed
native builds and Wasm verification with Lean. Those checks used the
sources at a4758abd and are separate from the crate's evidence.

The test `test_sapi_provider_contract` checks the read projection and both
admission phases. `sapi_plan` caps batch storage.
SapiBacking owns the arena through construction and reads. Rust freezes a
shared handle to the result. test_sapi_owner_sizes covers the exact
reservation, cap and lengths beyond u32. The full_trace_through_adapter
test exercises public operations against the original Rust bytes.

## F3, F5 and F7. Boundaries

test_sapi_scalar_edges covers the surrogate gap, overlong three- and
four-byte forms, the last legal scalar and the first illegal one.
The mutation list changes all four limits. The three-arm large-copy
test sends 4,194,297 bytes through the actual writer over four full
chunks and a tail. It checks the start, middle and end of each copy.
The large-copy mutation truncates copies to a 16-bit count and fails
that test. The compiler limits fixed byte arrays to 1 MiB. The compressed fixture
still checks the logical 4 MiB charge. Only the native, Wasm and Rust
integration runs exercise one contiguous allocation of that size.

## F8. Inventory

The source has 320 lines and the 50-line batch test is replayed.
The portable status space retains the native-only variants. F1 and
the prefix collision are covered in store/files.

## F6. Reproduction

The entry script resolves its own checkout and reads tool, tree and
output settings from the environment. The K-only run reads committed
vectors. The full run regenerates and compares them before integration.
The shared scripts use portable sed output and wait4 peak RSS. Native
and Wasm counts come from separate replays. Missing wasm-ld on Linux
is recorded as a skip. New evidence stays under CARGO_TARGET_DIR.
The measured run was on macOS arm64. Linux was not rerun here.

[Evidence](evidence.json) records 14 tests on all three K arms,
25 refused mutations, 7 integration passes and 0 ignored.
Both targets passed Lean verification and both Wasm traces ran.

## Round 2

**N2 and N4.** The frozen trace calls `EmptyStore.read` with 1,023,
1,024 and 1,025 bytes and `read_many` with `ok`, each such key, then
an empty key. A 1,025-byte second key returns KeyOutOfBounds with the
original length before the final error. The K replay uses `sapi_empty`
for the batch. The `empty-hidden-error` mutation now fails that test.
The public Rust calls run again in `full_trace_through_adapter`.
The API and native owner use `sapi_`, `Sapi` and `SAPI_` to avoid
session/api. The README gives the vendor migration. No downstream
snapshot changed.

The additional tests cover malformed key lists, prefix order, UTF-8,
formatting and packed row offsets. The native owner test denies heap
growth for each arena, retries and checks lengths, zero fill and
preservation of earlier bytes. As noted in N7, an aggregate key list
larger than the u32 loan can produce Full.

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
the frozen Rust vectors and ran all three K test arms. The owner
probe also built the generated ABI and ran the C allocation test.

I reran the edits that passed after adding the new tests. Of 105 seeds,
101 returned a nonzero exit code and 3 timed out.
[The survivor list](mutation-survivors.tsv) explains the remaining
1 equivalent edit. The
30-second sweep timeout is separate from the check's seeded tests. The
three timeouts removed an arena push from its growth loop.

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

**C1.** The 2 MiB Wasm stack left seven bytes beyond the large-copy
arrays. The build now reserves 4 MiB for this crate. It still compiles
the original test and runs the full native and Wasm replay. No large
fixture was reduced. The separate K-only UTF-8 survivor now fails
test_sapi_scalar_edges on C1 BF. C2 80 is accepted. The regular check
seeds utf8-overlong2.

**C5.** The old Debug derive printed a Frozen backing address. Batch's
formatter now takes keys, tombstones and values from the K iterator
and streams them into the host formatter. The side-by-side probe
checks the reported put and delete, the empty map, pretty output and
both hexadecimal modes. Rust owns the standard formatting machinery.
The six generated comparisons per iteration cover key validation,
both EmptyStore reads, range, visit and refusal text.

The previous 378c10b8 sweep of native/backing.lsrk stands. On 3214567e
the 40-edit sample of store.lsrk failed every edit. The ABI sample is
listed below. At round 3 the joined module had 167/325 sites approved on both
targets. The two extra checks in the unchanged shrinking copy in
sapi_resize are reported in the lane's BLOCKERS.md. One other check in
sapi_entry was discharged. Two new UTF-8 test calls retain their checks.

Of 40 ABI edits, 39 failed and one flipped the unused iteration
direction during range validation. It remains in mutation-survivors.tsv.

## Refusal v1 follow-up

The shared record adds three import tests and three regular mutations
for AccessDenied, the highest kind and preservation of the reason code.
A separate kmutate sweep on 3214567e exercised all 27 generated edits
in shared/refusal.lsrk against the joined tests and frozen Rust vectors.
All 27 were refused and none timed out. The current full module has
169/327 sites approved on each target.

## Round 4

F1 exposed a blind spot in the entry counters. Calling K and returning
a separately computed answer advanced the counter. The full check now
runs 12 clean probes over 8 entries, then replays each probe in a fresh
process against a separately instrumented archive. It changes one
logical status or output after the K function succeeds. Each invocation
must observe the injected reply and produce a different public answer.
A crash, a missing call or the original answer fails this control.
A scratch validate_key that called K and ignored its answer failed with
`adapter ignored laser_sapi_check`.

Removed the second append of refusal_tests.lsrk from run.sh. The three
imported tests appear once in the file actually tested and left on disk.
The three error strings that carry host text now stream a UTF-8 tail
after the K-formatted first part. The check compares a multibyte reason
crossing the 64 KiB boundary. Key lists use the same bounded transport
as Memory, with the first error and original key length preserved.

The joined K, tests and vectors are unchanged. The earlier per-file
kmutate sweeps retain their recorded pins. The separate seeded checks
on 3214567e rejected 9 edits in the frozen replay and 16 in the three-arm
suite. The full check verifies their input hashes and compiler pin in
evidence.json. A change invalidates reuse and reruns the seeds.
