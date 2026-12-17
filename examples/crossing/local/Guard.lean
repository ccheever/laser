-- @ref LLP 0049.005#revision — permission alone would allow
-- reading a leftover word. Deny every access for the suffix.
open Laser.Values Arm Block
namespace Guard

def quiet (p : Problem) (left right : Nat) : Prop :=
  ∀ s : State, s.ok → s.lr = .outside →
    ((s.x left = 0 ∨ s.x right = 0) →
      meets (image p) (fun _ _ => False) p.output (.done (word 1) s.h) 4 (.target 4) s) ∧
    ((s.x left = 1 ∨ s.x right = 0) →
      meets (image p) (fun _ _ => False) p.output (.done (word 1) s.h) 5 (.target 15) s)

-- At word 4 both counts have been normalized. At word 15 the
-- right count has already been decremented, the left has not.
macro "check_quiet " p:ident main:num : tactic =>
  `(tactic| (
    unfold quiet
    generalize h : image $p = ops
    cbv at h
    rw [←h]
    clear h
    intro s ok lr
    unfold $p
    constructor
    · intro empty
      by_cases h : s.x $main = 0 <;> simp_all [meets,step,State.set,put]
    · intro empty
      by_cases h : s.x $main = 1
      · simp [meets,step,State.set,put,h,ok,lr]
      · have nz : s.x $main - 1 ≠ 0 := by
          intro sub
          apply h
          rw [← BitVec.sub_add_cancel (s.x $main) 1,sub]
          rfl
        simp_all [meets,step,State.set,put]))

-- Start from the real bindings, including arbitrary upper halves
-- of W arguments. Denying every access makes a legal extra read fail.
def emptyEntry (p : Problem) : Prop :=
  ∀ (a : Args) (h : Heap) (x : File) (z : Bool),
    (a 0).valid → (a 1).valid → ((a 0).len = 0 ∨ (a 1).len = 0) →
    Arm.meets (image p) (fun _ _ => False) p.output (.done (word 1) h)
      8 (.target 0) (initial p a h x z)

macro "check_empty " p:ident : tactic =>
  `(tactic| (
    unfold emptyEntry
    generalize h : image $p = ops
    cbv at h
    rw [←h]
    clear h
    intro a heap x flag va vb zero
    unfold initial $p
    simp [meets,load,step,State.set,put,Proof.clear va.1,Proof.clear vb.1,Proof.isZero va.1]
    by_cases left : (a 0).len = 0
    · simp [left,meets,step,State.set,put]
    · have right := zero.resolve_left left
      simp [left,meets,step,State.set,put,Proof.isZero vb.1]
      simp [right,meets,step,State.set,put]))

end Guard
