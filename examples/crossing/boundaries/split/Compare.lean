-- @ref LLP 0049.012.003#revision — compare all results, including
-- failed guards and exhausted bounds. No new arithmetic invariant.
namespace Laser.Machine.Caller

-- A total sum could hide a permutation. Compare the ordered four
-- results even for arbitrary asymmetric seeds and short views.
set_option maxRecDepth 8192 in
theorem step_order (f : Nat) (a b c d : Word) (xs : List Word)
    (small : xs.length < 2^32) :
    fn1_4 (applyBlock machine) f a b c d xs =
      fn0_7 (applyBlock machine) f a b c d xs := by
  rw [dispatch_eq]
  simp [fn1_4, small, requireTrue]
  rfl

-- This checks the assignments in the caller too, before summation.
set_option maxRecDepth 8192 in
theorem consume_order :
    fn2_2_turn0 (applyBlock machine) = fn0_9_turn0 (applyBlock machine) := by
  rw [dispatch_eq]
  funext f xs n state
  simp (config := {contextual := true}) (disch := omega) only
    [fn2_2_turn0.eq_unfold, fn0_9_turn0.eq_unfold, fn1_4.eq_unfold,
     Option.bind_assoc, checked_prefix, Option.bind_eq_bind, Option.pure_def]
  all_goals try simp (config := {contextual := true}) (disch := omega) only
    [↓Option.bind_some, checked_prefix]
  all_goals rfl

#print axioms consume_order

theorem extracted_counts (xs : List Word) (small : xs.length < 2^32)
    (rows : xs.length % 4 = 0) :
    (entry3 (applyBlock machine) (xs.length+1) xs).map BitVec.toNat =
      some (xs.map (ones 64)).sum ∧
    (entry4 (applyBlock machine) (xs.length+1) xs).map BitVec.toNat =
      some (xs.map (ones 64)).sum := by
  rw [model_eq0, model_eq1]
  have ok := (exact_counts xs small rows).1
  exact ⟨ok,ok⟩

#print axioms step_order
#print axioms extracted_counts

-- Executable tests of the minimum per-invocation bound. The inner
-- loop needs 15 iterations plus the exit even with two batches.
private def fuelCheck (n enough : Nat) : Bool :=
  let xs := List.replicate n (BitVec.ofNat 64 (2^64-1))
  [entry0, entry3, entry4].all fun body =>
    let run := fun fuel => body (applyBlock portable) fuel xs
    (run 0).isNone && (run (enough-1)).isNone &&
    run enough == some (BitVec.ofNat 64 (n*64))

#guard fuelCheck 0 1
#guard fuelCheck 8 2
#guard fuelCheck 120 16
#guard fuelCheck 124 16
#guard fuelCheck 128 16
end Laser.Machine.Caller
