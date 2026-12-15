# Contract type driver

The driver closes the crate graph. Scope queries borrow the frame
indices, one first-match row per frame. K selects the innermost
match, rebases item, index and bound references across region frames
and preserves other local indices. Ordered write records carry all
four span coordinates and the local id. The latest matching write
wins even if its id is the largest u32. K also filters generated
names and actions before the syntax suggestion service runs.

A branch retains a reference to its immutable component label and
its borrowed frame handles. Push and pop requests publish K's frame
kind and length. Adding a name selects the mutable frame, where the
frame service copies shared payloads before publication. Callers
retain result handles through the check and release them together.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 216 |
| Rust projections | 63 |
| Rust adapter | 165 |
| Rust benchmarks | 0 |
| Python | 401 |
| K private probes | 10 |
| Shell | 24 |
