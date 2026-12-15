# Typed holes and verification syntax

K reads and writes the public `HoleInfo` diagnostic message.
The caller lends context, expected type and flat name/type slices.
The read result contains length-prefixed strings and a sentinel
between candidates and scope pairs. Nested brackets and quoted
commas affect scope splitting only. Strings use Rust whitespace
through base snapshot 006. An absent diagnostic is distinct from
a short result, which requests a fresh loan.

K walks the frame sizes inward to outward, inserts visible names
into a scratch hash table and emits row selectors in encounter
order. Borrowed type and payload queries provide independent
unification and event answers. K selects eligible reference kinds,
compares arities, checks parameter compatibility and admits erased
actions only at action sites. The caller materializes the names
and type displays selected by K.

Publication uses a stable merge over four-coordinate spans. Two
runs share one scratch slice. The earlier occurrence wins, including
a previously recorded site or an authored site before expansion.
The published scope map is the Rust return object. K decides which
diagnostics to suppress using requested locations and the recorded
holes in declaration subtrees. See [coverage](coverage.csv) for the
parts that remain in the reference implementation.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 1954 |
| Rust projections | 221 |
| Rust adapter | 1849 |
| Rust benchmarks | 128 |
| Python | 451 |
| K private probes | 196 |
| Shell | 24 |
