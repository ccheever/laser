import SDscan.Split.InlineIdent.Helper.Code
import SDscan.ScanSpec

/-! [inferred] The exact in-place NEON classifier, including aliased sources.
The ISA bridges are the existing kernel-checked S1 vector lemmas.
-- @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — classify all sixteen bytes and their lookahead.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Constants (s : Arm64.State) : Prop :=
  s.v 16 = splat 32 ∧ s.v 17 = splat 96 ∧ s.v 18 = splat 123 ∧
  s.v 19 = splat 47 ∧ s.v 20 = splat 58 ∧ s.v 21 = splat 95 ∧ s.v 22 = splat 45

theorem setup_constants (s : Arm64.State) :
    Constants (Lower.execList setupCode s) := by
  simp [setupCode,targetCode,Constants,Lower.movi_value,Arm64.State.writeV,
    show (16 : Fin 32).val = 16 from rfl,show (17 : Fin 32).val = 17 from rfl,
    show (18 : Fin 32).val = 18 from rfl,show (19 : Fin 32).val = 19 from rfl,
    show (20 : Fin 32).val = 20 from rfl,show (21 : Fin 32).val = 21 from rfl,
    show (22 : Fin 32).val = 22 from rfl]

theorem classifier_value (s : Arm64.State) (constants : Constants s) :
    (Lower.execList classifierCode s).v 0 = IdentStep.identVec (s.v 0) (s.v 1) := by
  obtain ⟨c16,c17,c18,c19,c20,c21,c22⟩ := constants
  simp [classifierCode,targetCode,Lower.compare_value,Arm64.execVecLogical,
    Arm64.State.writeV,Arm64.State.readV,c16,c17,c18,c19,c20,c21,c22,
    IdentStep.identVec,IdentStep.alphaVec,BitVec.or_comm,BitVec.and_comm]
  ac_rfl

theorem classifier_lanes (s : Arm64.State) (constants : Constants s)
    (i : Nat) (bound : i < 16) :
    Showcase.lane (Lower.execList classifierCode s |>.v 0) i =
      truthByte (Spec.continues (Showcase.lane (s.v 0) i) (Showcase.lane (s.v 1) i)) := by
  rw [classifier_value s constants]
  exact IdentStep.ident_lanes _ _ i bound

theorem mask_value (s : Arm64.State) :
    (Lower.execList maskCode s).x 0 = ~~~(shrn4 (s.v 0)) := by
  simp [maskCode,targetCode,Lower.shrn_value,Arm64.State.readV,Arm64.State.writeV,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.lane,
    Arm64.execLogical,Arm64.operand,Arm64.shift,Arm64.State.readX,Arm64.State.writeX,
    BitVec.extractLsb'_setWidth_of_le]

theorem complement_shrn_truth (v : V128) (keep : Nat → Bool)
    (lanes : ∀ i, i < 16 → Showcase.lane v i = truthByte (keep i)) :
    ~~~(shrn4 v) = boundaryMask keep := by
  rw [shrn_truth v keep lanes]
  apply BitVec.eq_of_getLsbD_eq
  intro j bound
  rw [BitVec.getLsbD_not,pack_bits 4 16 (by decide) _ j bound,
    boundaryMask_bits keep j bound]
  have small : j % 4 < 4 := Nat.mod_lt j (by decide)
  have rem : j%4 = 0 ∨ j%4 = 1 ∨ j%4 = 2 ∨ j%4 = 3 := by omega
  rcases rem with rem | rem | rem | rem <;> cases keep (j/4) <;> simp [rem,bound]

theorem classifier_mask (s : Arm64.State) (constants : Constants s) :
    (Lower.execList (classifierCode++maskCode) s).x 0 =
      boundaryMask (fun i => Spec.continues (Showcase.lane (s.v 0) i) (Showcase.lane (s.v 1) i)) := by
  rw [Lower.execList_append,mask_value]
  exact complement_shrn_truth _ _ (classifier_lanes s constants)

#print axioms classifier_value
#print axioms classifier_mask
end SDscan.Split.InlineIdent.Helper
