# Data seam trials

## First slice

The harvested manifest case gives eleven names. Another 32 use seed 42.
Changing the leading character check admits a digit and fails the replay.
The optimized, sanitizer and Pilot results agree, as does Node running the
freestanding module. Lean approved the one site on both targets.

[Paired samples](oracle/bench.txt) give round, Rust ns, K ns for 550,000
preload validations with identical boxed name replacement per arm.
Round zero warms the process. Order alternates. Counts must agree.
Rust was faster in all nine measured pairs. Peak RSS was 2,162,688 bytes
for the combined process. This includes the driver and gives no per-arm
allocation delta. Neither integrated parity nor adoption is established.

The full workspace tried to resolve an unrelated ibex-bc Git checkout
offline. The isolated workspace links the original crate directories
and prunes a copy of Cargo.lock offline. Builds and tests use locked
resolution. Thin LTO consumes Rust bitcode before the Apple link step.
Apple ar rejected rcsD and ld64.lld rejected the SDK's arm64e.x1.
The runner uses llvm-ar and drops the lld selection for Apple clang.

## Request policy

The first wider replay covered 400 observations, including mixed work
flags, repeated names, empty options, deadlines, path boundaries, all six
failure kinds and u64 upload counters. All 23 individual mutants failed
at runtime. The K declaration slicer keeps the transitive callees for each
mutated case to reduce repeated native builds. The main replay uses the
entire joined module. Lean left 267 of 982 sites checked on each target,
including vendored code. Static messages cross as tags. The ABI still
needs a Rust facade for the original Vec, String and closure signatures.

Vendor inputs are base snapshot 002, canvas, grants, js/value, num and
plan from the lane checkout. Shared types are byte copies. The join uses
grants' Unicode-aware whitespace, UTF-8 validation and parsing helpers.
Nested records and edit parameters still need a join at this pin.

## First integrated run

The scratch overlay replaced 34 method bodies. The seam passed 60 unit
tests, two integration tests and a compile-fail doctest. The dependent
exact-logic-abi passed 31 tests including cache spelling over the module
codec. The adapter checks that test sources remain byte-identical.
Rung 3 on a partial row applies only to the selected decisions. The
rest of the original crate still participates. Failure::error still has
its Rust constructor in this overlay, so its row remains at rung 2.

## Boundary parsers

662 comparisons passed in 56 groups. Exact3 accepts unpadded final
base64 pairs and triples. The local decoder validates these with a padded
four-byte loan to base snapshot 002. The seam's permissive field parser
and the strict decoded duplicate detector need separate handling. The
base JSON reader handles serde-style validation. The grants snapshot
supplies origins and IP predicates. Its own coverage lists incomplete
WHATWG and IDNA parity. The launch trace exercises misses, hits and
negative caching. Process-wide races remain unverified. These rows stay
at build evidence pending their mutation runs.

The overlay now replaces 60 bodies. All 94 integration checks passed
and all 46 seeded edits failed. Closed identifiers use binding tables
when a Rust signature requires static text. The launch shim holds one
mutex across a K lookup and any requested environment read. K chooses
the row, retention, miss caching, growth request and publication.
The single-threaded oracle does not establish cross-thread scheduling.

## State traces

The store replay records occupancy, publication, durability, revision,
copy charge and read outcome before and after two operations, restore
and read. It covers a single pre-indexed key at a time. The K log uses
offsets in an unpublished slab and restores the high water mark on
rollback. Tests include refusal under a missing capability and plaintext
discard on locked open. The socket traces compare sticky errors, code
and byte limits, mapper identity and stale tickets. Full canonical
projection, kept records, undo across other collections and host sharing
are still outside this comparison. An initial WebAssembly Lean failure
in the transaction replay cleared after extracting the iteration.

## Authentication

1004 observations, 84 replay groups, 71 mutations rejected and 88
integrated replacements. URL boundaries are indices. Percent decoding
uses base_scalar to replace malformed subsequences. Carrier selection
and callback comparison operate on the original UTF-8 bytes. The
diagnostic vectors check exact refusals and distinguish a fixture from
another URL carrying an id_token_hint. The equality fold has no
data-dependent exit in source. Timing properties of generated machine
code are unverified. An early link failure, redefinition of
laser_rom_replay_SEAM_AUTH_URL, was a duplicate constant in the join.
The existing request constant is now the only definition.

## Fetch and typed values

The hosted join includes the unmodified js/value graph, JSON pointer,
GraphQL, projection and encode paths. The shared DAG and both 64-field
orders come from the test's own PlanBuilder setup. The harness transports
rows and typed values as little-endian payloads. A synthetic root record
contains the variables. K validates and sorts those rows and converts
number tokens to ECMAScript output with the num dependency. The portable
visitor counts values, including containers and excluding object keys.
An adapter binding name collision (word) was fixed with le_word.

The hosted ABI assumes well-formed topologically numbered plan rows.
Non-topological user-built plans, depth limits on invalid requests and
field-specific diagnostics on bad arguments still need parity. Rust
retains header iteration, secret callbacks, serving-origin lookup and
conversion of Plan rows and owned Result values. The read side uses
jv_project_source for valid plans. Only basic projection, JSON pointer
and GraphQL outcomes are differential here. The js/value Arena backend
cannot build on wasm32 at this pin. The portable part runs on both
targets. The hosted test count includes two unchanged dependency tests.

The original Plan value writer has two numeric policies for negative
zero. Mode 1 preserves shortest output, mode 2 maps negative zero to
zero. The seam's local event reader substitutes for unavailable plan
value traversal. Num and base supply number and JSON text primitives.
The preload adapter builds the marker in K. Opaque parser identity and
actual lookup still use the host callback.
