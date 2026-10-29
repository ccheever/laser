/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallPointer.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.CallRows.CallEntry.Pointer

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem encoded_homePointer (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (function : layout.function = ir.frame.function)
    (home : Home) (hm : home ∈ layout.homes)
    (located : Word.Located image (compactHomePointer layout home) s) :
    ∃ t, t = Word.execute (compactHomePointer layout home) s ∧ PublicSegments.Segment image scopeFrame codeBase s t ∧
      DataRel p image a ir t ∧ t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧
      t.machine.x 0 = (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8
        else homeAddress a layout home) := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  let code := compactHomePointer layout home
  have memory : (Word.execute code s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact homePointer_mem layout home s.machine
  have initialized := execute_no_stores code s (homePointer_no_stores layout home)
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  have slot : home.offset ∈ layout.slots := by simp [FunctionFrame.slots,List.mem_map.mpr ⟨home,hm,rfl⟩]
  have bounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame layout member home.offset slot
  have free : code.all EntryScope.free = true := by
    unfold code compactHomePointer
    split
    · exact FreeRecipes.frame true 0 _ bounds.1 bounds.2
    · exact FreeRecipes.compact_address _ _ _
  have scope := EntryScope.free_path scopeFrame codeBase code s free
  refine ⟨Word.execute code s,rfl,⟨_,rfl,located,?_,scope⟩, ?_, memory, initialized, ?_⟩
  · unfold code compactHomePointer
    cases indirect : home.indirect with
    | false => simpa only [indirect, Bool.false_eq_true, ite_false] using compactAddress_safe 0 6 (layout.offset+home.offset) s
    | true =>
      simp only [indirect, ite_true]
      apply compactSlot_safe p a s 0 _ true base ?_ related.artifactEntry.frameNoWrap
        (allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm))
        (fun _ => S4Homes.Recipe.CallRows.CallEntry.indirect_home_initialized p candidate image static a ir (withPC s pc) related layout member function home hm indirect)
      rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
      exact privateFrameRegion_mem p a
  · apply dataRel_readOnly p image a ir (withPC s pc) _ related memory initialized (Word.execute_entry code s)
      ?_ reserved.2.1 reserved.1 reserved.2.2
    intro frame hf h hh r hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation frame hf h hh r hr).1
    have nonzero : r ≠ (0 : Fin 31) := by
      intro equal
      have val := congrArg Fin.val equal
      change r.val = 0 at val
      omega
    have scratch : r ≠ (17 : Fin 31) := by
      intro equal
      have val := congrArg Fin.val equal
      change r.val = 17 at val
      omega
    rw [Word.execute_machine]
    exact homePointer_other layout home s.machine r nonzero scratch
  · rw [Word.execute_machine]
    simpa only [base, homeAddress] using compactHomePointer_value s.machine layout home

#print axioms encoded_homePointer
end SClean.Split.Values.Source.ScopedCall
