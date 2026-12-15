# SDUI wire observations

## What runs

The joined production module has 2,796 local K lines and 336 unchanged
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
crate. The first-party SIR1 acceptance sample is small. This is weaker
evidence than the 8,192 extra style preset and table comparisons.

## Replay and negative controls

The recorder redirects imports in a scratch copy of all six stock test
cases and records 545 observations. It separately records 233 boundary
and seeded observations. Rebuilding the oracle must match the pinned
decompressed bytes before replay. A million-byte all-zero push is
represented compactly and expanded back to the full input by K.
The stream replay checks raw frame order, re-encoded frames, totals,
pings, error latching and reset. Graph answers contain all values,
series point bits and operation counts. A turn that exceeds 4,096
operations checks retained state and a later successful retry.

| Group | Observations |
|---|---:|
| Frames and credits | 114 |
| Graph | 32 |
| Hash and display | 75 |
| Presets | 21 |
| Streams | 457 |
| Events | 13 |
| Layout, requests and diagrams | 66 |

The groups are batched into 11 K tests. The seven vendor tests also run
in all three arms. Requests from a recording measurer are compared in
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
tokens set the stack to 8 MiB. On compiler dc92ac9b plain integer record
imports cannot replace this join. Record arguments and results cross
files here, and SwTurn and SwSplit also need bool and f64 fields.

## Baseline protocol

One invocation of check.sh bench runs the release skeleton ID workload.
Both implementations process the same seeded 4,096 bytes 4,096 times
per sample with alternating order. Compare checksums and retain all three
raw pairs and the shared process peak RSS. The workload covers hashing
and the native call boundary. It provides no graph or layout timing.

## Final run

All 18 three-arm tests passed and Node ran all 11 replay groups. All
20 source mutations were refused. On native Lean approved 1,184 of
1,995 production sites with 811 residuals. The Wasm replay build
reported 1,304 of 2,228. The six stock tests passed on the oracle,
then all six and all 17 exact-sdui-host tests passed over K. These
are runtime integration results at rung 3.

The single bench invocation produced the following elapsed times
with checksum 7880449657732362240 in both implementations.

| Pair | Rust ns | K ns |
|---|---:|---:|
| 0 | 17,133,189 | 16,991,341 |
| 1 | 17,038,369 | 17,014,243 |
| 2 | 16,997,011 | 17,146,944 |

The shared process peaked at 2,392 KiB. Each implementation was slower
in at least one pair. This short run gives no reliable speed ranking.
