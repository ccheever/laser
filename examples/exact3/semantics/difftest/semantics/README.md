# Arithmetic, type mutations and Lean output

Run `./check.sh` here to check against the pinned original functions or
`./check.sh k` to replay the fixtures with only K. Use the crate gate for
the live Lean workload. The standalone comparison uses Cargo's current
artifact messages to link the real Contract syntax crate.

* `operand`, `pair`, `natural` and `canon` map to `dt_arith_*`. The
  caller owns a single editable stream. Values cross the boundary as
  binary64 bits. Canonicalization maps any NaN to the positive quiet NaN,
  and no other bit changes. Pair perturbations operate on the original
  bits before canonicalization.
* `applies` and `other_literal` use `dt_types_applies` and
  `dt_types_literal`. Rust projects AST variant and cardinality, and
  wraps the selected replacement in the original span. K handles roles,
  eligible edits, the nonempty argument requirement and alternative choice.
* `Digest` uses `dt_digest_init`, `dt_digest_add` and `dt_digest_hex`
  for both lanes. `dt_lean_split` assigns captured output lines to cases,
  ignores the preamble and verifies the actual number of headers.
  Host storage holds the lines and final vectors.

Rust retains numeral and date text generation, arithmetic expectations,
mutation walks, compilation, Lean emission and process execution, cache
I/O and reporting. The parent inventory lists the public interfaces.

Scaffolding totals 69 Rust adapter lines, 89 Rust probe lines, 63 K
replay lines, 108 Python lines and 12 shell lines, with 368 lines
in the shared Python runner, reply controls and Cargo discovery.
