# Patterns, resource bindings and component checks

The caller lends parsed syntax, component and scope references,
type shapes and ordered provider replies. K selects visits and
publication sites and writes diagnostics. Temporary storage belongs
to one invocation. On a short output the caller discards the reply,
grows both scratch slices and repeats the query.

| Rust entry | K entry | Ownership |
|---|---|---|
| each::args_scope, visible, answer, gate | ct_patterns_each | Cursor precedence, item and key checks, reply wrapper and gate decision |
| owned::host_rows_by_placement | ct_patterns_owned | First matching host resource, device fact exemption and refusal |
| persist::check | ct_patterns_persist | Child and root checks, slot selection and repair message |
| properties::check_requires_list, check_component_properties | ct_patterns_property, ct_patterns_old | Action binding, clause order, rewriting and refusal |
| match_arms::classify, check_arm_pattern, check_exhaustive, arm_bindings_lenient | ct_patterns_classify, ct_patterns_arm, ct_patterns_cover | Subject, bindings, coverage and missing cases |
| match_arms expression, view and owner checks | ct_patterns_visit | Ordered scope and expression requests |
| injects::check_injects | ct_patterns_inject, ct_patterns_supply | Provider resolution, cache and visits |

## What crosses the boundary

The adapters lend well-formed typed syntax through `oracle/pa_input.rs`.
Names travel as UTF-8 ranges. Expression rows use preorder numbers
and exclusive subtree ends. Arm rows carry the ordered declarations,
prior coverage and actual bindings or literals. The first output word
reports how many new entries to publish. A failed arity check still
covers its variant, and a failed literal still covers the earlier
literals. Subsequent words select payloads by position and declaration.
All numeric selectors use little-endian u32. The high result word is
a status, the low word a byte count. All ones requests a fresh loan.

`providers.lsrk` and `injects.lsrk` own the task stack, provider chains,
slot captures, memo entries and scope IDs. A task carries the component
and site depths separately. A non-slot component publishes a memo entry
on the return task. Slot fills point to the pending use's caller frame.
A closed component visits the fill directly. Provider groups are
interned by parent and immutable declaration range. Two different
declarations with equal values can therefore cause separate visits.

For each step, the caller decodes a triple of provider operation,
source index and argument. It materializes only the requested scope,
calls the named inference, action shape or compatibility provider and
returns its result. A refusal discards the remaining requests. The
application owns typed values, diagnostic sinks and scope storage.
K scratch has one owner per call and no references survive return.
The standalone graph selects source-ownership predicates from the
unchanged vendored Plan definitions and borrows the existing type
checker helpers. The joined graph shares those definitions.

## Verification

Run `./check.sh` here with the compiler, Lean checker, Cargo target,
Laser cache and reference variables described in the parent README.
Use `./check.sh build` for K alone, `./check.sh audit` for the
seeded per-file audit and `./check.sh bench` for the performance
comparison. The ordinary gate also checks every directed edit.
The scratch reference records provider visits and result selectors.
A separate comparison compiles the original modules without those
observers, compares errors, values and scope effects, then suppresses
each K export in turn. The generated run also checks every export's
presence in each iteration. Original inline tests in persist and
match_arms are copied unchanged. See [the research notes](research.md)
for limits and measurement details.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 1949 |
| Rust projections | 408 |
| Rust adapter | 1003 |
| Rust benchmarks | 114 |
| Python | 519 |
| K private probes | 101 |
| Shell | 24 |
