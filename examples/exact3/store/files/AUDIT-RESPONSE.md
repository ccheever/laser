# Audit response for store/files

The independent run found no wrong answer. The additional cases
guard behaviors that its mutations changed without failing a check.

## F1 and F2. Runtime evidence and interface

The dependent suites still do not invoke the two name functions.
names_through_adapter runs all 1,026 frames through the public Rust
adapter and compares the event and error bytes with the unmodified
crate. This includes 1,024 publication and retirement traces. The
separate K test test_sfl_name_driver checks both opaque name choices,
every stop and successful completion. The adapter-step-name and
adapter-step-order mutations now fail.

The README identifies the source join for SflRequest, SflReply,
inventory lists and SflAction. K consumers and providers exchange
those values. The Rust traits retain their original signatures.
Complete means a synchronous K protocol for each trait and K
execution of the default and both helpers. There is no dynamic K
trait or file device in this crate. The interface test supplies
a concrete provider and a provider that conceals a refusal.

## F3, F4 and F5. Boundaries

test_sfl_provider_fields observes all read, write and truncate fields,
including offsets above u32, unequal prefix reasons, invalid text,
UTF-8 edges and a reason on a low status. test_sfl_inventory_and_text
also covers the surrogate gap. Each accepted mutation from the audit
is in mutations.tsv. There is no persistent allocation in this crate.
Callers lend buffers and the provider retains names and failures.

## F8 and coordinator finding 11. Inventory and names

The K and ABI prefixes are now sfl_, Sfl and SFL_. The verified
source has 72 lines and the 58-line test is replayed. The portable
model retains AccessDenied on Wasm. F7 concerns store/api.

## F6. Reproduction

The entry script resolves its own checkout and reads tool, tree and
output settings from the environment. The K-only run reads committed
vectors. The full run regenerates and compares them before integration.
The shared scripts use portable sed output and wait4 peak RSS. Native
and Wasm counts come from separate replays. Missing wasm-ld on Linux
is recorded as a skip. New evidence stays under CARGO_TARGET_DIR.
The measured run was on macOS arm64. Linux was not rerun here.

[Evidence](evidence.json) records 10 tests on all three K arms,
23 refused mutations, 56 integration passes and 4 ignored.
Both targets passed Lean verification and both Wasm traces ran.

## Round 2

The reviewer verified the coverage and found no wrong answer.
The additional K tests exercise malformed replies, invalid UTF-8,
short inventory output and terminal action state. The name driver test
now lives in the test file so mutations of the ABI target the helper.
The opaque error token stays in the caller. N1, N2 and N4 concern
other crates.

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

I reran the edits that passed after adding the new tests. Of 100 seeds,
99 returned a nonzero exit code and 0 timed out.
[The survivor list](mutation-survivors.tsv) explains the remaining
1 equivalent edit.

## Shared I/O v1

A separate sweep of [shared/io.lsrk](shared/io.lsrk) with the joined
tests and frozen vectors rejected all 129 generated edits. None timed
out. The 23 mutations in the regular check include five new cases for
the published interface.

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

The file inventory default, publication, retirement and refusal
comparison each have a dedicated probe. One million generated pairs
exercise all five tags with equal and unequal Unicode strings. The
native and Wasm standalone imports and web fixture still run.

The earlier 378c10b8 implementation sweep and 3214567e shared module
sweep above stand. There were no K or frozen vector changes here in
round 3. The committed evidence now includes the runtime probes.

## Round 4

F1 exposed a blind spot in the entry counters. Calling K and returning
a separately computed answer advanced the counter. The full check now
runs 4 clean probes over 3 entries, then replays each probe in a fresh
process against a separately instrumented archive. It changes one
logical status or output after the K function succeeds. Each invocation
must observe the injected reply and produce a different public answer.
A crash, a missing call or the original answer fails this control.
A scratch kept_by_default that called K and ignored its answer failed with
`adapter ignored laser_sfl_default_kept`.

The step probes include the ordered host events. Returning Ok without
issuing a requested callback now changes the observation. The equality
adapter lends UTF-8 reasons in parts and checks the tag and bytes through
K each time. Equal, truncated and extended reasons cross 64 KiB. The
merged store/web consumer ran 35 fixture tests on the three K arms and
Wasm. The previous evidence recorded 24. This optional suite belongs
to store/web and is separate from the 56 Rust integration passes.

The joined K, tests and vectors are unchanged. The earlier per-file
kmutate sweeps retain their recorded pins. The separate seeded checks
on 3214567e rejected 6 edits in the frozen replay and 17 in the three-arm
suite. The full check verifies their input hashes and compiler pin in
evidence.json. A change invalidates reuse and reruns the seeds.
