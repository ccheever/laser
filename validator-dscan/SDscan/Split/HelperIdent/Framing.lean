import SDscan.Split.HelperIdent.Probe
import SClean.ReservedPath

/-! [inferred] Full reserved-state framing for the new instruction forms.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the existing every-prefix ABI contract.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def vectorDestination : Instr → Option Reg
  | .vecMovi d _ _ | .vecCompare _ d _ _ | .vecLogical _ d _ _ | .vecShrn d _ _ => some d
  | .memory true .q d _ (.offset _) => some d
  | _ => none

theorem vector_reserved (instruction : Instr) (d : Reg)
    (form : vectorDestination instruction = some d)
    (outside : d.toNat < 8 ∨ 16 ≤ d.toNat) : ReservedInstruction instruction := by
  intro s
  have write (value : BitVec 128) :
      (s.writeV d value).sp = s.sp ∧ (s.writeV d value).x 6 = s.x 6 ∧
      (s.writeV d value).x 18 = s.x 18 ∧ (s.writeV d value).x 29 = s.x 29 ∧
      (∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → (s.writeV d value).v r = s.v r) := by
    refine ⟨rfl,rfl,rfl,rfl,?_⟩
    intro r lo hi
    have different : r.val ≠ d.toNat := by rcases outside with h | h <;> omega
    simp only [State.writeV,different,↓reduceIte]
  cases instruction <;> simp only [vectorDestination,Option.some.injEq,reduceCtorEq] at form <;>
    try contradiction
  all_goals try subst d
  case vecMovi => exact write _
  case vecCompare => exact write _
  case vecLogical => exact write _
  case vecShrn => exact write _
  case memory load size rt rn mode =>
    cases load <;> cases size <;> cases mode <;> simp_all only [vectorDestination,reduceCtorEq,Option.some.injEq]
    subst d
    exact write _

def reservedCheck (instruction : Instr) : Bool := SShape.shapeReserved instruction ||
  (vectorDestination instruction).any (fun d => decide (d.toNat < 8 ∨ 16 ≤ d.toNat)) ||
  decide (∃ rn : Reg, instruction = .vecToGP .x64 64 0 rn 0)

theorem reservedCheck_sound (instruction : Instr) (checked : reservedCheck instruction = true) :
    ReservedInstruction instruction := by
  rcases Bool.or_eq_true_iff.mp checked with first | umov
  · rcases Bool.or_eq_true_iff.mp first with scalar | vector
    · exact SShape.shapeReserved_sound instruction scalar
    · cases found : vectorDestination instruction with
      | none => simp [found,Option.any] at vector
      | some d =>
        apply vector_reserved instruction d found
        simpa only [found,Option.any_some,decide_eq_true_eq] using vector
  · obtain ⟨rn,rfl⟩ := of_decide_eq_true umov
    intro s
    simp [State.write,State.writeX,Arm64.Width.bits]

theorem target_reserved : ∀ j : Fin 66, ReservedInstruction targetCode[j.val] := by
  have checked : ∀ j : Fin 66, reservedCheck targetCode[j.val] = true := by decide +kernel
  exact fun j => reservedCheck_sound _ (checked j)

theorem probe_keeps (s : Arm64.State) :
    (Lower.execList probe s).x 1 = s.x 1 ∧
    (Lower.execList probe s).x 10 = s.x 10 ∧
    (Lower.execList probe s).x 11 = s.x 11 ∧
    (Constants (Lower.execList probe s) ↔ Constants s) := by
  simp [probe,targetCode,Lower.execList,Lower.compare_value,Lower.shrn_value,Arm64.execVecLogical,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.execAdd,Lower.add_value,
    Arm64.execLogical,Arm64.operand,Arm64.shift,Arm64.lane,State.readV,State.writeV,
    State.read,State.write,State.readX,State.writeX,Arm64.Width.bits,Constants,
    BitVec.extractLsb'_setWidth_of_le,
    show (10 : Fin 31).val = 10 from rfl,show (11 : Fin 31).val = 11 from rfl,
    show (16 : Fin 32).val = 16 from rfl,show (17 : Fin 32).val = 17 from rfl,
    show (18 : Fin 32).val = 18 from rfl,show (19 : Fin 32).val = 19 from rfl,
    show (20 : Fin 32).val = 20 from rfl,show (21 : Fin 32).val = 21 from rfl,
    show (22 : Fin 32).val = 22 from rfl]

#print axioms target_reserved
#print axioms probe_keeps
end SDscan.Split.HelperIdent
