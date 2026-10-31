import SDscan.Split.HelperIdent.CallerCode
import SDscan.Split.HelperIdent.CallerBoundary

/-! [inferred] Scalar caller arithmetic establishes the cursor used by both
byte-at and the identifier helper. These statements concern arbitrary states.
-- @ref LLP 0002.003#34-producers — recover the helper cursor from actual predecessor words.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values.Asm
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def callerCompare : List Instr := [one_target_instruction% 2127,one_target_instruction% 2128,one_target_instruction% 2129]

theorem caller_compare_fields (s : Arm64.State) :
    (Lower.execList callerCompare s).flags = cmpFlags (s.x 11) 0 ∧
    (Lower.execList callerCompare s).pc = s.pc+12 := by
  simp only [callerCompare,Lower.execList_cons,Lower.execList_nil,orr_reg_r,constant_r,
    cmp_imm_bits,State.readX,State.writeX,BitVec.reduceToNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
  simp [BitVec.add_assoc]

theorem caller_guard_aux (s compared selected : Arm64.State)
    (ec : Lower.execList callerCompare s = compared)
    (es : Arm64.exec (one_target_instruction% 2130) compared = selected) :
    (Lower.execList callerGuard s).x 4 = (if s.x 11 = 0 then 1 else 0) ∧
    (Lower.execList callerGuard s).pc = (if s.x 11 = 0 then s.pc+20 else s.pc+24) := by
  have cf := caller_compare_fields s
  rw [ec] at cf
  have value : selected.x 4 = if Arm64.condition compared.flags (1#4) then 0 else 1 := by
    rw [←es,select_zero_bits]
    simp [State.writeX,show (4 : Fin 31).val = 4 from rfl]
  have flags : selected.flags = compared.flags := by rw [←es,select_zero_bits]; rfl
  have pc : selected.pc = compared.pc+4 := by rw [←es,select_zero_bits]
  have split : callerGuard = callerCompare++[one_target_instruction% 2130,one_target_instruction% 2131] := by decide +kernel
  rw [split,Lower.execList_append,ec,Lower.execList_cons,es,Lower.execList_cons,Lower.execList_nil]
  change selected.x 4 = _ ∧ (if Arm64.condition selected.flags (1#4) then selected.pc+8 else selected.pc+4) = _
  rw [value,flags,pc,cf.1,cf.2,cond1_bits]
  by_cases zero : s.x 11 = 0
  · simp [zero,BitVec.add_assoc]
  · have ne : (s.x 11 != 0) = true := by simpa only [bne_iff_ne] using zero
    simp [ne,zero,BitVec.add_assoc]

theorem caller_guard_fields (s : Arm64.State) :
    (Lower.execList callerGuard s).x 4 = (if s.x 11 = 0 then 1 else 0) ∧
    (Lower.execList callerGuard s).pc = (if s.x 11 = 0 then s.pc+20 else s.pc+24) :=
  caller_guard_aux s (Lower.execList callerCompare s)
    (Arm64.exec (one_target_instruction% 2130) (Lower.execList callerCompare s)) rfl rfl

theorem add_reg_r (s : Arm64.State) (rd rn rm : Reg) :
    Arm64.exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) s =
      {s.writeX rd (s.readX rn+s.readX rm) with pc := s.pc+4} := by
  simp [Lower.exec_add,Arm64.execAdd,Arm64.operand,Arm64.shift,State.read,State.write,
    Arm64.Width.bits,Lower.add_value]

theorem caller_sum_fields (s : Arm64.State) :
    (Lower.execList callerSum s).x 3 = s.x 9+s.x 11 ∧
    (Lower.execList callerSum s).x 4 = s.x 11 ∧
    (Lower.execList callerSum s).pc = s.pc+16 := by
  simp only [callerSum,Lower.execList_cons,Lower.execList_nil,orr_reg_r,add_reg_r,
    State.readX,State.writeX,BitVec.reduceToNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
  simp [show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (0 : Fin 31).val = 0 from rfl,BitVec.add_assoc]

theorem caller_helper_sum_fields (s : Arm64.State) :
    (Lower.execList callerHelperSum s).x 3 = s.x 9+s.x 11 ∧
    (Lower.execList callerHelperSum s).x 4 = s.x 10 ∧
    (Lower.execList callerHelperSum s).pc = s.pc+20 := by
  rw [callerHelperSum,Lower.execList_append]
  simp only [Lower.execList_cons,Lower.execList_nil,orr_reg_r,State.readX,State.writeX,
    BitVec.reduceToNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
  have keep := SClean.RegisterPath.lower callerSum 10 s (by decide +kernel)
  have fields := caller_sum_fields s
  simp [show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,fields,keep,BitVec.add_assoc]

def callerRoots : List Nat := [6,9,10,11,12,13,14,15,19,20,21,22,23,24,25,26,27,28,29]

theorem caller_pure_keeps :
    (∀ q ∈ callerRoots, callerGuard.all (SClean.RegisterPath.keeps q) = true) ∧
    (∀ q ∈ callerRoots, callerSum.all (SClean.RegisterPath.keeps q) = true) ∧
    (∀ q ∈ callerRoots, callerHelperSum.all (SClean.RegisterPath.keeps q) = true) := by decide +kernel

#print axioms caller_guard_fields
#print axioms caller_helper_sum_fields
end SDscan.Split.HelperIdent
