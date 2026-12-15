# Content warnings handoff

The warnings_content group covers ten source paths in contract/lower
at Exact3 fa6a2bcc, Rust 1.100.1 and Laser 335a4d45. This report covers
only the assigned group. Production Rust remains in place.

| Highest rung | Files | Assigned source lines |
|---|---:|---:|
| 3 complete | 9 | 1,802 |
| 2 partial | 1 | 481 |
| 0, 1 and 4 | 0 | 0 |
| Total | 10 | 2,283 |

**Remaining work.** counts.rs needs the K contract-types driver. Its
planned ct_infer and ct_types_component_scope entry points are absent.
Rust still assembles lexical scopes and supplies numeric type facts.
K owns the selection of conditional branches, noun rules, ordering,
deduplication and diagnostic output. Connect the driver and repeat the
full comparison before raising this row. No other group files changed.

## Reproduction

Run the group's `./check.sh` with the pinned environment and RUST_TREE.
See evidence.json, coverage.csv, NOTES.md and research.md in
examples/exact3/contract/lower/warnings_content. The Rust checkout
is read-only throughout. Cargo runs offline and locked.

| Check | Observed result |
|---|---|
| Rust capture | 216 lower tests including 11 additional fixtures, 177 origin tests, 6,948 calls |
| Three arms | 326/326 groups on 3,719 distinct visitor calls and 172 path vectors |
| Wasm and ABI | 324/324 exported tests and 3,719/3,719 native visitor replies, with short-buffer retries |
| Lean | 2,264 approved and 1,337 residual of 3,601 |
| Mutations | 23 deliberate K faults and 25 skipped calls rejected. One kmutate sample per file, 14/14 rejected after adding cases |
| Color | 1,000,000 inputs matched, 128 invalid UTF-8 inputs refused, 256 channels exact against libm. Platform powf differed on 23 by at most one ULP |
| Style stress | 5,000 inserts, 10,000 lookups and 5,000 range scans matched Rust on 955 keys |
| K adapter | 205 lower and 177 origin tests passed. Three and two ignored as in stock Rust. 7,379 runtime K calls |
| Parent join | 325 inputs, two modules checked, zero diagnostics |

The Cargo suites do not exercise every helper directly. Constructed
fixtures and native replay cover the additional operations. The adapter
retains typed attributes and spans for its Rust callers. The map's
ordering, stable slot and optional payload publication run in K.
All mutation results refer to the stated samples, with no exhaustive
claim. The brief excluded reviewers. Astra 6.3, Fable and Neon seats
remain open.

## Failures and limitations

- The parent ledger audit stopped at `AssertionError: contract/lower/src/termination.rs`.
  GROUPS.tsv says done while the term ledger says partial. The parent
  projector resolves the ten assigned rows. Its newline-split convention
  counts 2,293 fields. The assignment counts 2,283 lines. See NOTES.md.
- The initial harness reported E0463 for contract_lower and E0433, “too many
  leading `super` keywords within `crate`”. Link the complete Cargo
  dependency set, match the panic profile and drop pub(super) visibility
  when compiling the private contrast functions at the probe root.
  Generated code produced `error: usage of an unsafe extern block` when
  placed inside contract-lower. A separate scratch binding crate fixed it.
- The first dialog fault passed unexpectedly. SVG shape names, template
  suffixes and short style keys also escaped individual samples. Added
  differential cases and reran each fault. The new type projection first
  produced E0428 for duplicate type_fields. One definition fixed it.
- A run begun before the last 22 fixtures reported `visitor oracle drift`.
  The previous set was a strict subset. A full fresh harvest matched the
  committed set. A pruned mutation copy and the extra color build initially
  omitted the shared type import or file, including `types.lsrk: No such
  file or directory`. Staging the declaration fixed both. The full driver
  then exited successfully.
- `npm run check` attempts reported `ETIMEDOUT` and
  `Gate exceeded its 60-second budget`. Running the parts separately
  passed all seven budget categories, 22/22 cap tests, issue format and
  the LLP reference check with zero errors or unchecked references.

The admission checks enforce byte bounds, text validity and row linkage.
They rely on the producer for well-typed variant arity. The color predicate
returns false if its temporary lowercased byte arena refuses growth.
Allocation exhaustion was not forced during the comparisons.

## Performance

The prepared sound matcher ran 344,000 comparisons per arm in each
of 11 pairs, always yielding 106,000 hits. The median elapsed change
was −39.11% with a range from −59.55% to −12.77%. Repeating Rust alone
varied from −35.38% to +51.24%. Combined process peak RSS in the
repeat run was 2,719,744 bytes. Projection and integrated lowering
costs remain unmeasured. These results do not establish adoption parity.
Keep the performance follow-up separate.
