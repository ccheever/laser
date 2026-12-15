# Web motion experiment

## Scope and ownership

The reference is Exact3 fa6a2bcc. The experimental K interface covers
the web Motion methods, the event codec and the numeric Wasm exports.
Shipping Rust is unchanged. No Rust source or generated Rust data is
read to build K. oracle/join.py selects reachable declarations from the
committed snapshot and includes the frozen motion types once. The
dependency snapshot is 513a16a27. Of 84 vendor files, 83 match
their paths in the shared tree directly. The nested base INDEX.md
comes from snapshot 006, along with text.lsrk and the libm sources.
The join reads motion's manifest and excludes the private color
kernels. Its numeric callbacks delegate to the shared base.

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
| gesture, contacts, recognizers | Project event time, input and pair changes through the shared runtime. Apply holds, companions, haptics, takeover and release in the web layout. |
| codec, abi | Numeric validation, raw payload bits, disjoint outputs, status and failure publication |

The shared engine, transitions, spring, gesture spec, program, DSL,
commit and recognition arena functions replace earlier local versions.
The shared group 17 implementation now supplies the paired transform
calculation. Reusing the whole runtime would add a second program table
with a different layout. The web-specific path still owns event routing,
interruption, capture and presentation in K. The reorder-session API
lies outside web/motion. The codec encodes ReorderDrop.

## Evidence and limits

The reference harness compiles the Cargo package offline and locked,
runs its own tests and compares the node and event vectors with the
rlib. A second build in scratch adds read access to the private engine
while retaining the original Motion bodies. It records calls from the
unchanged test file and ten extra cases covering typed programs,
interruptions, channel pairs, wire mappings, error order and manual
takeovers, clock boundaries, retargeting and opposing exclusive edges.
The same tests include the original tests.rs against generated native bindings.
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
directly by the web crate. The join resolves the underlying
transcendentals to base/libm. oracle/math.rs checks ten outputs over
100,289 inputs per output against libm 0.2.16. Stock Linux Rust differs
on 29,749 results by at most one ULP. All K results match pinned libm.
The 2,000-move paired rotation agrees for all three builds on this host.
See AUDIT-RESPONSE.md for the two scratch Rust call-site substitutions
and the Apple result from the audit.

The public scope is narrower than all of motion. In particular these
tests do not establish exhaustive equivalence for every possible graph
of simultaneous programs, all oversized DSLs, or allocator exhaustion.
A native state loan can address at most 2^32 - 1 words, just under
32 GiB. K signals an unrepresentable capacity and the native test
driver stops there. Native Rust collections can in principle grow
beyond that address range. No test exhausted address space.
Wasm uses a 1 MiB stack, a bounded clause buffer and growable buffers
for edges and event words. The native and browser hosts retry K size
requests. The Rust adapter reconstructs the error or panic that K
selected. The browser trap selector is distinct from a request to grow.
The native harness serializes access across sessions. It gives no
concurrent throughput or production lock-free guarantee. nm reports only
memcpy and memset as undefined in the archive. WebAssembly.Module.imports
returns an empty list for the 365,866-byte K module.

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
  0 versus Rust ID 1. The shared arena and paired runtime now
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

- Before changing math, test_wm_math_limits returned 7 instead of 0.
  It caught incorrect exp(-1e15), log(0) and pow(0,0) values. It now
  checks those cases and the auditor's sine input on all three arms.
- A first draft of a private gesture test used a reserved binding and
  failed with LSR0002, "expected binding name, found move". Three
  unchanged-copy mutation checks failed before sampling. The binding
  is now named moved and the checks were rerun.
- A clean run of e9cd85f30 failed with AssertionError at the trace
  comparison in oracle/check.py. The harvested text kept trailing
  spaces while the gate normalized each row. Stripping the trailing
  spaces in the committed vectors restored exact agreement with every
  fresh Rust row. The comparator is unchanged.

## Compiler and audit

The join keeps nested shared records in one module, rejects duplicate
declarations and leaves missing names to the compiler. The flat f64
record import reproducer now passes Lean on both targets with 91ed8193. The earlier
optional lower-k probe reported LSR0001 on a scientific literal. The
regular compiler accepts the joined module. The vendored number converter
binds both f32 operands before arithmetic. Parser scratch is budgeted
explicitly. The compiler now handles wide Wasm multiplication without
the old helper.

The brief counted one extra trailing empty field per file. Using wc -l
on the four files gives 1,265 source lines and 562 test lines. Only this
crate owns these four coverage rows.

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

