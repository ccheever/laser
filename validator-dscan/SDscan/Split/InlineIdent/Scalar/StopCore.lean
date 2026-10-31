import SDscan.Split.InlineIdent.Code
import SShape.Split.Values.Asm
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarStopLiteral : List Instr := [
  .compareBranch .x64 false 0 264,
  .addSub .x64 true true 31 4 (.imm 45),
  .branchCond 1 248,.branch false 20]

theorem scalar_cbz_fallthrough (s : Arm64.State) (offset : Addr) (nonzero : s.x 0 ≠ 0) :
    (Arm64.exec (.compareBranch .x64 false 0 offset) s).pc = s.pc+4 := by
  simp [Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,nonzero]
  intro impossible
  exact False.elim (nonzero impossible)

theorem scalar_cmp45_pc (s : Arm64.State) :
    (Arm64.exec (.addSub .x64 true true 31 4 (.imm 45)) s).pc = s.pc+4 := rfl

theorem scalar_cmp45_ne (s : Arm64.State) (different : s.x 4 ≠ 45) :
    Arm64.condition (Arm64.exec (.addSub .x64 true true 31 4 (.imm 45)) s).flags 1 = true := by
  rw [SShape.Split.Values.Asm.cmp_imm_r,SShape.Split.Values.Asm.cond1]
  change (s.x 4 != 45) = true
  exact bne_iff_ne.mpr different

theorem scalar_bne_taken (s : Arm64.State) (offset : Addr)
    (condition : Arm64.condition s.flags 1 = true) :
    (Arm64.exec (.branchCond 1 offset) s).pc = s.pc+offset := by
  change (if Arm64.condition s.flags 1 then s.pc+offset else s.pc+4) = _
  rw [condition]
  rfl

theorem scalar_stop_core (s : Arm64.State) (notWord : s.x 0 ≠ 0) (notHyphen : s.x 4 ≠ 45) :
    (Lower.execList scalarStopLiteral s).pc = s.pc+276 := by
  let first := Arm64.exec (.compareBranch .x64 false 0 264) s
  let second := Arm64.exec (.addSub .x64 true true 31 4 (.imm 45)) first
  let third := Arm64.exec (.branchCond 1 248) second
  have p1 : first.pc = s.pc+4 := scalar_cbz_fallthrough s 264 notWord
  have p2 : second.pc = first.pc+4 := scalar_cmp45_pc first
  have condition : Arm64.condition second.flags 1 = true := by
    apply scalar_cmp45_ne first
    change s.x 4 ≠ 45
    exact notHyphen
  have p3 : third.pc = second.pc+248 := scalar_bne_taken second 248 condition
  change third.pc+20 = s.pc+276
  rw [p3,p2,p1]
  bv_omega

#print axioms scalar_stop_core
end SDscan.Split.InlineIdent
