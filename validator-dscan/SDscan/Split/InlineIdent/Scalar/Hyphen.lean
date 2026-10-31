import SDscan.Split.InlineIdent.Scalar.LookPC
import SDscan.Split.InlineIdent.Scalar.Paths
import SDscan.Split.InlineIdent.Scalar.Letters

/-! [inferred] The original hyphen path loads the next source byte and reaches its letter test.
-- @ref LLP 0002.003#34-producers — compose opaque scalar blocks to keep kernel normalization small.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarHyphenHead : List Instr := (sourceCode.toList.drop 17).take 3
def scalarHyphenLead : List Instr := scalarReadCode++scalarHyphenHead
def scalarHyphenPrefix : List Instr := scalarHyphenLead++scalarLookahead

theorem scalar_hyphen_head_pin : scalarHyphenHead = scalarStopLiteral.take 3 := by decide +kernel

theorem scalar_bne_fallthrough (s : Arm64.State) (offset : Addr)
    (condition : Arm64.condition s.flags 1 = false) :
    (Arm64.exec (.branchCond 1 offset) s).pc = s.pc+4 := by
  change (if Arm64.condition s.flags 1 then s.pc+offset else s.pc+4) = _
  rw [condition]
  rfl

theorem scalar_cmp45_equal (s : Arm64.State) (hyphen : s.x 4 = 45) :
    Arm64.condition (Arm64.exec (.addSub .x64 true true 31 4 (.imm 45)) s).flags 1 = false := by
  rw [SShape.Split.Values.Asm.cmp_imm_r,SShape.Split.Values.Asm.cond1]
  change (s.x 4 != 45) = false
  simp [hyphen]

theorem scalar_hyphen_head_pc (s : Arm64.State) (notWord : s.x 0 ≠ 0) (hyphen : s.x 4 = 45) :
    (Lower.execList scalarHyphenHead s).pc = s.pc+12 := by
  let first := Arm64.exec (.compareBranch .x64 false 0 264) s
  let second := Arm64.exec (.addSub .x64 true true 31 4 (.imm 45)) first
  have firstPC : first.pc = s.pc+4 := scalar_cbz_fallthrough s 264 notWord
  have secondPC : second.pc = first.pc+4 := scalar_cmp45_pc first
  have condition : Arm64.condition second.flags 1 = false := by
    apply scalar_cmp45_equal first
    exact hyphen
  rw [scalar_hyphen_head_pin]
  change (Arm64.exec (.branchCond 1 248) second).pc = _
  rw [scalar_bne_fallthrough second 248 condition,secondPC,firstPC]
  bv_omega

theorem scalar_hyphen_lead_gp (s : FragmentV1Machine.State) (r : Fin 31)
    (r0 : r.val ≠ 0) (r1 : r.val ≠ 1) (r4 : r.val ≠ 4) (r17 : r.val ≠ 17) :
    (Word.execute scalarHyphenLead s).machine.x r = s.machine.x r := by
  have checked : scalarHyphenLead.all (scalarFrameCheck [0,1,4,17]) = true := by decide +kernel
  exact scalar_frame_execute _ _ (List.all_eq_true.mp checked) s r (by simp [r0,r1,r4,r17])

theorem scalar_hyphen_lead_memory (s : FragmentV1Machine.State) :
    (Word.execute scalarHyphenLead s).machine.mem = s.machine.mem := by
  rw [Word.execute_machine]
  exact scalar_nonstoring_memory scalarHyphenLead s.machine (by decide +kernel)

theorem scalar_hyphen_lead_pc (s : FragmentV1Machine.State) (active : s.machine.x 5 < s.machine.x 7)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (hyphen : (scalarCurrent s).setWidth 64 = 45) :
    (Word.execute scalarHyphenLead s).machine.pc = s.machine.pc+80 := by
  have word : (Word.execute scalarReadCode s).machine.x 0 ≠ 0 := by rw [scalar_read_value,notWord]; decide
  have byte : (Word.execute scalarReadCode s).machine.x 4 = 45 := (scalar_read_byte s).trans hyphen
  rw [scalarHyphenLead,Word.execute_append,Word.execute_machine,scalar_hyphen_head_pc _ word byte,
    scalar_read_pc s active]
  bv_omega

theorem scalar_hyphen_prefix_cursor (s : FragmentV1Machine.State) (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64) :
    (Word.execute scalarHyphenPrefix s).machine.x 5 = s.machine.x 5 := by
  rw [scalarHyphenPrefix,Word.execute_append,Word.execute_machine,
    scalar_lookahead_gp _ (by rw [scalar_hyphen_lead_gp s 6 (by decide) (by decide) (by decide) (by decide)]; exact nowrap)
      5 (by decide) (by decide) (by decide) (by decide)]
  exact scalar_hyphen_lead_gp s 5 (by decide) (by decide) (by decide) (by decide)

theorem scalar_hyphen_prefix_pc (s : FragmentV1Machine.State) (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (active : s.machine.x 5 < s.machine.x 7)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (hyphen : (scalarCurrent s).setWidth 64 = 45) :
    (Word.execute scalarHyphenPrefix s).machine.pc = s.machine.pc+272 := by
  rw [scalarHyphenPrefix,Word.execute_append,Word.execute_machine,scalar_lookahead_pc]
  · rw [scalar_hyphen_lead_pc s active notWord hyphen]
    bv_omega
  · rw [scalar_hyphen_lead_gp s 6 (by decide) (by decide) (by decide) (by decide)]
    exact nowrap

#print axioms scalar_hyphen_prefix_pc
end SDscan.Split.InlineIdent
