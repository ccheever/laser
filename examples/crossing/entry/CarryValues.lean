-- @ref LLP 0049.017.010.003#following-values-across-register-choices
import SameEffects
namespace ArmBlock.Values
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

-- One optional loop interface. A pair lists the original register
-- first and the new one second. A unary width fact refers to the
-- original value. Neither sort of fact is assumed at entry.
def loop (i j : Nat) (regs vecs : List (Nat × Nat)) (narrow : List Nat) : Cuts where
  meets := fun p q => p == i && q == j
  holds := fun _ s _ t =>
    (∀ z ∈ regs, t.r z.2 = s.r z.1) ∧ (∀ z ∈ vecs, t.v z.2 = s.v z.1) ∧
    (∀ d ∈ narrow, W (s.r d) = s.r d) ∧ t.result = s.result

theorem zero : W 0 = 0 := rfl
theorem truncate (x : Nat) : W (W x) = W x := Nat.mod_mod _ _
theorem cancel (x y : Nat) :
    W (W (x+y) + 18446744073709551616 - X y) = W x := by
  unfold W X
  omega

-- Evaluate the existing decoded actions. A tactic failure leaves a
-- concrete obligation. No claim follows from failure of simplification.
macro "value_path" : tactic => `(tactic| (
  unfold start
  conv in Path.decodeAll _ => cbv
  conv in Path.decodeAll _ => cbv
  simp [wp,loop,observe,ordinary,independent,both,exec,Addr.get,State.low,State.set,State.vec,
    State.flags,Operand.get,clip,Option.join,zero,truncate,cancel, *]))

macro "carry_values " data:term:max " within " fuel:num : tactic => `(tactic| (
  refine ⟨$data,?_,?_⟩
  · intro i s j t meet h
    simp [loop] at meet
    obtain ⟨rfl,rfl⟩ := meet
    simp [loop] at h
    refine ⟨$fuel,?_⟩
    value_path
  · intro s
    refine ⟨$fuel,?_⟩
    value_path))

end ArmBlock.Values
