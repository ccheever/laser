/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallBranch.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.CallRows.CallEntry.Branch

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

theorem encoded_bl_data (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (offset : Addr)
    (located : Word.Located image [.branch true offset] s) :
    ∃ t, t = Word.exec (.branch true offset) s ∧ PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.x 30 = s.machine.pc + 4 ∧ t.machine.pc = s.machine.pc + offset := by
  obtain ⟨pc, related⟩ := data
  have memory := bl_preserves_mem s offset
  have reserved := Word.reserved_execute [.branch true offset] s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  refine ⟨Word.exec (.branch true offset) s, rfl,
    ⟨[.branch true offset], rfl, located, Word.safe_of_no_access _ s (by
      intro i hi state
      have same := List.mem_singleton.mp hi
      subst i
      rfl),EntryScope.free_path scopeFrame codeBase _ s rfl⟩,?_,?_,rfl⟩
  · apply dataRel_readOnly p image a ir (withPC s pc) _ related memory.1 memory.2 rfl
      ?_ reserved.2.1 reserved.1 reserved.2.2
    intro layout hl home hm r register
    have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r register).1
    have different : r ≠ (30 : Fin 31) := by
      intro same
      have val := congrArg Fin.val same
      change r.val = 30 at val
      omega
    change (Arm64.exec (.branch true offset) s.machine).x r = _
    rw [bl_correct]
    exact write_reg_other s.machine 30 r _ different
  · change (Arm64.exec (.branch true offset) s.machine).x 30 = _
    rw [bl_correct]
    exact write_reg_same s.machine 30 _
theorem branch_to_callee (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (original s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (syn : S4Homes.Recipe.CallRows.CallEntry.Syntax p image a ir original destinations name args tail)
    (prepared : Prepared) (bindings : PreparedBindings image a ir syn.callee prepared s)
    (descriptors : PreparedDescriptors a syn.callee prepared s)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 syn.argumentsEnd) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 syn.calleeStart ∧
      t.machine.x 30 = a.imageBase + BitVec.ofNat 64 syn.returnByte ∧
      PreparedBindings image a ir syn.callee prepared t ∧ PreparedDescriptors a syn.callee prepared t ∧
      LiveSlotsSame image a ir s t := by
  obtain ⟨ghostPC, related⟩ := data
  have slice := S4Homes.Recipe.CallRows.CallEntry.window_resolved p candidate image static syn.whole syn.labels syn.all syn.bytes
    syn.gathered syn.pools syn.resolved _ syn.argumentsEnd syn.returnByte syn.branchWindow
  obtain ⟨fresh, output, instructions, built, gathered, _, resolved, aligned, bound, located⟩ := slice
  let offset := BitVec.ofInt 64 (Int.ofNat syn.calleeStart - Int.ofNat syn.argumentsEnd)
  have located := Simulation.Expressions.located_single image a s syn.argumentsEnd (.branch true offset)
    syn.branchSlice aligned related.snapshot.1 pc
  obtain ⟨t, same, segment, tData, link, endPC⟩ := encoded_bl_data scopeFrame codeBase p candidate image static smallFrame smallImage a ir s
    ⟨ghostPC, related⟩ offset located
  have readOnly := bl_preserves_mem s offset
  have memory : t.machine.mem = s.machine.mem := by rw [same]; exact readOnly.1
  have initialized : t.initialized = s.initialized := by rw [same]; exact readOnly.2
  have ready := prepared_readOnly image a ir syn.callee prepared s t bindings descriptors memory initialized
  refine ⟨t, segment, tData, ?_, ?_, ready.1, ready.2,
    liveSlotsSame_readOnly image a ir s t memory initialized⟩
  · rw [endPC, pc]
    exact Simulation.Expressions.jump_address a.imageBase syn.argumentsEnd syn.calleeStart
  · rw [link, pc, syn.returnAt, BitVec.ofNat_add, BitVec.add_assoc]
    rfl

#print axioms branch_to_callee
end SClean.Split.Values.Source.ScopedCall
