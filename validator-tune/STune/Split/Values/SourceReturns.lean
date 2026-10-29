import STune.Split.Values.SourceTrace

/-!
[inferred] The actual clean returns use checked caller continuations. The
source monitor supplies graph membership, independently of target control.
-- @ref LLP 0002.003#34-producers — retain actual return edges at symbolic block boundaries.
-/
namespace STune.Split.Values.SourceReads
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean
open SClean.Split.Memory.Cleanup
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] SClean.Position.source SClean.Position.target SClean.Position.point SClean.Position.kept

def ReturnPrimitive (a : EntryInput) (host : Addr) (instruction : Instr) (state : FragmentV1Machine.State) : Prop :=
  if instruction = .branchReg 30 true then
    (state.machine.x 30 = host ∧ STune.sourceIndex state < 1251) ∨
      ∃ next ∈ nexts (STune.sourceIndex state), state.machine.x 30 = a.imageBase+BitVec.ofNat 64 (4*next)
  else True

theorem return_expected (context index : Nat) (contextBound : context < SClean.Demand.proposal.frames.size)
    (lower : (SClean.Demand.frame context).entry ≤ index) (upper : index < (SClean.Demand.frame context).stop)
    (returned : SClean.Position.source index = .branchReg 30 true) :
    match (SClean.Demand.frame context).parent with
    | none => nexts (SClean.Position.point index) = [] ∧ SClean.Position.point index < 1251
    | some parent => SClean.Position.point (parent.2+1) ∈ nexts (SClean.Position.point index) := by
  have bound : context < 22 := by rw [SourceFacts.context_count] at contextBound; exact contextBound
  have checked := Array.all_eq_true.mp SourceFacts.returns context (by simpa using bound)
  rw [Array.getElem_range] at checked
  unfold SourceFacts.returnCheck at checked
  have offsetBound : index-(SClean.Demand.frame context).entry <
      (SClean.Demand.frame context).stop-(SClean.Demand.frame context).entry := by omega
  have item := List.all_eq_true.mp checked (index-(SClean.Demand.frame context).entry) (List.mem_range.mpr offsetBound)
  have restore : (SClean.Demand.frame context).entry+(index-(SClean.Demand.frame context).entry) = index := by omega
  dsimp only at item
  rw [restore,if_pos returned] at item
  cases parent : (SClean.Demand.frame context).parent with
  | none => simpa only [parent,decide_eq_true_eq] using item
  | some pair => simpa only [parent,decide_eq_true_eq] using item

theorem cursor_return (run : CleanRun) (head : List Instr) (target : FragmentV1Machine.State)
    (cursor : CleanCursor run (SClean.Split.Memory.Replay.stateAt run head) target)
    (instruction : Instr) (next : cursor.next = some instruction) :
    ReturnPrimitive run.a (run.target.machine.x 30) instruction target := by
  unfold ReturnPrimitive
  by_cases returned : instruction = .branchReg 30 true
  · rw [if_pos returned]
    subst instruction
    obtain ⟨retained,targetEq⟩ := cursor.retained_candidate (.branchReg 30 true) (by rw [next]; simp)
    have shape := SourceFacts.checked cursor.index cursor.indexBound
    simp only [SourceFacts.shape,retained,↓reduceIte,targetEq,decide_eq_true_eq] at shape
    have sourceRet : Position.source cursor.index = .branchReg 30 true := shape.2.2
    have facts := cursor.certificate.source cursor.offset cursor.bound
    have known := ReturnSelection.checked (SClean.Links.atRow cursor.block.context cursor.index) cursor.row
      (cursor.certificate.links cursor.offset cursor.bound).1 cursor.machine.reachable
      (by rw [facts.2.1]; exact sourceRet)
    rw [facts.1] at known
    have actual := cursor.machine.targetOrigins 30 _ known
    change target.machine.x 30 = ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)
      (((SClean.Demand.frame cursor.block.context).parent.map (fun pair => pair.2+1)).getD 0) at actual
    have positionBound := position_target_bound cursor.index cursor.indexBound retained
    have entryBase : target.entry.input.imageBase = run.a.imageBase := by
      rw [cursor.machine.targetEntry,run.entry.canonical]
      rfl
    have indexEq := STune.sourceIndex_of_pc target (Position.point cursor.index) positionBound
      (by rw [entryBase]; exact cursor.machine.targetPC)
    rw [indexEq]
    have bounds := cursor.certificate.bounds cursor.offset cursor.bound
    have expected := return_expected cursor.block.context cursor.index cursor.certificate.flow.context bounds.1 bounds.2.1 sourceRet
    cases parent : (SClean.Demand.frame cursor.block.context).parent with
    | none =>
      rw [parent] at expected
      apply Or.inl
      refine ⟨?_,expected.2⟩
      simpa only [parent,Option.map_none,Option.getD_none,ControlExecution.targetOrigin,↓reduceIte] using actual
    | some pair =>
      rw [parent] at expected
      apply Or.inr
      refine ⟨Position.point (pair.2+1),expected,?_⟩
      simpa only [parent,Option.map_some,Option.getD_some,ControlExecution.targetOrigin,
        show pair.2+1 ≠ 0 by omega,↓reduceIte] using actual
  · rw [if_neg returned]
    trivial

#print axioms cursor_return
end STune.Split.Values.SourceReads
