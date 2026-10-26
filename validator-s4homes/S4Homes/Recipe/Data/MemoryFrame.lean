import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.CellWrite

/-!
[observed] Syntax port of `S4Homes/R3/Data/MemoryFrame.lean` to the atomic recipe builder.

[observed] S3's live-slot frame proof, retaining suspended register spills.
-- @ref LLP 0002.003#118-s4-the-route — preserve the complete defined-only relation across temporary writes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem bindingRel_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (same : LiveSlotsSame image a ir s t)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = frame.function) (flag : Bool)
    (registers : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r)
    (related : BindingRel image a ir s frame layout flag) : BindingRel image a ir t frame layout flag := by
  intro binding hb
  obtain ⟨home, hm, name, ty, aliases, values⟩ := related binding hb
  have slot : SlotSame s t (homeAddress a layout home) :=
    same frame active layout member function home.offset (live_home layout home hm)
  have targetSame : SlotSame s t (resultTarget a s layout home) := by
    cases indirect : home.indirect with
    | false => simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false] using slot
    | true =>
      obtain ⟨_, caller, older, ancestor, ha, af, ah, hah, _, _, _, address, _⟩ := aliases indirect
      have ancestorActive : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
        List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir frame caller older, rfl⟩)
      have target := same caller.frame ancestorActive ancestor ha af ah.offset (live_home ancestor ah hah)
      simp only [resultTarget, indirect, ite_true]
      simp only [indirect, ite_true] at address
      rw [address]
      exact target
  have targetEq : resultTarget a t layout home = resultTarget a s layout home := by
    simp only [resultTarget, slot.1]
  refine ⟨home, hm, name, ty, ?_, ?_⟩
  · intro indirect
    obtain ⟨initialized, caller, older, ancestor, ha, af, ah, hah, direct, register, aty, address, owner⟩ := aliases indirect
    refine ⟨slotSame_initialized s t _ slot initialized, caller, older, ancestor, ha, af,
      ah, hah, direct, register, aty, ?_, owner⟩
    simpa only [slot.1] using address
  · intro value hv
    obtain ⟨typed, stored⟩ := values value hv
    refine ⟨typed, ?_⟩
    rw [← ty] at stored ⊢
    by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
    · simp only [allocated, ite_true] at stored ⊢
      cases register : home.register with
      | none => simp [register] at allocated
      | some r =>
        simp only [register, Option.getD_some] at stored ⊢
        exact (registers home hm r register).trans stored
    · simp only [allocated, Bool.false_eq_true, ite_false] at stored ⊢
      change SlotInitialized t (resultTarget a t layout home) ∧
        home.ty.read t.machine.mem (resultTarget a t layout home) = value ∧
        t.machine.mem.readLE (resultTarget a t layout home) 8 = valueBits value
      rw [targetEq]
      exact ⟨slotSame_initialized s t _ targetSame stored.1,
        (slotSame_read s t _ targetSame home.ty (home_scalar p candidate image static layout member home hm)).trans stored.2.1,
        targetSame.1.trans stored.2.2⟩

theorem dataRel_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (same : LiveSlotsSame image a ir s t) (entry : t.entry = s.entry)
    (placed : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem)
    (publicBytes : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr)
    (host : ∀ j, j < 10 → SlotSame s t (a.frames + BitVec.ofNat 64 (8*j)))
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    DataRel p image a ir t := by
  refine ⟨s.machine.pc, ?_⟩
  refine {
    entryContract := ?_
    rawEntry := ?_
    artifactEntry := ?_
    placed := placed
    extent := related.extent
    snapshot := ?_
    publicMemory := ?_
    publicInitialized := ?_
    current := ?_
    callers := ?_
    control := ?_
    completeControl := ?_
    suspendedControl := ?_
    frameShape := related.frameShape
    cellShape := related.cellShape
    suspendedRegisters := ?_
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := ?_ }
  · simpa only [withPC, entry] using related.entryContract
  · simpa only [withPC, entry] using related.rawEntry
  · simpa only [withPC, entry] using related.artifactEntry
  · simpa only [withPC, entry] using related.snapshot
  · intro region hr role addr inside
    exact ((publicBytes region hr role addr inside).1).trans (related.publicMemory region hr role addr inside)
  · intro region hr role addr inside
    exact ((publicBytes region hr role addr inside).2).trans (related.publicInitialized region hr role addr inside)
  · obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.current
    exact ⟨layout, hl, function,
      bindingRel_memoryFrame p candidate image static a ir s _ same ir.frame (by simp)
        layout hl function true (registers layout hl) bindings,
      descriptorRel_memoryFrame image a ir s _ same ir.frame (by simp) layout hl function descriptors⟩
  · intro caller member
    obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.callers caller member
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, member, rfl⟩)
    exact ⟨layout, hl, function,
      bindingRel_memoryFrame p candidate image static a ir s _ same caller.frame active
        layout hl function false (registers layout hl) bindings,
      descriptorRel_memoryFrame image a ir s _ same caller.frame active layout hl function descriptors⟩
  · simpa only [withPC] using related.control
  · simpa only [ControlContext.Current, withPC] using related.completeControl
  · exact suspended_memoryFrame p image a ir s _ same ir.frame (by simp) ir.callers
      (fun _ member => member) related.suspendedControl
  · intro caller hc layout hl function home hm registered
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, hc, rfl⟩)
    exact slotSame_initialized s t _
      (same caller.frame active layout hl function home.offset (live_home layout home hm))
      (related.suspendedRegisters caller hc layout hl function home hm registered)
  · rw [savedLinks_withPC]
    exact savedLinks_memoryFrame p image a ir s t same entry _ _ (fun _ member => member) related.savedLinks
  · intro j hj
    obtain ⟨initialized, value⟩ := related.savedHost j hj
    have slot := host j hj
    refine ⟨slotSame_initialized s t _ slot initialized, ?_⟩
    rw [show (withPC t s.machine.pc).entry = s.entry from entry]
    exact slot.1.trans value
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun r lo hi => ((reserved.2.2 r lo hi).trans (related.reserved.2.2 r lo hi)).trans
        (congrArg (fun x => x.machine.v r) entry.symm)⟩
  · exact (stack.trans related.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)

#print axioms dataRel_memoryFrame
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
