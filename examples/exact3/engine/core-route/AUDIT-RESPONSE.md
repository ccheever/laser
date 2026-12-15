# Response to the independent route audit

## F1 and F2. Redirect results

Before changing K, I recorded a plan with target 99, a second with
item and products swapped after construction, and a third with an
unpaired mapping key. The original K failed seven new comparisons.
These included the four reported disagreements.

- With no valid target, resolve_redirect now preserves `/item/%37`
  and `/products?cat=%61`. K checks the filtered redirect list before
  canonicalizing the input.
- After the swap, both resolve_redirect and canonical_url give
  `/item/42` for `/legacy/42`. Wire::current projects both the original
  declaration bounds and the editable table. K reads the target name
  from the original rows, then resolves the name against the live table.

The fixed replay in `oracle/vectors.txt` and the direct public API
comparisons in `oracle/generated.rs` cover both. The latter checks
15 redirect results and 15 canonical results including errors.

## F5. Surviving mutations

The selection test checks both endpoints of a one-entry stack with
a nonzero prefix. The metadata test separates all four identity masks.
The Rust projection checks the actual forced reuse key, and the private
mapping test includes bare keys before and after two valid pairs.
All four changes appear in `seeds` and all ten targeted faults fail.

A wider sample exposed additional cases around missing parameters,
empty defaults, interrupted allocation, static checks, mapping
separators and disabled reuse. The final sample rejected 159 changes
in 160 trials. The one survivor requires a 32-word region to hold a
plan whose header alone requires 48 words. The earlier equivalent
backward iteration is also documented in `mutation-survivors.tsv`.

## F6 and F8. Public calls and evidence

`./check.sh generated` runs as part of the full check. The seed combines
paths, escaped octets, malformed UTF-8 through percent encoding, query
keys, fragments, origins, reuse policies and oversized components.
Nine public entries each matched one million Rust answers including
refusals. The whitespace classifier also matched char::is_whitespace
on every Unicode scalar. The public APIs accept valid Rust strings.

Each comparison requires a completed K call and rejects an injected
bypass returning the identical Rust answer. The driver measures the
entity sample, cross-checks harvested cases against the unmodified
crate run, and compares backend counts with the live call trace.
The compiler pin and tool version come from the environment and build.

The final gate passed all 99 K tests on three arms and wasm, all 22
crate tests, all 25 evaluator tests and the 63 entity combinations.
All 752,686 harvested calls agreed on native, forced checks with
sanitizers and wasm. The local trace entered all 36 implementation
functions. Rung 3 is restored pending the coordinator's next audit.

The separate rerun of the seven reviewer edits is recorded in
`oracle/audit-mutations.tsv` with current source lines and the first
failing test for each refusal.
