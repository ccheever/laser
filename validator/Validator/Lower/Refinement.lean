import Validator.Lower.ProgramCounter

/-!
[inferred] Reusable local refinement: a decoded execution path relates the whole
fragment state and its exit PC. The instruction-fetch premise remains explicit.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — block-level simulation.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false

/-- [inferred] Dynamic path length is used for `run`; static code length for the exit PC. -/
theorem block_refinement (p : Showcase.Stmt) (hp : loopFree p = true)
    (base : Addr) (offset : Nat) (f : Showcase.State) (s : Arm64.State)
    (hr : Related base offset f s) (hf : Fetches (trace p s) s) (fuel : Nat) :
    ∃ t u, Showcase.exec fuel p f = some t ∧
      Arm64.run (trace p s).length s = some u ∧
      Related base (offset + 4*(code p).length) t u := by
  refine ⟨view (execList (trace p s) s), execList (trace p s) s, ?_,
    run_of_fetches _ _ hf, rfl, ?_⟩
  · rw [← hr.1]
    exact trace_correct p hp fuel s
  · rw [trace_pc p hp, hr.2]
    simp [BitVec.ofNat_add, BitVec.add_assoc]

#print axioms block_refinement
end Validator.Lower
