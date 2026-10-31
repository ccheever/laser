import SDscan.Split.InlineIdent.Scalar.Hyphen
import SDscan.Split.InlineIdent.ScalarHelper.LookPC
import SDscan.Split.InlineIdent.ScalarHelper.Paths
import SDscan.Split.InlineIdent.ScalarHelper.Letters

/-! [inferred] The helper's hyphen lead and bounded-byte call reach the letter test.
-- @ref LLP 0002.003#34-producers — keep the extra helper literal move in the actual path.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarHyphenHead : List Instr := (sourceCode.toList.drop 18).take 4
def scalarHyphenLead : List Instr := scalarReadCode++scalarHyphenHead
def scalarHyphenPrefix : List Instr := scalarHyphenLead++scalarLookahead

theorem scalar_hyphen_head_pc (s : Arm64.State) (notWord : s.x 0 ≠ 0) (hyphen : s.x 12 = 45) :
    (Lower.execList scalarHyphenHead s).pc = s.pc+16 := by
  let first := Arm64.exec (.compareBranch .x64 false 0 144) s
  let second := Arm64.exec (.moveWide .x64 .movz 1 45 0) first
  let third := Arm64.exec (.addSub .x64 true true 31 12 (.imm 45)) second
  have p1 : first.pc = s.pc+4 := scalar_cbz_fallthrough s 144 notWord
  have p2 : second.pc = first.pc+4 := rfl
  have p3 : third.pc = second.pc+4 := rfl
  have condition : Arm64.condition third.flags 1 = false := by
    apply scalar_cmp45_eq second
    simpa [second,first,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
      show (12 : Fin 31).val = 12 from rfl] using hyphen
  change (Arm64.exec (.branchCond 1 124) third).pc = _
  rw [scalar_bne_fallthrough third 124 condition,p3,p2,p1]
  bv_omega

theorem scalar_hyphen_lead_gp (s : FragmentV1Machine.State) (r : Fin 31)
    (r0 : r.val ≠ 0) (r1 : r.val ≠ 1) (r12 : r.val ≠ 12) (r17 : r.val ≠ 17) :
    (Word.execute scalarHyphenLead s).machine.x r = s.machine.x r := by
  exact scalar_frame_execute [0,1,12,17] scalarHyphenLead (by decide +kernel) s r (by simp [r0,r1,r12,r17])

theorem scalar_hyphen_lead_memory (s : FragmentV1Machine.State) :
    (Word.execute scalarHyphenLead s).machine.mem = s.machine.mem := by
  rw [Word.execute_machine]
  exact scalar_nonstoring_memory scalarHyphenLead s.machine (by decide +kernel)

theorem scalar_hyphen_lead_pc (s : FragmentV1Machine.State) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (hyphen : (scalarCurrent s).setWidth 64 = 45) :
    (Word.execute scalarHyphenLead s).machine.pc = s.machine.pc+88 := by
  have word : (Word.execute scalarReadCode s).machine.x 0 ≠ 0 := by rw [scalar_read_value,notWord]; decide
  have byte : (Word.execute scalarReadCode s).machine.x 12 = 45 := (scalar_read_byte s).trans hyphen
  rw [scalarHyphenLead,Word.execute_append,Word.execute_machine,scalar_hyphen_head_pc _ word byte,scalar_read_pc s active]
  bv_omega

theorem scalar_hyphen_prefix_cursor (s : FragmentV1Machine.State) (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64) :
    (Word.execute scalarHyphenPrefix s).machine.x 11 = s.machine.x 11 := by
  rw [scalarHyphenPrefix,Word.execute_append,Word.execute_machine,scalar_lookahead_gp]
  · exact scalar_hyphen_lead_gp s 11 (by decide) (by decide) (by decide) (by decide)
  · rw [scalar_hyphen_lead_gp s 6 (by decide) (by decide) (by decide) (by decide)]; exact nowrap
  all_goals decide

theorem scalar_hyphen_prefix_pc (s : FragmentV1Machine.State) (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (hyphen : (scalarCurrent s).setWidth 64 = 45) :
    (Word.execute scalarHyphenPrefix s).machine.pc = s.machine.pc+152 := by
  rw [scalarHyphenPrefix,Word.execute_append,Word.execute_machine,scalar_lookahead_pc]
  · rw [scalar_hyphen_lead_pc s active notWord hyphen]; bv_omega
  · rw [scalar_hyphen_lead_gp s 6 (by decide) (by decide) (by decide) (by decide)]; exact nowrap

#print axioms scalar_hyphen_prefix_pc
end SDscan.Split.InlineIdent.ScalarHelper
