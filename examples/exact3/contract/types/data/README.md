# Static data

Run `./check.sh` for original Rust observations, three K test arms,
Wasm, directed mutations, adapter suppression, generated comparisons
and original crate tests. Use `build` without Rust, `audit` for independent
sampling and `bench` for paired declaration and whole-checker timings.
This module exposes only the crate-private `static_data::declare`.

## Ownership and order

The Rust adapter lends names across the five declaration namespaces.
K checks for collisions before requesting the common type resolver.
A schema loan contains the resolved type tree with display spellings
from the type provider, shape and variant fields, earlier binding bytes,
raw refinements and source metadata. K selects the initializer, path or
file refusal. Only successful candidates enter the caller's Shapes map.
A later refusal preserves all earlier bindings.

The JSON reader borrows UTF-8 and a display path. K owns the cursor,
frame stack, key set, numeric conversion, errors and JSON Pointer.
A scalar starts with its kind. A container adds its byte size and
count as two little-endian words. Strings and object keys start with
a byte length. Floating values retain their exact bits. Syntax loans
add tags for names, unary operations, option constructors and calls.
The schema, syntax and path arguments are private projections of
Rust strings or the corresponding checked K providers. They borrow
valid UTF-8 and in-range type, field and variant indices. The JSON
and earlier Plan byte streams are untrusted. K checks their encoding.
Byte positions identify existing syntax spans. JSON diagnostics use
the path or declaration span.

The evaluator walks a stack in caller-lent scratch. It checks field
names in source order and validates values in declaration order.
It emits canonical Plan bytes, including zeros for inactive variant
fields. It applies the last matching refinement before popping the
frame. A short loan discards the candidate and retries with more
storage. A successful call transfers only the used byte prefix.

## Evidence

`oracle/decl_cases.rs` exercises the actual publication API as well as
the source protocol. The shape owner retains successful bindings
and releases them with the rest of the check. All temporary schema,
tree and scratch leases end with a declaration. The suppression test requires each missing K
entry to change a full-API observation. The generator compares JSON,
namespace lookup, source resolution and prior Plan value decoding
against the original Rust implementations. The JSON reader can
reject invalid UTF-8 at the byte boundary before a Rust str exists.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 1267 |
| Rust projections | 268 |
| Rust adapter | 142 |
| Rust benchmarks | 107 |
| Python | 326 |
| K private probes | 281 |
| Shell | 24 |
