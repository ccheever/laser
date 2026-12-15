# SDUI wire observations

## What runs

The joined production module has 2,887 local K lines and 336 unchanged
vendor lines. The K library owns frame structure, allocation within
caller-provided slices, credit accounting, stream latching, staged graph
updates, math measurement order and placement. Status zero publishes a
prefix. No Rust parser, evaluator, formatter, libm or layout routine
participates in the K path. The original implementation remains the
independent reference. See README.md for scaffolding line counts and
the typed tape contract.

A scratch Cargo workspace was necessary. The first workspace test failed
with “can't checkout from 'https://github.com/expo/ibex3': you are in the
offline mode (--offline)”. The isolated recorder uses the original
source paths and pruned offline lockfile. The separate integration
workspace builds a package under the original wire name with its lib
path set to oracle/adapter/lib.rs. The scratch host manifest points to
the adapter and original local dependencies. A scratch engine-wire copy
adds two accessors to transfer otherwise private credit fields without
repeating the charging logic in Rust. Neither test suite is edited for
integration. The early empty adapter failed with unresolved imports,
then host/src/leaf_scene.rs reported “unresolved imports” for
decode_diagram_labels, decode_math_ast and layout_math. Adding the
remaining K forwards resolved those errors.

The generated public Rust declarations contain data types, constants
and conversions between integer tags and Rust variants. Most bridge
lines convert nested Rust enums to fields and back. The two graph
prefixes are authoritative. Rust additionally holds owned views for
borrowed accessors. The adapter rebuilds the definitions and reserves
scratch on a turn, so graph timings through this bridge would include
substantial conversion and buffer management. The Rust bridge uses std
and runtime FFI calls for preset methods. Const contexts and no_std
consumers have no integration evidence.

## Numerical and structural decisions

The decimal example supplied the limb multiply and borrow idioms.
The fixed renderer expands the significand into 32 digits to cover the
binary64 cap above u64. The shortest renderer keeps separate midpoint
margins. The base numeric writer switches notation at a different
exponent, so decimal.lsrk keeps SDUI's JSON contract. The first slice
preserved wrapping FNV arithmetic and matched 1,025 seeded prefixes.

libm.lsrk adapts the parts of libm 0.2.16 needed for the graph. The
license and Sun notice accompany the code. Modulo uses binary long
division. The native harness checks 10,240 additional evaluations of
log, pow, exp and mod, including subnormal operands. This is sampled
binary64 agreement. It cannot certify correctly rounded results for
every input. The layout code likewise preserves f32 evaluation order.
It walks from run or rule to parent for each translation, because
summing translations first changes rounding. The radical index is
measured after the body and drawn before it.

There was no numbered snapshot at coordinator merge ede7efbc. The
vendor copies of base/text and engine/wire/budget match that checkout
byte for byte. They supply UTF-8 scalar decoding and validation, engine
limits, saturating addition and budget checks. Local budget.lsrk models
remaining credits. Local style_ir.lsrk ports the bounded exact-core
SIR1 checks used here. The full core styling pipeline is outside this
crate. The 662 standalone SIR1 fixtures take their verdicts from Rust
frame decoding and cover nonempty rules, order, values and subscriptions.
The native harness also runs 8,192 style preset and table comparisons.

## Replay and negative controls

The recorder redirects imports in a scratch copy of all six stock test
cases and records 545 observations. It separately records 2,026 boundary
and seeded observations. Rebuilding the oracle must match the pinned
decompressed bytes before replay. A million-byte all-zero push is
represented compactly and expanded back to the full input by K.
The stream replay checks raw frame order, re-encoded frames, totals,
pings, error latching and reset. Graph answers contain all values,
series point bits and operation counts. A turn that exceeds 4,096
operations checks retained state and a later successful retry.

| Group | Observations |
|---|---:|
| Frames and credits | 455 |
| Deep checked encodes | 6 |
| Aggregate string budgets | 2 |
| Maximum vector scene | 1 |
| Graph | 54 |
| Numeric evaluation | 200 |
| Hash and display | 141 |
| Presets | 27 |
| SIR1 | 662 |
| Streams | 478 |
| Events | 48 |
| Names and tags | 300 |
| JSON numbers | 21 |
| Layout, requests and diagrams | 176 |

