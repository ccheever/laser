import SClean.Split.Memory.Cleanup.PositionFacts
import SClean.OrdinaryPC

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Actual non-control instruction pairs advance to the next mapped
coordinate, including a deleted target row. This says nothing about safety
or value equality.
-- @ref LLP 0002.003#34-producers — connect symbolic non-control rows to actual stuttering PCs.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def dataInstruction : Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => false
  | _ => true

theorem paired_sequential (sourceBase targetBase : Addr) (index : Nat) (instruction : Instr) (next : Option Instr)
    (values result : Symbolic.Pair) (source target : Arm64.State) (bound : index < 8985)
    (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (shape : next.isSome = Position.kept index)
    (checked : Symbolic.pairedOrdinary instruction next values = some result) :
    (Arm64.exec instruction source).pc = sourceBase+BitVec.ofNat 64 (4*(index+1)) ∧
      (JointInterpretation.optional next target).pc = targetBase+BitVec.ofNat 64 (4*Position.point (index+1)) := by
  unfold Symbolic.pairedOrdinary at checked
  cases left : Symbolic.ordinary instruction values.source with
  | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
  | some sourceValues =>
    cases right : Symbolic.optional next values.target with
    | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
    | some targetValues =>
      refine ⟨?_,OrdinaryPC.target targetBase index next values.target targetValues target bound targetPC shape right⟩
      rw [Recipe.sequential_pc instruction source (OrdinaryPC.ordinary instruction values.source sourceValues left),sourcePC]
      exact MappedControl.source_next sourceBase index

theorem data_sequential (sourceBase targetBase : Addr) (index : Nat) (instruction : Instr) (next : Option Instr)
    (after : List Nat) (values result : Symbolic.Pair) (source target : Arm64.State) (bound : index < 8985)
    (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (shape : next.isSome = Position.kept index) (data : dataInstruction instruction = true)
    (checked : Symbolic.step index after instruction next values = some result) :
    (Arm64.exec instruction source).pc = sourceBase+BitVec.ofNat 64 (4*(index+1)) ∧
      (JointInterpretation.optional next target).pc = targetBase+BitVec.ofNat 64 (4*Position.point (index+1)) := by
  have ordinary := paired_sequential sourceBase targetBase index instruction next values result source target bound sourcePC targetPC shape
  cases instruction with
  | adr page rt offset =>
    cases page with
    | true => exact ordinary checked
    | false =>
      change (if (BitVec.ofNat 64 (4*index)+offset).toNat = 4*8985 ∧ rt.toNat < 31 then
        match next with
        | some (.adr false other otherOffset) =>
          if other = rt ∧ (BitVec.ofNat 64 (4*Position.point index)+otherOffset).toNat = 4*6027 then
            some ⟨Symbolic.update values.source rt.toNat (Symbolic.atom 3 0 0),Symbolic.update values.target rt.toNat (Symbolic.atom 4 0 0)⟩
          else none
        | _ => none else none) = some result at checked
      split at checked
      · split at checked
        · rename_i other discarded targetOffset
          split at checked
          · have kept : Position.kept index = true := shape.symm
            refine ⟨?_,?_⟩
            · change source.pc+4 = _
              rw [sourcePC]
              exact MappedControl.source_next sourceBase index
            · change target.pc+4 = _
              rw [targetPC]
              exact ControlExecution.sequential targetBase index bound kept
          · contradiction
        · contradiction
      · contradiction
  | memory load size rt rn address =>
    cases address with
    | offset offset =>
      by_cases direct : rn = 6
      · subst rn; exact ordinary checked
      · simp only [Symbolic.step,if_neg direct] at checked
        split at checked
        · cases next with
          | none =>
            have removed : Position.kept index = false := shape.symm
            refine ⟨?_,targetPC.trans (ControlExecution.deleted targetBase index bound removed)⟩
            change source.pc+4 = _
            rw [sourcePC]
            exact MappedControl.source_next sourceBase index
          | some candidate =>
            dsimp only at checked
            split at checked
            · rename_i equal
              subst candidate
              have kept : Position.kept index = true := shape.symm
              refine ⟨?_,?_⟩
              · change source.pc+4 = _
                rw [sourcePC]
                exact MappedControl.source_next sourceBase index
              · change target.pc+4 = _
                rw [targetPC]
                exact ControlExecution.sequential targetBase index bound kept
            · contradiction
        · contradiction
    | _ => exact ordinary checked
  | branch link offset => contradiction
  | branchCond condition offset => contradiction
  | compareBranch width nonzero register offset => contradiction
  | testBranch nonzero register bit offset => contradiction
  | branchReg register ret => contradiction
  | _ => exact ordinary checked

#print axioms data_sequential
end SClean.Split.Memory.Cleanup
