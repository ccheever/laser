# contract/certify-validator in Laser K

## Interface and ownership

K names use the `cv_` prefix. Schema names denote checked values in the local document store. Fields and variant names follow Rust with its serde renames. Module reexports share the same entries.

| Rust | K counterpart | Owner |
|---|---|---|
| SAFE_INT_MAX, SAFE_INT_MIN | cv_MAX and negative counterpart | K binary64 integral limits |
| VarDomain, LinearIneq | cv_domain_wire and cv_ineq_wire | K domain lookup, terms and signed two-limb integers |
| ArithOp, SafeArithCheck | cv_op, cv_check_wire and cv_arith | K bound refinement and checked arithmetic |
| SplitRule, CertNode | cv_rule, cv_nodes, cv_split and cv_leaf | K branch assumptions, stack and rollback |
| Certificate, validate | cv_wire and cv_validate | K header, premises, step budget and proof rules |
| Validated, ValidationError, Display | cv_validate writes obligation and steps_checked or error text | K result publication |

## Calling K

`cv_run(t: Slice[u8], edit s: Slice[u32], edit tmp: Slice[u8], edit d: Slice[u8]) -> u64`

The caller lends UTF-8 JSON bytes in `t` and three disjoint, exclusive buffers. K validates UTF-8, allocates a flat tree in `s`, runs the operation and counts output bytes even after `d` fills. A zero return rejects the input. All one bits mean the workspace ran out. Otherwise subtract one for the required byte count, including for domain errors. Publish that many bytes of `d` only if they fit. On shortage discard the entire attempt and retry with larger buffers. On a trap discard the attempt with unknown charge. The caller accounts for the call and releases all buffers. K retains no references or heap state.

Pass a Certificate object directly. K checks its shape using `tmp` as a disposable encoding sink, then uses space after the tree for branch assumptions, coefficient accumulation and equality search. A valid proof yields the JSON pair `[obligation,steps_checked]`. A rejected proof yields the validation error text. For a wire round trip use a type and value, for example `{"wire":"ArithOp","value":"Add"}`. The integration adapter retains the Rust type declarations and converts the returned pair or text to the pinned Result type.

## Text and typed certificates

The reader uses the unchanged Base 004 snapshot in `vendor/base/004`. The join in `oracle/base.py` selects its UTF-8, escape, hex and number-scanning helpers. K keeps source order, duplicate names and the original integer lexemes in the flat tree. These are needed for derived record visitors and i128. The generic Value path would collapse repeated keys and convert large integers to floating point.

Signed i128 fields accept `-0` and emit zero. Record visitors accept declaration-order sequences, including struct variants. Add and Sub also accept a one-key object with a null payload. Unknown values may contain unpaired surrogate escapes. A typed string or field name must decode. Known duplicate fields fail. A certificate with a root ignores an extra `wire` member. At the request boundary an object with `wire` and no root selects the round-trip operation. Its payload is decoded independently. The request map takes the last occurrence of each key and requires a literal, unescaped type name because the driver borrows it directly from the input. The payload can use escaped names.

`cv_run` enforces the default serde_json text limit at the 128th open container for typed input. Ignored values may nest deeper. `cv_value` has the same signature and accepts transport for an already constructed Certificate. It skips that text limit and retains the schema and validator checks. The integration adapter uses this entry point. Indices in the K workspace are u32, and the portable test protocol uses the reference host's u64 range for Rust usize on both targets. A 32-bit Rust client would need to limit those fields before transmission.

## Reproduction

Set `RUSTUP_TOOLCHAIN=1.100.1`, `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `RUST_TREE` and `CARGO_TARGET_DIR` in the environment. Use the pinned Rust toolchain and a populated offline Cargo cache. The check obtains the compiler revision from its checkout and records the binary hash and rustc version. Provide the reference pin via `KPORT/exact3-pin` or `EXACT3_PIN`. A standalone compiler also needs `KPORT/compiler-pin` or `K_PIN`. Wasm execution needs wasm-ld and Node.

```bash
cd examples/exact3/contract/certify-validator
./check.sh
./check.sh bench
```

The check regenerates 284 stock input and answer pairs, compares their bytes to `oracle/vectors.jsonl`, joins the committed K, and writes [evidence.json](evidence.json). Build and integration outputs live under `CARGO_TARGET_DIR`. The independent bench command times the first vector without rewriting evidence. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for regression cases and the Rust-free K probe.

The harness has 658 source lines directly in `oracle/`. The integration adapter has 87 in `oracle/adapter/`. These physical counts include Python, JavaScript and Rust, excluding manifests, lockfiles, generated bindings, data and the 14-line shell launcher. None count toward coverage.
