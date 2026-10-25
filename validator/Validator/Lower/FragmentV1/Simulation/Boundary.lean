import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.Simulation.Boundary.TerminalReturn

/-!
[inferred] Source entry is proved from a raw ABI state with uninitialized
private storage. Terminal completion evaluates the actual certified return
expressions, stores the results, and executes the compact root egress.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — no public caller supplies StateRel.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

theorem entry_stateRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (FragmentV1Machine.lift p a raw))
    (ha : FragmentV1Machine.ArtifactEntryFor p image.toArtifact a (FragmentV1Machine.lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    ∃ fuel body, Word.Prefix image a fuel (FragmentV1Machine.lift p a raw) body ∧
      StateRel p image a ir body := by
  obtain ⟨entry⟩ := Boundary.static_entry_syntax p candidate image h
  let body := Word.execute (Boundary.preparationCode entry.homes) (FragmentV1Machine.lift p a raw)
  refine ⟨(Boundary.preparationCode entry.homes).length,body,
    Boundary.preparation_prefix p candidate image h entry a raw hc he ha,?_⟩
  apply Boundary.entry_stateRel_of_descriptors p candidate image h entry a raw ir hc he ha hir
  exact Boundary.preparation_descriptorRel p candidate image h entry a raw ir he ha hir

#print axioms entry_stateRel

theorem terminal_completion (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    TerminalCorrect p image := by
  intro a ir final s outcome observation relation terminal observed safe
  obtain ⟨es,rest,ntok,nref,consumed,todo,callers,finalShape,values,checked⟩ :=
    Boundary.observable_step p a ir final outcome observation terminal observed
  obtain ⟨e0,e1,e2,returnExpressions,eval0,eval1,eval2⟩ :=
    Boundary.evalList_three ir.frame ir.state es _ _ _ values
  obtain ⟨returnNode,returnNodeMember,returnNodeFunction,returnNodeSource,returnPC⟩ :=
    Boundary.terminal_node p image a ir s relation es rest todo
  obtain ⟨ctx,plan,context,pc⟩ := Boundary.return_plan p candidate image h a ir s relation callers
    returnNode returnNodeMember returnNodeFunction e0 e1 e2
    (by simpa only [returnExpressions] using returnNodeSource) returnPC
  exact Boundary.terminal_return_plan p candidate image h expressions a ir s relation callers
    ctx context e0 e1 e2 ntok nref consumed eval0 eval1 eval2 plan pc observation checked

#print axioms terminal_completion

end Validator.Lower.FragmentV1.Simulation
