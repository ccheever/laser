# Refinement facts

The checker consumes scoped expressions, resolved declarations and
scalar refinements. The caller retains the parsed file, type objects
and spans. K returns either an updated snapshot, a request for another
syntax handle, a fact or an ordered diagnostic. The crate's sink
decides which diagnostics survive.

| Rust source | K exports after the `ct_facts_` prefix | What crosses the boundary |
|---|---|---|
| `refinements/domain.rs` | `interval`, `describe`, `store` | Endpoints, sequence tag, immutable environment and published replacement |
| `refinements/eval.rs` | `guard`, `narrow`, `eval`, `project` | Operand views, branch effects, field selectors and static Plan bytes |
| `refinements/mod.rs` | `visit`, `flow`, `merge`, `targets`, `ingress`, `verdict` | Scope and statement effects, branch columns, target selectors, graph and diagnostic text |

The Rust adapter flattens borrowed syntax, calls the surrounding inference
API, lends candidate bindings and applies K's decisions to the current
scope. It translates diagnostic codes back to the existing static IDs.
The checker uses the existing declaration indices. Scope snapshots,
owned syntax handles and the error sink are still Rust objects in this
experiment. See [the file ledger](coverage.csv) for the replay status.

## Snapshot and result formats

An interval carries the binary64 endpoints in little-endian word pairs.
Bit zero of its status excludes NaN. The next two bits distinguish
unknown, empty and nonempty. The ordering of a pair of bounds may be
inverted by contradictory guards. Its negation preserves that fact.
NaN is compared by class in the one-step rounding probe. Every other
floating result is compared by bits, including both signs of zero.

K orders each snapshot by UTF-8 key bytes. A row is a four-byte key
length, the key, a four-byte status and two eight-byte endpoints.
An empty slice is an empty scope. Lookup returns either absence or
one fact. Publication returns the next image and a change bit. The
host keeps one image for each live environment or function summary
table. A branch copies its parent. A merge enumerates the parent
keys, so bindings introduced inside a branch cannot escape.
The caller drops an image when its scope ends. K never saves a pointer
into it. A short result returns all ones. The adapter discards the
candidate and grows the loans before retrying.

The same store indexes declaration handles and tracks local names.
A declaration key starts with its AST discriminant. Fields sort by
UTF-8, with a double NUL between fields and NUL followed by one for
a literal NUL. This preserves prefix ordering and keeps a property
distinct from a field with the same displayed name. K decides when
a later declaration replaces an earlier one. The adapter owns the
borrowed handle table and decodes indices only after a hit.

The visitor reads a preorder array of syntax tags and exclusive
subtree ends. It stacks one row index and one child ordinal per live
frame. It opens a scope before visiting a narrowed branch, verifies
constructor arguments after their subexpressions and releases that
scope before entering another branch. A property check follows its
argument and precedes the next sibling. The adapter consumes these
requests against the original AST and must end with an empty stack.

Ingress numbers record and tagged enum vertices separately. The
borrowed adjacency list is in field and variant order. K marks
vertices on entry, visits every child depth first and suppresses
repeated descriptions per root. The sink keeps only the first error
for a particular ID and span. To observe the complete traversal, the
reference harness reruns that root with the first reported refinement
removed until no error remains. It also compares actual sink errors
without this projection in the generated suite.

## Reproduction

Run `./check.sh` with the parent crate's documented environment. The
default path harvests the pinned Rust cases, checks exact agreement
with the committed vectors and runs the native, sanitizer, Pilot and
Wasm arms. Each directed variant is tested alongside its unchanged
control. Separate Rust builds run the reference and adapter, then
suppress each export in turn. The generator also checks per-iteration
export coverage. The public comparison separately reads all 18
programs from the pinned CLI interval-refinement test. It compares
type results and ordered errors with the same style predicate. The final overlay runs the unchanged type and analyzer
tests and compares their names and outcomes with stock.

`./check.sh build` stages only K sources. `./check.sh audit` checks
the mutation ledger. `./check.sh bench` measures isolated refinement
checking and the containing type checker. See [the research
notes](research.md) for how to interpret the timings.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 1710 |
| Rust projections | 480 |
| Rust adapter | 1447 |
| Rust benchmarks | 108 |
| Python | 470 |
| K private probes | 195 |
| Shell | 24 |
