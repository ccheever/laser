import SDscan.Split.HelperIdent.LocalEquivalence

/-! [inferred] A helper cursor already at or beyond its limit follows the
actual guard and gap branch without reading source data.
-- @ref LLP 0002.003#34-producers — cover the entry guard's empty-scan arm explicitly.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def outsideCode : List Instr := guardCode++[.branch false (60#64)]

theorem outside_result (s : FragmentV1Machine.State)
    (outside : (s.machine.x 10).toNat ≤ (s.machine.x 11).toNat)
    (pc : s.machine.pc = s.entry.input.imageBase+(7328#64)) :
    Word.Located localImage outsideCode s ∧ Word.Safe outsideCode s ∧
    outsideCode.all SShape.Split.Values.Scan.readOnly = true ∧
    (Word.execute outsideCode s).machine.pc = s.entry.input.imageBase+(7556#64) ∧
    (Word.execute outsideCode s).machine.x = s.machine.x := by
  have guard := guard_fields s.machine
  have guardedPC : (Word.execute guardCode s).machine.pc = s.entry.input.imageBase+(7496#64) := by
    rw [Word.execute_machine,guard.1,if_pos outside,pc]
    bv_omega
  refine ⟨?_,noAccess_safe outsideCode (by decide +kernel) s,by decide +kernel,?_,?_⟩
  · rw [outsideCode,Word.located_append]
    refine ⟨guard_located s pc,?_,trivial⟩
    refine ⟨1874,by rw [local_instruction_count]; decide,?_,?_⟩
    · exact (helper_lookup 46 (by decide)).trans (by decide +kernel)
    · rw [Word.execute_entry]; exact guardedPC
  · rw [outsideCode,Word.execute_append]
    change (Word.execute guardCode s).machine.pc+(60#64) = _
    rw [guardedPC]
    bv_omega
  · rw [outsideCode,Word.execute_append]
    change (Word.execute guardCode s).machine.x = s.machine.x
    rw [Word.execute_machine]
    exact guard.2.1

#print axioms outside_result
end SDscan.Split.HelperIdent
