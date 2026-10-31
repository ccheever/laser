import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Code

/-! [inferred] Local extension for the actual new SIMD instructions.
The existing semantic reserved-register contract is retained in full.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preservation is proved from ISA execution.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Frame (s t : Arm64.State) : Prop :=
  t.sp = s.sp ∧ t.x 6 = s.x 6 ∧ t.x 18 = s.x 18 ∧ t.x 29 = s.x 29 ∧
    ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.v r = s.v r

def freeVector (d : Reg) : Bool := decide (d.toNat < 8 ∨ 16 ≤ d.toNat)

theorem vector_frame (s : Arm64.State) (d : Reg) (value : BitVec 128)
    (checked : freeVector d = true) : Frame s (s.writeV d value) := by
  have free : d.toNat < 8 ∨ 16 ≤ d.toNat := of_decide_eq_true checked
  refine ⟨rfl,rfl,rfl,rfl,?_⟩
  intro r lower upper
  have different : r.val ≠ d.toNat := by omega
  simp [Arm64.State.writeV,different]

def extraReserved : Instr → Bool
  | .vecMovi d _ _ | .vecCompare _ d _ _ | .vecLogical _ d _ _ | .vecShrn d _ _ => freeVector d
  | .memory true .q d _ (.offset _) => freeVector d
  | .vecToGP .x64 _ 0 _ _ => true
  | _ => false

theorem extra_reserved (instruction : Instr) (checked : extraReserved instruction = true) :
    ReservedInstruction instruction := by
  intro s
  change Frame s (Arm64.exec instruction s)
  cases instruction with
  | vecMovi d imm dOnly =>
    exact vector_frame s d _ checked
  | vecCompare op d a b =>
    exact vector_frame s d _ checked
  | vecLogical op d a b =>
    exact vector_frame s d _ checked
  | vecShrn d a amount =>
    exact vector_frame s d _ checked
  | memory load size d a mode =>
    cases load <;> cases size <;> cases mode <;> simp only [extraReserved] at checked <;> try contradiction
    exact vector_frame s d _ checked
  | vecToGP width bits d a index =>
    cases width <;> simp only [extraReserved] at checked <;> try contradiction
    split at checked <;> try contradiction
    rename_i equal
    have dest : d = 0 := (Instr.vecToGP.inj equal).2.2.1
    subst d
    simp [Frame,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
      show (6 : Fin 31).val ≠ 0 from by decide,
      show (18 : Fin 31).val ≠ 0 from by decide,
      show (29 : Fin 31).val ≠ 0 from by decide]
  | _ => simp [extraReserved] at checked

def inlineReserved (instruction : Instr) : Bool := SShape.shapeReserved instruction || extraReserved instruction

theorem inline_reserved (instruction : Instr) (checked : inlineReserved instruction = true) :
    ReservedInstruction instruction := by
  rcases Bool.or_eq_true_iff.mp checked with old | extra
  · exact SShape.shapeReserved_sound instruction old
  · exact extra_reserved instruction extra

theorem target_reserved : ∀ instruction ∈ targetCode.toList, ReservedInstruction instruction := by
  have checked : targetCode.toList.all inlineReserved = true := by decide +kernel
  intro instruction member
  exact inline_reserved instruction (List.all_eq_true.mp checked instruction member)

#print axioms target_reserved
end SDscan.Split.InlineIdent.Helper
