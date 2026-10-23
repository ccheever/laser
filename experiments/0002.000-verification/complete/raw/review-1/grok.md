VERDICT: CHANGES

1. Symbolic `>>` is logical, so the encoder proof is not Pilot’s arithmetic shift. In `experiments/0002.000-verification/complete/semantics.py`, `Machine.binary` uses `left >> right` whenever `self.symbolic` is set. In Z3 4.15 that is `bvlshr`. `n` is `SignExt` to BV128, and the shift result is then range-checked as `i64` before `& 255`. Pilot (`crates/laser-pilot/src/numbers.rs`, `Shr`) and the concrete Python branch use arithmetic shift, whose result stays in `i64`.

   Counterexample: `n = -1`. First payload step is `n >> 56`. Arithmetic result is `-1`, then the byte is `255`. Logical shift of the sign-extended word yields a value `>= 2^63`, so the symbolic machine traps `E_OVERFLOW` after the tag push. The same split hits every `n < 0` (`n = -2`, `m = -1` breaks G04: both encodings collapse to the `encoded_bytes` default zeros, but `-2 < -1`). G01, G03, G04, and the encoder half of G06 are therefore not theorems of this semantics. Concrete `concrete_result` / Pilot differentials never execute this operator, so the 210 cases do not witness it. Decoder goals G02, G05, and G07 do not shift.

   Repair: symbolic `>>` must be `z3.Ashr`, matching i128 arithmetic shift. Keep the existing count and kind checks.

2. Capacity `HostAbort` is given an observable poststate. `Machine.stmt` for `push` records a `HostAbort` terminal inside `self.terminals`, and `execute` returns those terminals as outcomes. `proofs.py` then reads that state: G06.2 asserts `out.length == 2^64-1` and a precise push count; G06.0, G06.3, and G05.5 use `all_paths` with no status filter, so prefix and input equalities are claimed on that terminal too. That contradicts the packet’s own abort boundary (fatal host abort has no observable poststate; only Continue / None / Laser trap are conditional on reaching those outcomes). After finding 1 is fixed, G06.2 is a plausible unsat and would certify the overclaim.

   Repair: drop `HostAbort` from every memory postcondition. For the capacity domain, prove only that the model has a capacity `HostAbort` and no Laser trap.

Trusted assumptions that remain: parser, typechecker, and complete-IR translation; concrete interpreter and Pilot correspondence once `>>` agrees; Z3 `unsat`; 64-bit `usize`; branch entry ownership; nondeterministic resource aborts other than the capacity terminal; consumer list order, the tag-2 `< prefix‖[255]` shortcut, and the reuse axiom `order == (n < m)` as a status-checked restatement of G04 (dependency formulas are not imported into the solver).
