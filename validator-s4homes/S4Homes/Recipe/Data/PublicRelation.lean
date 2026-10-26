import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.MemoryFrame
import S4Homes.Recipe.Data.Scratch

/-!
[observed] Syntax port of `S4Homes/R3/Data/PublicRelation.lean` to the atomic recipe builder.

[inferred] A public store changes source memory and initialization while
all cells and private live slots retain their representations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close StateRel after equal public-memory effects.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem placed_safe_code {p : Program} {image : Image} {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : DataRel p image a ir s) (code : List Arm64.Instr) (safe : Word.Safe code s) :
    FragmentV1Machine.Placed image.words a.imageBase (Word.execute code s).machine.mem := by
  obtain ⟨pc, related⟩ := data
  have compatible : Word.CompatibleRegions s := by
    rw [Word.CompatibleRegions, show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact related.entryContract.2.2.2.2.2.2.2.1
  have immutable := Word.execute_immutable code s compatible safe
  apply Word.placed_of_memory_frame _ _ _ _ related.placed
  intro j hj k hk
  apply immutable ⟨"$image", .constant, a.imageBase, a.imageBytes, 4, false⟩
  · rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    simp [entryRegions]
  · rfl
  · change a.imageBase.toNat ≤ (a.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k).toNat ∧
      (a.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k).toNat < a.imageBase.toNat+a.imageBytes
    have nowrap := related.artifactEntry.noWrap
    have extent := related.extent
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat _ (4*j+k) (by omega)]
    omega

theorem dataRel_public_effect {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s t : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (mem : Mem) (initialized : Addr → Bool)
    (same : LiveSlotsSame image a ir s t) (entry : t.entry = s.entry)
    (placed : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem)
    (publicMemory : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr → t.machine.mem addr = mem addr)
    (publicInitialized : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr → t.initialized addr = initialized addr)
    (host : ∀ j, j < 10 → SlotSame s t (a.frames+BitVec.ofNat 64 (8*j)))
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    DataRel p image a {ir with state := {ir.state with mem, initialized}} t := by
  refine ⟨s.machine.pc, {
    entryContract := by simpa only [withPC_entry, entry] using related.entryContract
    rawEntry := by simpa only [withPC_entry, entry] using related.rawEntry
    artifactEntry := by simpa only [withPC_entry, entry] using related.artifactEntry
    placed := placed
    extent := related.extent
    snapshot := by simpa only [withPC_entry, entry] using related.snapshot
    publicMemory := publicMemory
    publicInitialized := publicInitialized
    current := ?_
    callers := ?_
    control := related.control
    completeControl := related.completeControl
    suspendedControl := suspended_memoryFrame p image a ir s _ same ir.frame (by simp) ir.callers (fun _ h => h) related.suspendedControl
    frameShape := related.frameShape
    cellShape := related.cellShape
    suspendedRegisters := ?_
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := by change t.machine.sp = t.entry.machine.sp; rw [entry]; exact stack.trans related.stack }⟩
  · obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.current
    exact ⟨layout, hl, function,
      bindingRel_memoryFrame p candidate image static a ir s _ same ir.frame (by simp) layout hl function true (registers layout hl) bindings,
      descriptorRel_memoryFrame image a ir s _ same ir.frame (by simp) layout hl function descriptors⟩
  · intro caller hc
    obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.callers caller hc
    have active : caller.frame ∈ ir.frame::ir.callers.map (·.frame) := List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, hc, rfl⟩)
    exact ⟨layout, hl, function,
      bindingRel_memoryFrame p candidate image static a ir s _ same caller.frame active layout hl function false (registers layout hl) bindings,
      descriptorRel_memoryFrame image a ir s _ same caller.frame active layout hl function descriptors⟩
  · intro caller hc layout hl function home hm registered
    have active : caller.frame ∈ ir.frame::ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, hc, rfl⟩)
    exact slotSame_initialized s t _
      (same caller.frame active layout hl function home.offset (live_home layout home hm))
      (related.suspendedRegisters caller hc layout hl function home hm registered)
  · rw [savedLinks_withPC]
    exact savedLinks_memoryFrame p image a ir s t same entry _ _ (fun _ h => h) related.savedLinks
  · intro j hj
    obtain ⟨hi, value⟩ := related.savedHost j hj
    have slot := host j hj
    exact ⟨slotSame_initialized s t _ slot hi, slot.1.trans (by simpa only [withPC_entry, entry] using value)⟩
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun e => e.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun e => e.machine.x 29) entry.symm),
      fun r lo hi => ((reserved.2.2 r lo hi).trans (related.reserved.2.2 r lo hi)).trans
        (congrArg (fun e => e.machine.v r) entry.symm)⟩

#print axioms dataRel_public_effect
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
