/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedResumeEgress.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.LinearUpgrade
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.CallRows.ReturnResume.Complete

/-!
[inferred] Strengthen caller resumption with private-home scope while reusing
its exact endpoint, full relation and suspended-register initialization proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain public scope through actual caller reloads and result assignments.
-/
namespace SClean.Split.Values.Source.ScopedResume
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.ReturnResume
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem encoded_nestedReturn_data (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)))
    (target : Addr) (value : s.machine.mem.readLE
      (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) 8 = target)
    (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ R3.nestedReturn layout ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    PublicSegments.Segment image scopeFrame codeBase s (Word.execute (R3.nestedReturn layout) s) ∧
      (Word.execute (R3.nestedReturn layout) s).machine.pc = target ∧
      R3.DataRel p image a ir (Word.execute (R3.nestedReturn layout) s) ∧
      (Word.execute (R3.nestedReturn layout) s).machine.mem = s.machine.mem ∧
      (Word.execute (R3.nestedReturn layout) s).initialized = s.initialized := by
  obtain ⟨ghost, related⟩ := data
  have snapshot : s.entry.input = a := related.snapshot.1
  have regions : s.entry.regions = entryRegions p a := related.snapshot.2
  have base : s.machine.x 6 = a.frames := related.frameBase
  have located := located_nestedReturn image s layout before after instructions
    (by simpa only [snapshot] using pc)
  have reserved := Word.reserved_execute (R3.nestedReturn layout) s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  have memory : (Word.execute (R3.nestedReturn layout) s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact nestedReturn_mem layout s.machine
  have init := nestedReturn_initialized layout s
  have slot : layout.savedLink ∈ layout.slots := by simp [FunctionFrame.slots]
  have bounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame layout member layout.savedLink slot
  have free : (R3.nestedReturn layout).all EntryScope.free = true := by
    change (compactMemoryAt true .x 30 6 (layout.offset+layout.savedLink)++[Arm64.Instr.branchReg 30 true]).all EntryScope.free = true
    rw [List.all_append,FreeRecipes.frame true 30 _ bounds.1 bounds.2]
    rfl
  have scope := EntryScope.free_path scopeFrame codeBase _ s free
  refine ⟨⟨_,rfl,located,?_,scope⟩,?_,?_,memory,init⟩
  · apply (Word.safe_append _ _ s).mpr
    refine ⟨compactSlot_safe p a s 30 _ true related.frameBase ?_
      related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation static.allocation layout member layout.savedLink ?_)
      (fun _ => initialized), Word.safe_of_no_access _ _ ?_⟩
    · rw [regions]
      exact privateFrameRegion_mem p a
    · simp [FunctionFrame.slots]
    · intro i hi state
      have eq := List.mem_singleton.mp hi
      subst i
      rfl
  · rw [Word.execute_machine, nestedReturn_pc, base, value]
  · apply R3.dataRel_readOnly p image a ir (withPC s ghost) _ related memory init
      (Word.execute_entry _ _) ?_ reserved.2.1 reserved.1 reserved.2.2
    intro frame hf home hh r hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation frame hf home hh r hr).1
    have link : r ≠ (30 : Fin 31) := by
      intro eq
      have eqv := congrArg Fin.val eq
      change r.val = 30 at eqv
      omega
    have scratch : r ≠ (17 : Fin 31) := by
      intro eq
      have eqv := congrArg Fin.val eq
      change r.val = 17 at eqv
      omega
    rw [Word.execute_machine]
    exact nestedReturn_other layout s.machine r link scratch


#print axioms encoded_nestedReturn_data
end SClean.Split.Values.Source.ScopedResume
