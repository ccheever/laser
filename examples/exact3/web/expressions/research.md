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
