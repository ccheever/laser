import SDscan.Split.InlineIdent.ScalarHelper.Read
import SDscan.Split.InlineIdent.Scalar.StopCore
import SDscan.Split.InlineIdent.Scalar.RegisterFrame

/-! [inferred] Actual helper-site advance and ordinary stopping branches.
-- @ref LLP 0002.003#34-producers — retain the helper's extra literal move and its distinct continuation.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarAdvanceCode : List Instr := (sourceCode.toList.drop 54).take 3
def scalarStopCode : List Instr := [1850,1851,1852,1853,1884].map atScalar

def scalarInactiveCode : List Instr := sourceCode.toList.take 3

theorem scalar_advance_cursor (s : Arm64.State) :
    (Lower.execList scalarAdvanceCode s).x 11 = s.x 11+1 := by
  simp [scalarAdvanceCode,sourceCode,Lower.execList_cons,Lower.execList_nil,
    Arm64.execAdd,Arm64.execLogical,Arm64.operand,Arm64.shift,Arm64.State.read,Arm64.State.write,
    Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,Lower.add_value,
    show (11 : Fin 31).val = 11 from rfl]

theorem scalar_advance_pc (s : Arm64.State) :
    (Lower.execList scalarAdvanceCode s).pc = s.pc-216 := by
  change s.pc+4+4+18446744073709551392#64 = s.pc-216
  bv_omega

theorem scalar_word_branch_pc (s : Arm64.State) (word : s.x 0 = 0) :
    (Arm64.exec (atScalar 1850) s).pc = s.pc+144 := by
  simp [atScalar,sourceCode,word,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits]

theorem scalar_cmp45_ne (s : Arm64.State) (different : s.x 12 ≠ 45) :
    Arm64.condition (Arm64.exec (.addSub .x64 true true 31 12 (.imm 45)) s).flags 1 = true := by
  rw [SShape.Split.Values.Asm.cmp_imm_r,SShape.Split.Values.Asm.cond1]
  change (s.x 12 != 45) = true
  exact bne_iff_ne.mpr different

theorem scalar_cmp45_eq (s : Arm64.State) (same : s.x 12 = 45) :
    Arm64.condition (Arm64.exec (.addSub .x64 true true 31 12 (.imm 45)) s).flags 1 = false := by
  rw [SShape.Split.Values.Asm.cmp_imm_r,SShape.Split.Values.Asm.cond1]
  change (s.x 12 != 45) = false
  simp [same]

theorem scalar_stop_pc (s : Arm64.State) (notWord : s.x 0 ≠ 0) (notHyphen : s.x 12 ≠ 45) :
    (Lower.execList scalarStopCode s).pc = s.pc+156 := by
  let first := Arm64.exec (.compareBranch .x64 false 0 144) s
  let second := Arm64.exec (.moveWide .x64 .movz 1 45 0) first
  let third := Arm64.exec (.addSub .x64 true true 31 12 (.imm 45)) second
  let fourth := Arm64.exec (.branchCond 1 124) third
  have p1 : first.pc = s.pc+4 := scalar_cbz_fallthrough s 144 notWord
  have p2 : second.pc = first.pc+4 := rfl
  have p3 : third.pc = second.pc+4 := rfl
  have condition : Arm64.condition third.flags 1 = true := by
    apply scalar_cmp45_ne second
    simpa [second,first,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,show (12 : Fin 31).val = 12 from rfl] using notHyphen
  have p4 : fourth.pc = third.pc+124 := scalar_bne_taken third 124 condition
  change fourth.pc+20 = s.pc+156
  rw [p4,p3,p2,p1]
  bv_omega

theorem scalar_inactive_pc (s : Arm64.State) (inactive : s.x 10 ≤ s.x 11) :
    (Lower.execList scalarInactiveCode s).pc = s.pc+228 := by
  simp [scalarInactiveCode,sourceCode,SDscan.Split.InlineIdent.Helper.header_flags,inactive,
    Arm64.execLogical,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.readX,
    Arm64.State.writeX,Arm64.operand,Arm64.shift,BitVec.add_assoc,
    show (11 : Fin 31).val = 11 from rfl,show (10 : Fin 31).val = 10 from rfl]

theorem scalar_stop_gp (s : FragmentV1Machine.State) (r : Fin 31) (notOne : r.val ≠ 1) :
    (Word.execute scalarStopCode s).machine.x r = s.machine.x r :=
  scalar_frame_execute [1] scalarStopCode (by decide +kernel) s r (by simp [notOne])

#print axioms scalar_stop_pc
end SDscan.Split.InlineIdent.ScalarHelper
