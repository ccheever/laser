# Web motion experiment

## Scope and ownership

The reference is Exact3 fa6a2bcc. The experimental K interface covers
the web Motion methods, the event codec and the numeric Wasm exports.
Shipping Rust is unchanged. No Rust source or generated Rust data is
read to build K. oracle/join.py selects reachable declarations from the
committed snapshot and includes the frozen motion types once. All 79
files in vendor match their paths under examples/exact3 at the merge
of 9a723f22, including base/libm and motion's transitive dependencies.

K stores sorted nodes, declarations, targets, running curves, player
descriptors, trackers, contact histories and program IDs. The sorted
row layout replaces ordered maps and sets. A caller lends disjoint
buffers. K calculates sizes, verifies the request, moves rows, reclaims
retired slots and publishes lengths. The native test adapter provides a
process mutex and serial cell, projects typed arguments and reconstructs
Rust results. It interns each finite diagnostic string once to meet the
Rust static lifetime. No Rust engine runs the K-backed Motion calls.
The C shim passes the browser argument layout, performs requested memory
growth and returns the borrowed addresses. Growth retains previous pages
until Wasm teardown. Benefits and costs of another allocator are untested.

| K files | Responsibility |
|---|---|
| lib, session | Dispatch, retry sizes, ordered storage, visibility, stillness and pan consumption |
| transitions, engine, spring | Adapt shared CSS parsing, observation masks, advancement, frame sampling and hold release to web slots. Keep web-specific player suppression and cancellation in K. |
| holds | Store live serials, check paired ownership and capture measured values through the shared tracker |
| programs, relations, diagnostics | Transfer the typed program and DSL into the shared validator and recognition arena, attach IDs and return diagnostic payloads |
| gesture, contacts, recognizers | Local K stand-in for the web-facing portion of motion group 17. Route arena events, apply transfers, companions, haptics, single and paired holds, interruption and release. |
| codec, abi | Numeric validation, raw payload bits, disjoint outputs, status and failure publication |

The shared engine, transitions, spring, gesture spec, program, DSL,
commit and recognition arena functions replace earlier local versions.
The snapshot still lists the arena rows as partial upstream and the
runtime as untouched. The local runtime adapts the cases accessible
through web/motion. A general motion runtime and reorder-session API
are outside this package. The codec encodes ReorderDrop. Revisit the
local runtime when motion publishes its group 17 implementation.

## Evidence and limits

The reference harness compiles the Cargo package offline and locked,
runs its own tests and compares the node and event vectors with the
rlib. A second build in scratch adds read access to the private engine
while retaining the original Motion bodies. It records calls from the
unchanged test file and seven extra cases covering typed programs,
interruptions, channel pairs, wire mappings, error order and manual
takeovers. The same
tests include the original tests.rs against generated native bindings.
The Wasm harness compares the Rust cdylib and K one call at a time,
then replays the native trace through a fresh K Wasm instance. The
dependent uses the actual web/src/motion-runtime.js and its unchanged
end-to-end test. There is no dependent Cargo package.

All non-NaN numeric outputs, including signed zeros, compare bit for
bit. Two numeric NaNs compare equal. Tags, IDs, variant lengths,
event order, spring frames and clock state are checked at each call. Both modules must trap on a
transition length beyond the most recent text loan. The private checks
also cover unpublished suffixes, retries, stale serials and exhaustion.
All 39 m_ functions are called. No platform transcendental is invoked
directly by the web crate. The joined motion code uses its shared K
math and vendored libm routines. The comparison uses bit equality with
the actual Rust target on these inputs. It does not characterize last
bits over the full domain of those underlying math functions.

The public scope is narrower than all of motion. In particular these
tests do not establish exhaustive equivalence for every possible graph
of simultaneous programs, all oversized DSLs, or allocator exhaustion.
Wasm uses a 1 MiB stack, a bounded clause buffer and growable buffers
for edges and event words. The native and browser hosts retry K size
requests. The Rust adapter reconstructs the error or panic that K
selected. The browser trap selector is distinct from a request to grow.
The native harness serializes access across sessions. It gives no
concurrent throughput or production lock-free guarantee. nm reports only
memcpy and memset as undefined in the archive. WebAssembly.Module.imports
returns an empty list for the 376,272-byte K module.

## Seeded input generation

