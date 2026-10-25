import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.Simulation.Boundary.TerminalEgress

/-!
[inferred] Source entry is proved from a raw ABI state with uninitialized
private storage. Root egress has proved source/observation inversions and a
compact completion recipe; connecting return expressions to it remains open.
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
  have rootFunction := Boundary.terminal_root p image a ir s relation callers
  obtain ⟨ctx,context⟩ := Boundary.terminal_context p candidate image h a ir s relation callers
  have machineObserved := Boundary.observeChecked_stateRel p image a ir s relation
    ntok.toNat nref.toNat consumed.toNat observation checked
  -- Remaining: extract each actual return-expression slice, invoke expressions,
  -- copy each result to its checked slot, and locate the compact root egress.
  -- Boundary.egress_completion_from_results derives completion from the
  -- initialized result slots and the located compact egress; no statement or call oracle is used.
  sorry

end Validator.Lower.FragmentV1.Simulation
