# Expression writer study

## Retained rows

Use seven alternating pairs of 500 rewrites of resource.js with Parsed and
resources enabled. Compare median elapsed nanoseconds with an extra Rust
control per pair. Include owned input creation, output allocation and
release on both sides. Require exact bytes first. The benchmark compiles
the unmodified Rust wire and replace_once bodies with preselected plan
facts and rustc -O, alongside the release K library. See baseline.json.
K takes about 16.6 ms versus 0.87 ms for Rust on the first run. The
combined process high water mark is 12,260 KiB on Linux. It includes
startup costs and cannot attribute allocations by implementation.
K validates UTF-8 before scanning every byte for the hook and has a
separate output reservation. These costs warrant profiling. Keep Rust.

The expressions group borrows base snapshot 006 validation unchanged.
Until the events group has a compatible K hook, web_expressions_hook
implements the portion of events::replace_once this writer uses.
The initial standalone replay uses exact Rust bodies with fixed flags.
The Cargo harvest separately adds a private test module in scratch to
exercise the crate with real compiled plans.

## Print and scalar values

The Cargo test module reproduced the 70 initial vectors. The expanded run
covers all 124 dispositions, arity and page fields for every opcode,
one-pass substitution, script definitions, scalar conversion and option
refusal. 475 Rust vectors plus one ABI test passed on the three arms.
The linked adapter passed the 21 tests selected by module including the
ignored browser fixture generator and hourly comparisons. The original
lower_checked still controls these calls. These results do not establish
a replacement for finite analysis or expression interpretation.

The K join uses the unchanged num decimal and shortest digit implementations
for ECMAScript output and exact-plan's operators, reader and literal formatter.
Numeric records stay local. WebSpan comes from the lead's imported types.
To preserve plan_utf8's no_alloc contract we join base_scalar and
base_validate from snapshot 006 in the same translation unit.

## Reader and lexical scope

The K reader decodes plan bytes and keeps operand, local and branch
arenas. Printed entries are offsets into append-only scratch. Scratch
and the helper delta are unpublished until a single result remains.
The reader accepts packed value/index name pairs and per-instruction
payloads for strings, slot numbers, record widths, derive outputs and
resource shapes. These are provider facts. A pre-lowered derive body is
weak evidence for the caller and earns no coverage for its computation.
The lexical writer separately handles named and routed frames, shifts,
component slots and outer-read edges. The integrated web build still
uses Rust to traverse arms and associate owners with frames.

The private test harvest covers primitive and function programs, then
compiles the original expression fixture and inspects its bindings.
Six initial reader mismatches exposed missing constant conversions and
parseNumber folding. Reusing stdlib decimal parsing and distinguishing
literal, local and projected entries fixed the sampled outputs. The
reader checks one result and normalizes three lexical refusals to -16.
This loses diagnostic detail. Full finite choices, lazy ordered
statements, multi-error collection, action transactions, component and
style contexts have no differential claim. The helper mask is sampled
separately in wasm. It has no full comparison against a census.

A second table drives the original refusal, option, string join and page
budget code over each opcode and each function, with fixed refusal input
from calls. The predicate for runtime access is extracted verbatim from
the active walk. The walk itself belongs to another group. The temporary
harness at oracle/quick.py can relink the pinned Cargo test dependencies
with the injected test modules when a longer Cargo test holds the shared
build directory. The default check regenerates with Cargo instead.

## Authored attributes and resources

The field writer validates literal keys, handles option omission, emits
native spreads and defers nonconstant checks to the same JS helper as
Rust. Callers supply successfully admitted paint rules. We have local
copies of the data-name predicates until projection exposes a compatible
entry point. JSON and inline script escaping reuse base 006 scalar
validation and escape routines. Constant folding decodes a string map,
sorts by UTF-8 key and replaces duplicate values. The sorted array can
move a quadratic number of entries. Malformed maps request live lowering.

The guard writer verifies each hook after the preceding replacement,
including the nested gates call. The standalone Rust extraction tests
the original turn, template and replacement bodies. It injects slot
and recovery facts. The original plan walk is outside that comparison.
No network or browser installation is required. The 21 focused tests
include a recorded browser comparison and a generator. They do not run
a new Chrome recording.