The native harness compares a million inputs at each of four boundaries.
It feeds random binary64 patterns to node decoding, varies chain lengths
from 0 through 66 and constructs both CSS declarations and gesture
programs. The grammar includes nested calls, newlines, incomplete tokens,
all byte values, conflicting graph edges and lengths on both sides of
limits. The two typed text interfaces share a lossy UTF-8 conversion in
the generator. The browser harness reads the original bytes and uses the
actual m_in and text exports on both Wasm modules. It removes the node
after each pair of calls while retaining the serial cursor. The native
checks compare accepted results, ID sequences and diagnostics. The
browser compares the narrower return values exposed to JavaScript.
Both runners report the first differing input.

## Mistakes and regressions found

- The first build outside the Rust tree selected 1.93.1 and returned
  `error[E0658]: use of unstable library feature atomic_try_update`.
  Earlier link attempts reported E0463 and incompatible panic strategies.
  The gate selects the pinned 1.100.1, takes dependency paths from Cargo
  and matches release panic settings.
- The first native adapter passed 11 of 13 tests. Gesture registration
  returned InvalidSpec("program"). After implementing registration the
  remaining replay mismatch at row 275 was is_still, got 1 expected 0.
  Two live sessions had shared a replay buffer. Traces now group sessions
  by creation order and preserve the process serial cursor. The native
  tests still exercise the actual simultaneous instances.
- Row 278 trapped with BoundsTrap on a short DSL keyword. Checking
  length before eq_at fixed that local parser. The shared parser has
  since replaced it. Another attempt returned 0 versus 6 for a compound
  declaration until the new registration code was rebuilt.
- A two-contact comparison originally returned status 1 and zero event
  words on the first move versus Rust status 3 and 22 words. Pinch,
  rotate, exclusive, require-failure and sequence registrations returned
  0 versus Rust ID 1. The shared arena and local paired runtime now
  agree on these inputs, including the remaining contact after a lift.
  oracle/wasm.mjs retains this sequence and variations.
- During migration the joined module needed motion_clock_remainder.
  Including engine_clock and checking duplicate declarations resolved
  the missing name. The combined registration reader failed Lean at
  wm_register. Separating the typed reader and companion unpacking let
  the checker handle smaller loops without changing the validator.
- The manual takeover comparison failed at row 381, op 33, word 32.
  K read 10 from the newer manual hold where the gesture had presented
  0. A program now saves its own presentation. A stale event can still
  publish that presentation while the live owner's values stay intact.
  The single and transform takeovers both check the live serial, query
  the value and then end the manual hold.

- Gesture input 520 returned [4] instead of [1, 1, 2] for tap and pan
  with 257 simultaneous edges. The old scratch size assumed one edge
  per recognizer. K now requests five words per possible relation,
  coalesces duplicate set edges and preserves ordered dependencies.
  The ABI requests event space before a consuming call. The replay's
  old 256-word event buffer also failed its unchanged-copy check. The
  committed replay now supplies 32,768 words for this trace.
- An early count check masked higher-priority diagnostics on oversized
  programs. For each excess count K passes a one-element-over-limit
  slice to the validator, without reading beyond the original packet.
  The added cases combine errors in shape, scale, spring and counts.
- The verifier rejected the combined relation pass with
  `Lean cutpoint check failed` at wm_clauses. Separating wm_link_clauses
  retained full validation before registration.

- The first clean archive passed the three arms, 21 codec edits and
  six million generated comparisons, then reported
  `wasm32 Lean certify gate failed (2873/6014 sites Lean-certified)`
  in the instrumented build. The failed cutpoint in wm_gesture also
  prevented certification of wm_call and wm_abi. Moving removal and
  compaction to wm_detach let the same instrumented build pass
  with 3,040 of 6,016 sites approved. The production gate and
  instrumented gate both require Lean certification.

## Compiler and audit

On 2f0700f0 the minimal cross-module point import still fails on both
targets with "public record fields require a fixed-width integer".
A fixed join avoids that limitation and preserves the f64 fields.
The earlier optional lower-k probe reported LSR0001 on a scientific
literal. The regular compiler accepts the joined module. The join
rejects duplicate declarations, the compiler diagnoses missing names
and a scan found no dynamic eq_at needles or Slice[i64]. The vendored
number converter binds both f32 operands before arithmetic. Parser
scratch is budgeted explicitly. The compiler now handles wide Wasm
multiplication without the old helper.

The brief counted one extra trailing empty field per file. Using wc -l
on the four files gives 1,265 source lines and 562 test lines. Only this
crate owns these four coverage rows. A
whole-branch whitespace check flagged a blank line at EOF in unchanged
vendored color sources. Leaving those files unchanged retains the
dependency byte comparison.

## Mutation method

