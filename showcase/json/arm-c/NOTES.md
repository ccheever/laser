# Arm (c): scalar Laser through the C emitter

[observed] `parser.lsr`, `number.lsr` and `utf8.lsr` implement all three
tiers of `../CONTRACT.md` in the existing v0 subset. `utf8.lsr` reuses the
scalar range algorithm of the UTF-8 showcase, copied into this lane. The
parser uses borrowed input, caller-supplied `inout List` buffers, flat value
records, checked integer conversions and recursive direct calls. A reachability
call in `main.lsr` retains `json_parse`. No `E_UNSUPPORTED` feature blocked
these tiers, and no compiler file was changed. Source formatting and `#[id]`
assignment use the existing `laser fmt` command.

[observed] The build invokes:

```sh
laser build showcase/json/arm-c --target native --emitter c --out OUT/laser-native
```

[observed] The CLI also builds its own disposable executable. The harness
instead includes the **untouched emitted `main.c`** in `bridge.c.in`, renames
its unused `main`, and compiles that translation unit twice with
`clang -std=c11 -O3|-O0 -mcpu=native -ffp-contract=off -fPIC -w -c`.
`build.rs` extracts the emitted view/list/record type names from the entry
signature. C static assertions check record sizes and field offsets. The
bridge lends buffers, checks the public size/tier boundary, returns initialized
prefix counts and asserts that the emitter's allocation/growth counters do
not change. It performs no indexing, parsing, unescaping or number refusal.

[observed] Laser returns numeric source spans after syntax/range checking.
The **same timed Rust `convert_numbers_outside_claim`** as arm (a) supplies
numeric values for end-to-end tape comparison. This host adapter is named
outside the proposed proof, as RFC §3.3 requires; decimal overflow and integer
range refusals remain in `number.lsr`. Tier (i) does not convert values in the
scalar arms. Both optimization levels contain the same emitted source and
runtime checks. C `-O0` still uses an optimized Rust harness and host conversion.

[inferred] The large `-O0` gap measures a real deficit for a near-identity
proved lowering: per-byte calls, checked arithmetic, bounds checks, temporary
`Option` values and stack traffic remain without clang's optimization.
The profile does not assign cycle shares to those individual causes. A proof
route should use an explicit bounded parser stack: the native C emitter can
express recursion and `loop`, while the pinned verification fragment excludes
both. This S0 makes no claim that its source is already accepted by that
fragment or that its C words are proved.
