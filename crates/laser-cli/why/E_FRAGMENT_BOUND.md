A loop lacks its written scalar bounds/rank or is not an admitted integer range.

For example, use `while i < end invariant i <= end decreases end - i { ... }`.
When a cursor may overshoot by one, bound it by `limit + 1` and use
`limit + 1 - i`. Keep clauses pure and scalar; hoist memory reads and calls into
explicit state. Use half-open `for i in start..end` ranges, without labels.

[observed] `showcase/FRAGMENT.md` §§2–3 distinguish annotation failures from
source traps and fuel exhaustion. Written annotations are runtime obligations,
not proofs of preservation or universal termination.

Related: `E_FRAGMENT_CONSTRUCT`, `E_FRAGMENT_CALL`.