The main gate makes 21 individual codec edits and requires a failed
three-arm replay for each. The larger suite compiles one instrumented
Wasm module with 33 source edits, each guarded by a different selector.
A fresh control must pass the complete Rust comparison. For each edit
a fresh module then runs the same comparison with only that edit active.
Only an assertion mismatch counts. Compilation errors, missing exports,
timeouts or crashes fail the gate. The first run with the extra takeover
fault reached edit 31 and the next Node process stalled with
`subprocess.TimeoutExpired: Command ... timed out after 60 seconds`.
In separate processes the control passed. Edit 32 failed with
"Missing expected exception (RuntimeError)" and 33 with "row 383 word 1". The harness now uses one V8 worker, a small libuv pool and one fresh retry after
a timeout. The source change and comparison stay the same on retry.

Three further controls disable the K session, codec and Wasm adapter
one at a time. The native controls must fail unmodified package tests.
The browser control must fail an assertion against Rust.

The separate kmutate audit mutates files in copies. Its "refused" count
includes compiler rejections. Some changes to a half-open range even
produce invalid syntax. Treat it as a supplementary sample. It has no
role in the 54 semantic refusals required by the main gate. Early runs
left eight codec sites and five ABI sites. Added checks poison unused
payloads, check exact capacities and distinguish a failed or stale
reply from the previous success. Two missed dispatcher conditions now
have probes for preserving the height delay and reading an unobserved
slot. The earlier batch-size comparison is equivalent. Its line moved
when the arena was added and the final sample chose other sites.

The final dispatcher sample uses all 424 calls. Direct probes check
the decoded spring and initial-value flags, recognizer allocation,
a transform at the recognizer limit and invalid property reads. One
cost calculation still passed with its condition reversed. A long
press with a single slot left distinguishes the recognizer tag from
the transform program tag. The
ABI probes also test one-word and two-word output loans, growth before
event publication and a wide request with a stale reply in memory. The
supporting modules use a separate sample with both the session and
browser traces in a native development build. Private checks watch the
tracker count after takeover of either half of a transform and preserve
the nonzero target of a cancelled pan. The 14 files yielded 138 refusals and four equivalent survivors in
142 samples. Two dispatcher guards preserve identical word counts or
compare against an unreachable odd count. The other two survivors
round to identical binary64 bits or change an unused color flag. See
mutation-survivors.tsv for the reasons, including two earlier samples,
and oracle/kmutate for results per source site.

## Timing and memory

The six-sample pan benchmark runs initialization, the same six pointer
samples, a velocity estimate, release and drop. After warmup it alternates
the optimized implementations for eleven pairs of 20,000 iterations,
checking answer bits and repeating Rust as a control. baseline.json
contains raw nanoseconds and fractional overheads. The paired median K
time was 4.68 times Rust, with the middle half between 4.45 and 5.03.
The repeated Rust median was 0.98% faster than the first Rust run on
this shared machine. An earlier build measured 6.55 times Rust. The
variation and concurrent compiler load limit comparisons between runs.
The K tracker rebuilds a record from the chronological ring on each
call. That copying and the slice boundary are useful measurement targets.

The state, request and reply for the pan run occupy 3,208 bytes in K
versus 1,784 inline bytes for Rust Motion. These figures exclude code,
temporary stack space, heap overhead, additional node rows and browser
memory growth. Each web node currently reserves 2,016 words for all
five property slots even when only one is used.

## Final run

On Linux x86-64, a Git archive of f7fe5a841 passed ./check.sh with
fresh build and compiler caches. All 154 files in the crate had identical
hashes before and after the run. The reference came from EXACT3_BASE
pointing to the pinned disposable checkout. A separate ./check.sh k run
with RUST_TREE, EXACT3_BASE, LASER_CACHE_DIR and CARGO_TARGET_DIR unset
produced byte-identical native and Wasm binaries. No macOS runner was
available. evidence.json records the actual pins, commands and results.

On Laser 2f0700f0 both targets verified 427 functions with 3,005 approved
and 2,911 residual sites each. All 11 K tests passed on optimized native,
native ASan/UBSan and Pilot. The 1,478 fixed vectors comprise 142 node
cases, 92 codec cases, 424 session calls and 820 browser calls. The
session trace compares 37,777 reply words. All 39 browser exports ran
and the out-of-bounds transition read trapped on both modules.

All six million generated comparisons matched. Of the native inputs,
651,902 chains, 139,749 transitions and 327,386 gesture programs were
accepted. All 54 seeded changes failed their semantic check. Disabling
the session failed 12 original tests, disabling the codec failed five
and disabling Wasm delegation failed the Rust comparison. All 13 original
tests and seven extra cases passed through the working K adapter. The
unchanged web consumer passed one Bun test with 22 expectations.
