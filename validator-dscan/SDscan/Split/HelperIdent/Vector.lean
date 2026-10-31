import SDscan.Split.HelperIdent.Code
import SDscan.Split.HelperIdent.Boundary

/-! [inferred] Actual pinned NEON instructions, including destination aliases.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — use ISA semantics for each local classifier step.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Constants (s : Arm64.State) : Prop :=
  s.v 16 = splat 32 ∧ s.v 17 = splat 96 ∧ s.v 18 = splat 123 ∧
  s.v 19 = splat 47 ∧ s.v 20 = splat 58 ∧ s.v 21 = splat 95 ∧ s.v 22 = splat 45

theorem constants_ready (s : Arm64.State) : Constants (Lower.execList constants s) := by
  simp [constants,targetCode,Lower.execList,Lower.movi_value,Constants,State.readV,State.writeV,Fin.val_ofNat]
  repeat constructor
  intro impossible
  exact False.elim (impossible rfl)

theorem classifier_value (s : Arm64.State) (ready : Constants s) :
    (Lower.execList classifier s).v 0 = IdentStep.identVec (s.v 0) (s.v 1) := by
  rcases ready with ⟨c16,c17,c18,c19,c20,c21,c22⟩
  simp [classifier,targetCode,Lower.execList,Lower.compare_value,Arm64.execVecLogical,
    State.readV,State.writeV,c16,c17,c18,c19,c20,c21,c22,IdentStep.identVec,IdentStep.alphaVec]
  ac_rfl

theorem extracted_mask (s : Arm64.State) :
    (Lower.execList extractMask s).x 0 = ~~~(shrn4 (s.v 0)) := by
  simp [extractMask,targetCode,Lower.execList,Lower.shrn_value,
    Arm64.execLogical,Arm64.operand,Arm64.shift,Arm64.lane,
    State.readV,State.writeV,State.read,State.write,State.readX,State.writeX,Arm64.Width.bits,
    BitVec.extractLsb'_setWidth_of_le]

theorem classifier_lanes (s : Arm64.State) (ready : Constants s) (i : Nat) (hi : i < 16) :
    Showcase.lane ((Lower.execList classifier s).v 0) i =
      truthByte (Spec.continues (Showcase.lane (s.v 0) i) (Showcase.lane (s.v 1) i)) := by
  rw [classifier_value s ready]
  exact IdentStep.ident_lanes _ _ i hi

#print axioms constants_ready
#print axioms classifier_value
#print axioms extracted_mask
end SDscan.Split.HelperIdent
