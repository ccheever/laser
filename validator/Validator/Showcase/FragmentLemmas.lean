import Validator.Showcase.Fragment

/-!
[inferred] Reusable layer investment: interpreter sequencing and a terminating
while rule. The rank includes the final checking iteration when needed.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structured loops.
-/
namespace Validator.Showcase

@[simp] theorem exec_skip (f : Nat) (s : State) : exec f .skip s = some s := by rw [exec]
@[simp] theorem exec_inst (f : Nat) (s : State) (i : Instr) :
    exec f (.inst i) s = some (i.eval s) := by rw [exec]
@[simp] theorem exec_seq (f : Nat) (s : State) (a b : Stmt) :
    exec f (.seq a b) s = (exec f a s).bind (exec f b) := by rw [exec]
@[simp] theorem exec_ite (f : Nat) (s : State) (c : Cond) (a b : Stmt) :
    exec f (.ite c a b) s = if c.eval s then exec f a s else exec f b s := by rw [exec]

/-- [inferred] Sufficient fuel theorem, reusable for any fragment while loop.
The body must terminate at every fuel and strictly decrease a natural rank
while preserving the invariant; on return the condition is false. -/
theorem while_rule (c : Cond) (body : Stmt) (inv : State → Prop) (rank : State → Nat)
    (step : ∀ f s, inv s → c.eval s = true → ∃ t,
      exec f body s = some t ∧ inv t ∧ rank t < rank s) :
    ∀ f s, inv s → rank s < f → ∃ t,
      exec f (.while c body) s = some t ∧ inv t ∧ c.eval t = false := by
  intro f
  induction f with
  | zero => intro s _ h; omega
  | succ f ih =>
    intro s hs hr
    cases hc : c.eval s with
    | false => exact ⟨s, by rw [exec, hc]; rfl, hs, hc⟩
    | true =>
      obtain ⟨u, he, hu, hd⟩ := step f s hs hc
      obtain ⟨t, ht, hi, hf⟩ := ih u hu (by omega)
      exact ⟨t, by rw [exec, hc, he]; exact ht, hi, hf⟩

end Validator.Showcase
