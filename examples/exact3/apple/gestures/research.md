# Gesture session study

## What runs

The bridge takes motion events, converts the lifecycle tags to the stable
C state and publishes the entire batch. A batch can contain both a
lifecycle and haptics or commits. Two independent FIFO stores retain the
latter. K scans the old live prefixes and new tags to compute grants.
A short grant for either transfer array leaves both queues unchanged.
A detach first excludes both old prefixes for the removed node, then
includes cancellation events from the runtime. The same node can occur
in both sets. Filtering after concatenation would lose a cancellation.

The source snapshot is a synchronous callback. Gesture code has no right
to read a scene, decode a Held pointer or keep a borrowed ID. The
projection copies the row while it is live. K checks the UTF-8 split and
geometry, builds a stable list/slot/handle permutation and chooses the
first matching list for duplicate IDs. A header with zero lists still
needs to clear a previously populated owner. The consumer uses the
frozen AppleReorderRow contract. The isolated tests supply the original
Rust snapshot producer and both scene layouts.

The published Exact3 motion group supplied its K engine, runtime,
recognizers, parser, reorder implementation, math, number conversion,
UTF-8 and typed Rust facade. No additional Exact3 crate was implemented
here. The local join reuses its num_utf8. No direct platform math call
was added in this group. The original motion data and files in vendor
are unchanged. The motion archive has the applemotion prefix.

## What the comparisons show

The oracle compiles the reference gesture module with the original C
row declarations and stock exact-motion. It appends a probe for private
state. The adapted oracle substitutes the three facade files and the K
motion library. The same driver runs both. Raw output includes the
lifecycle order, partial haptic drains, both remaining queues, commit
wire IDs, caps, errors and raw floating bits. Queue inputs use an LCG
seeded with 0x69a41b2d. The 179 rows break down as follows.

| Input | Count |
|---|---:|
| Pointer batches | 24 |
| Stateful event, detach and independent drain sequences | 40 |
| Nine-component viewport checks | 63 |
| Reorder payload limits | 6 |
| Style updates | 21 |
| Scroll arbitration | 25 |

A portable replay starts at the observed motion batch for pointer cases.
The end-to-end native comparison also runs the recognizer. Only the
native tests exercise the physical visitor and pointer ABI. The six
focused tests use three original gesture unit tests, two snapshot tests
and the unchanged exact-apple-images consumer. They do not establish that
the full Cargo suites pass. The portable component uses the same K source
on all test arms. K-only tests cover short grants, stale completions,
invalid geometry, callback ordering and private projections.

## Friction and misses

* The three K replay arms caught a deleted slot-height guard in isolation.
  One original Wasm fault run accepted it. The specific cause was not
  established. Each run now creates a fresh directory for the source,
  schema and module. A separate case distinguishes signed zero, the
  smallest positive subnormal, negative values, infinity and NaN.
* The first queue trace used a runtime upper bound from a header. Lean
  rejected the cutpoint and all forty callers. The test now stops at
  the live length inside a loop over the fixture capacity.
* A grouped edit declaration left only the first slice writable. Each
  mutable destination now has its own edit qualifier.
* Cargo emits hashed rlib paths. Using the directories from the build
  messages fixed an initial E0463. The motion crate forbids unsafe code.
  Its generated FFI bindings have to be compiled as their own rlib.
* The checks sample faults with seed 19. Three per file cannot establish
  complete boundary coverage. Handoff, registration failure and the full
  drag and spring sequence have more native than portable coverage.
* The header, slot indices and transfer plans live in K operations over
  lent storage. Rust still owns typed backing allocations and parts of
  the invocation sequence. The host also holds string and event objects
  across a borrowed call, maps typed errors, and drops the two opaque
  owners. The Rust adapter is substantial and stays outside port totals.

## Pin change

The motion build on 91ed8193 failed Lean certification for base_cbrt,
base_m_f_large_angle and the decimal readers and their callers. A seven
line function with a loop ending at a fresh local unsigned remainder
reproduced the cutpoint error. The temporary join now expands just five
bindings at this pin. For unsigned x and positive n, floor(x/n) times n
cannot exceed x. Subtracting that product returns exactly x modulo n.
The release build passed the same Lean gate. The committed vendor copy
was left intact.

## Timing and memory

The stock and adapted executables register a detent DSL, perform down,
move, move and up, drain both queues, and drop the session 1,000 times.
Every pair produced checksum 27,000. Both builds use the pinned rustc.
The stock motion crate is built in release mode and the adapted side
links both Lean release archives. The Rust drivers use optimization,
abort-on-panic and one codegen unit. The measured interval covers the
transactions. Peak RSS comes from the whole process.

| Median of seven on 91ed8193 | Time, ns | Peak RSS, bytes |
|---|---:|---:|
| Stock | 533930250 | 2818048 |
| K with typed adapters | 1320521541 | 2965504 |

One warmup pair preceded seven alternating pairs. The shared host was
heavily loaded. The K path took about 2.47 times as long and used 147,456
additional bytes at the median. The driver includes facade construction
and temporary event copies. The experiment cannot attribute their cost
separately. The raw observations are in baseline.json.

## Final evidence and blockers

Compiler 91ed8193, Exact3 fa6a2bcc, rustc 1.100.1 on macOS arm64.
The release join certified 108 sites and kept 73 runtime checks. Three
repeat verifications gave 108 of 181. An earlier invocation on the same
join reported 107 of 181. The reason for that difference is unknown.
The Wasm test build certified 777 sites and retained 120. Its module was
28,368 bytes. Optimized native, ASan/UBSan, Pilot and Wasm each passed
187 checks. All 179 adapted and reference observations compared equal.
The final sample refused 12 of 12 faults with no timeouts.

The unchanged session and inputs suites ran together after the full
images build failed. Counts below are per package. Focused runs overlap
these tests and are not additional coverage.

| Package or target | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-apple-session including 47 unit tests | 80 | 2 | 0 |
| exact-apple-inputs | 58 | 0 | 2 |
| exact-apple-images gesture_reorder_abi | 1 | 0 | 0 |

The full image lib tests have seven compilation errors in files identical
to the pin. Six calls in input_order_tests.rs pass None for a bool at
lines 105, 194, 252, 336, 420 and 498. The mutable session borrow at
navigation_tests.rs line 116 conflicts with a read of the shown revision
at line 127. The build stops before the session tests can execute. The
check retains that failed command and runs the other targets separately.

Two of the 20 source_contract tests failed in the adapted workspace. The
same two tests compiled from the original source and run on the stock
tree failed with the same messages. Swift has 23,066 lines against a
23,000 ceiling and native-views/ModuleCarrier.swift contains a static var.
Neither test nor any Swift file was changed. The default check exits 1.
The independent sample and integration commands were run separately
while the default check was being extended. Their results are included
in evidence.json. Rung 3 is not claimed.

The repository-wide npm gate timed out in all four subprocesses and
exceeded its 60-second budget in 94.72 seconds. The component runs passed
seven budget categories, 22 budget tests, issue formatting and the LLP
reference scan (299 documents, 2,028 references, no errors).