Eight individual edits from the audits each require a failed
comparison after compiling a separate native module. The session
and codec controls intercept generated bindings below the adapter.
Both must fail unmodified package tests. Each codec binding must also
fail individually on the expanded suite. Substituting Rust's codec in
scratch verifies independence from all disabled codec bindings.
Skipping the browser adapter must fail an assertion against Rust.

The separate kmutate audit mutates files in copies. Its "refused" count
includes compiler rejections. Some changes to a half-open range even
produce invalid syntax. Treat it as a supplementary sample. It has no
role in the 62 semantic refusals required by the main gate. Early runs
left eight codec sites and five ABI sites. Added checks poison unused
payloads, check exact capacities and distinguish a failed or stale
reply from the previous success. Two missed dispatcher conditions now
have probes for preserving the height delay and reading an unobserved
slot. The earlier batch-size comparison is equivalent. Its line moved
when the arena was added and the final sample chose other sites.

The final dispatcher sample uses all 445 calls. Direct probes check
the decoded spring and initial-value flags, recognizer allocation,
a transform at the recognizer limit and invalid property reads. One
cost calculation still passed with its condition reversed. A long
press with a single slot left distinguishes the recognizer tag from
the transform program tag. The ABI probes also test one-word and two-word output loans, growth before
event publication and a wide request with a stale reply in memory. The
supporting modules use a separate sample with both the session and
browser traces in a native development build. Private checks watch the
tracker count after takeover of either half of a transform and preserve
the nonzero target of a cancelled pan. The 14 files yielded
181 refusals and five equivalent survivors in 186 samples. Two
dispatcher guards preserve identical word counts or compare against
an unreachable odd count. Other survivors round to identical binary64
bits, change an unused color flag, or select between two identical
empty diagnostics for an unused code. See mutation-survivors.tsv for
the reasons, including two earlier samples, and oracle/kmutate for
results per source site.

The expanded sample found missing checks for an absent initial photo
property, rotation takeover, a signed-zero clamp, stillness, error
precedence, slot exhaustion and pan history. Private probes inspect
these states directly. The transition probe submits a truncated UTF-8
lead byte. With validation disabled the trim cursor stalls and the
native runner's 30-second limit refuses the edit. That refusal measures
liveness. It is outside the 62 semantic checks.

## Timing and memory

The six-sample pan benchmark runs initialization, the same six pointer
samples, a velocity estimate, release and drop. After warmup it alternates
the optimized implementations for eleven pairs of 20,000 iterations,
checking answer bits and repeating Rust as a control. baseline.json
contains raw nanoseconds and fractional overheads. The paired median K
time was 4.31 times Rust, with the middle half between 3.48 and 4.53.
The repeated Rust median was 2.01% slower than the first Rust run on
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

On Linux x86-64, a Git archive of e5ccef633 passed ./check.sh with
fresh build and compiler caches. All 165 files in the crate had identical
hashes before and after the run. RUST_TREE pointed at the disposable
pinned checkout. A separate ./check.sh k run with RUST_TREE, EXACT3_BASE,
LASER_CACHE_DIR and CARGO_TARGET_DIR unset produced byte-identical native
and Wasm binaries. No macOS runner was available. evidence.json records
the actual pins, commands and results.

On Laser 91ed8193 both targets verified 473 functions with 3,159 approved
and 2,922 residual sites each. All 14 K tests passed on optimized native,
native ASan/UBSan and Pilot. The 1,506 fixed vectors comprise 142 node
cases, 92 codec cases, 445 session calls and 827 browser calls. The
session trace compares 43,605 reply words. All 39 browser exports ran
and the out-of-bounds transition read trapped on both modules.

All six million generated comparisons matched. Of the native inputs,
651,902 chains, 139,749 transitions and 327,386 gesture programs were
accepted. All 62 seeded changes failed their semantic check. Disabling
the session failed 12 original tests, disabling the codec failed three
and disabling Wasm delegation failed the Rust comparison. All 13 original
tests and ten extra cases passed through the working K adapter. The
unchanged web consumer passed one Bun test with 22 expectations.

For a separate reproduction I replaced the primary test adapter's codec
in scratch with the original Rust codec. All 23 tests passed. Disabling
the K codec bindings left all 13 stock tests green, causing the required
failure at WM_SKIP=codec. This detects the substitution the reviewers
found. See AUDIT-RESPONSE.md for the guard checks and limitations.