The 2,571 observations form 60 replay tests. Another 21 tests exercise
private state and misuse. Seven vendor tests run in all three arms.
Requests from a recording measurer are compared in
order. Replaying its answers and using the built-in proportional path
both have to match Rust geometry. An extra native case uses a 300-item
row inside 20 nested rows and provider-specific metrics, exercising
standalone layout beyond the AST wire limits. All 300 runs matched.

One negative control initially survived. Replacing the checked string
cap with five let all ten tests in that mutation run pass. Added checked
WidgetEvent encodes with 5, 63, 64 and 65 byte actions and kept the edit.
Each mutation now needs an actual failing test in its target group.
The negative controls sample specific decisions. They do not prove
every combination of simultaneous validation errors or every malformed
byte string. The public K tape API assumes structurally typed fields.
Only the wire byte decoders accept arbitrary binary input.

## Compiler and authoring

On the first compiler the decimal cap 1e30 produced “expected `)`;
found `e30`”. A full decimal literal worked. The first JSON build
reported “function 49 failed Lean cutpoint check, function 50 failed
Lean cutpoint check”. Moving the record field bound into a local fixed
both. The layout loop likewise needed a local step count. The expanded
replay initially failed the Lean cutpoint check in sw_replay_graph and
sw_replay_math. Extracting the comparison for each observation fixed
both. These checks cover portable K claims. Remaining bounds and
arithmetic checks are recorded in evidence.json.

The Wasm driver needs the laser_ symbol and a separate build without
--emit-abi. The first Wasm invocation with --wasm-ld-arg=... failed
with “RuntimeError: memory access out of bounds”. Separate argument
tokens set the stack to 8 MiB. Use
`--wasm-ld-arg -z --wasm-ld-arg stack-size=8388608`. On compiler dc92ac9b plain integer record
imports cannot replace this join. Record arguments and results cross
files here, and SwTurn and SwSplit also need bool and f64 fields.

## Baseline protocol

One invocation of check.sh bench runs the release skeleton ID workload.
Both implementations process the same seeded 4,096 bytes 4,096 times
per sample with alternating order. Compare checksums and retain all three
raw pairs and the shared process peak RSS. The workload covers hashing
and the native call boundary. It provides no graph or layout timing.

## Audit follow-up

Native multiplication by an inline decimal literal widened a product
in script positioning. Binding all f32 arithmetic literals to typed
locals restores the reference rounding. A separate checked-encode issue
came from applying graph evaluation depth to an encoder preflight.
The preflight now counts pending children and temporarily links nested
interpolation records on the caller's typed tape. It needs no recursion
or additional depth bound. See AUDIT-RESPONSE.md and evidence.json for
the failure reproductions, mutation results and rerun.

A later mixed-row test at f32::MAX also exposed the negative quiet NaN
that x86 emits for invalid infinite coordinate differences. The K bit
conversion dropped the sign. The sign chosen by sw_shift agrees for
that case but can differ for a NaN width supplied by the caller.
Seven custom width cases now cover both NaN signs, a nonzero payload,
positive infinity, both zeros and a negative finite width. The recorder
canonicalizes only NaN geometry results. Replay accepts either sign and
any payload for these results. All other geometry remains bit-exact.

The final clean archive run at compiler 378c10b8 passed all 88 three-arm
tests and all 81 local Wasm exports. Lean approved 1,197 of 2,041
native production sites with 844 residual checks. The Wasm replay
build reported 1,682 of 2,707. All six unmodified wire tests passed
on the reference and again over the K library. The 17 dependent host
tests passed against the adapter. The separate K-only run used a
directory with no Rust files or Cargo manifests.

## Original baseline

The single bench invocation produced the following elapsed times
with checksum 7880449657732362240 in both implementations.

| Pair | Rust ns | K ns |
|---|---:|---:|
| 0 | 17,133,189 | 16,991,341 |
| 1 | 17,038,369 | 17,014,243 |
| 2 | 16,997,011 | 17,146,944 |

The shared process peaked at 2,392 KiB. Each implementation was slower
in at least one pair. This short run gives no reliable speed ranking.
