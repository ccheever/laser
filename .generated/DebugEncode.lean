import ShallowProgram
open Laser
def goal : Prop := ∀ (fuel : Nat) (s : Store) (v906 : List Value) (v912 : Int) (v913 : Int) (h_type_906 : Shallow.bytesTyped v906 ∧ (v906.length : Int) ≤ 9007199254740991) (h_entry_906 : Shallow.returns (Shallow.read 906) s (.list v906)) (h_type_912 : Shallow.inBounds .size v912) (h_entry_912 : Shallow.returns (Shallow.read 912) s (.int .size v912)) (h_type_913 : Shallow.inBounds .size v913) (h_entry_913 : Shallow.returns (Shallow.read 913) s (.int .size v913)) (h_invariant_149 : Shallow.holds (Shallow.bin .eq (Shallow.builtin "list.len" [(Shallow.read 906)]) (Shallow.bin .add (Shallow.read 912) (Shallow.read 913))) s) (mid : Store) (h_condition : ((Shallow.bin .lt (Shallow.read 913) (Shallow.lit (.int .size 8)))).run.run s = (.ok (.bool true), mid)), Shallow.observedNonnegative (Shallow.operands .sub (Shallow.lit (.int .size 8)) (Shallow.read 913)) mid

set_option maxHeartbeats 20000
set_option maxRecDepth 10000
theorem obligation : _root_.«goal» := by
  unfold _root_.«goal»
  intro fuel s v906 v912 v913 h_type_906 h_entry_906 h_type_912 h_entry_912 h_type_913 h_entry_913 h_invariant_149 mid h_condition
  simp only [Shallow.returns] at *
  simp (disch := (first | rfl | decide | (unfold Shallow.inBounds; decide))) only [*, Shallow.holds, Shallow.clauses_cons, Shallow.clauses_nil, Shallow.operands_nonnegative, Shallow.nonnegative, Shallow.bin, Shallow.cast, Shallow.run_builtin_one, Shallow.primitive_length, Shallow.binary_add, Shallow.binary_mul, Shallow.binary_le, Shallow.binary_eq, Shallow.equalValue_int, Shallow.checked_safe_iff, Shallow.run_lit_int, BEq.beq, instBEqBinOp, instBEqBinOp.beq, Shallow.run_bind, Shallow.run_pure, Shallow.run_lift, Bool.false_eq_true, Bool.true_eq_false, ite_false, ite_true, Shallow.binary_lt, Shallow.binary_sub, BinOp.ctorIdx, Nat.reduceEqDiff, decide_true, decide_false, Bool.true_and, Bool.false_and, Bool.and_true, Bool.and_false, Int.reduceLE, Int.reduceLT, Nat.reducePow, Int.reducePow, Int.reduceSub, Shallow.checked_nonnegative, Prod.mk.injEq, Except.ok.injEq, Value.bool.injEq, decide_eq_true_eq, Shallow.inBounds, IntKind.bounds] at *
  all_goals (try (
    have h_store := congrArg Prod.snd h_condition
    have h_result := congrArg Prod.fst h_condition
    dsimp only [Prod.fst] at h_result
    dsimp only [Prod.snd] at h_store
    simp only [Except.ok.injEq, Value.bool.injEq, decide_eq_true_eq] at h_result
    subst_vars))
  simp (disch := (first | rfl | decide | (unfold Shallow.inBounds; decide))) only [*, Shallow.holds, Shallow.clauses_cons, Shallow.clauses_nil, Shallow.operands_nonnegative, Shallow.nonnegative, Shallow.bin, Shallow.cast, Shallow.run_builtin_one, Shallow.primitive_length, Shallow.binary_add, Shallow.binary_mul, Shallow.binary_le, Shallow.binary_eq, Shallow.equalValue_int, Shallow.checked_safe_iff, Shallow.run_lit_int, BEq.beq, instBEqBinOp, instBEqBinOp.beq, Shallow.run_bind, Shallow.run_pure, Shallow.run_lift, Bool.false_eq_true, Bool.true_eq_false, ite_false, ite_true, Shallow.binary_lt, Shallow.binary_sub, BinOp.ctorIdx, Nat.reduceEqDiff, decide_true, decide_false, Bool.true_and, Bool.false_and, Bool.and_true, Bool.and_false, Int.reduceLE, Int.reduceLT, Nat.reducePow, Int.reducePow, Int.reduceSub, Shallow.checked_nonnegative, Prod.mk.injEq, Except.ok.injEq, Value.bool.injEq, decide_eq_true_eq, Shallow.inBounds, IntKind.bounds] at *
  all_goals omega
