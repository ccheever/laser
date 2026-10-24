import ShallowProgram
open Laser
def goal : Prop := ∀ (fuel : Nat) (s : Store) (v907 : List Value) (v921 : Int) (h_type_907 : Shallow.bytesTyped v907 ∧ (v907.length : Int) ≤ 9007199254740991) (h_entry_907 : Shallow.returns (Shallow.read 907) s (.list v907)) (h_type_921 : Shallow.inBounds .size v921) (h_entry_921 : Shallow.returns (Shallow.read 921) s (.int .size v921)) (h_invariant_349 : Shallow.holds (Shallow.bin .le (Shallow.read 921) (Shallow.builtin "list.len" [(Shallow.read 907)])) s) (mid : Store) (h_condition : ((Shallow.bin .lt (Shallow.read 921) (Shallow.builtin "list.len" [(Shallow.read 907)]))).run.run s = (.ok (.bool true), mid)), Shallow.observedNonnegative (Shallow.operands .sub (Shallow.builtin "list.len" [(Shallow.read 907)]) (Shallow.read 921)) mid

set_option maxHeartbeats 20000
set_option maxRecDepth 10000
theorem obligation : _root_.«goal» := by
  unfold _root_.«goal»
  intro fuel s v907 v921 h_type_907 h_entry_907 h_type_921 h_entry_921 h_invariant_349 mid h_condition
  simp only [Shallow.returns] at *
  simp_all only [Shallow.holds, Shallow.clauses_cons, Shallow.clauses_nil, Shallow.operands_nonnegative, Shallow.nonnegative, Shallow.bin, Shallow.cast, Shallow.run_builtin_one, Shallow.primitive_length, Shallow.binary_add, Shallow.binary_mul, Shallow.binary_le, Shallow.binary_eq, Shallow.equalValue_int, Shallow.checked_safe_iff, Shallow.run_lit_int, BEq.beq, instBEqBinOp, instBEqBinOp.beq, Shallow.run_bind, Shallow.run_pure, Shallow.run_lift, Bool.false_eq_true, Bool.true_eq_false, ite_false, ite_true, Shallow.binary_lt, Shallow.binary_sub, BinOp.ctorIdx, Nat.reduceEqDiff, decide_true, decide_false, Bool.true_and, Bool.false_and, Bool.and_true, Bool.and_false, Int.reduceLE, Int.reduceLT, Nat.reducePow, Int.reducePow, Int.reduceSub, Shallow.checked_nonnegative, Prod.mk.injEq, Except.ok.injEq, Value.bool.injEq, decide_eq_true_eq, Shallow.inBounds, IntKind.bounds]
  have hs := congrArg Prod.snd h_condition
  dsimp only [Prod.snd] at hs
  subst mid
  simp_all only [Shallow.run_bind, Shallow.run_lift, Shallow.run_builtin_one, Shallow.primitive_length, Shallow.binary_sub, Shallow.checked_nonnegative, Shallow.inBounds, IntKind.bounds]
  all_goals omega
