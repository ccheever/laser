import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Spill

/-!
[observed] Port of S3's spill-frame transport with defined-only homes. Suspended
register initialization is retained by the preserved suspended home slots.
-- @ref LLP 0002.003#118-s4-the-route — preserve suspended callers during spill-all.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1
open Simulation.Frames
open Simulation.Frames.CallEntry (descriptorRel_slots savedLinks_slots suspended_slots)
set_option backward.isDefEq.respectTransparency false

theorem bindingRel_spillFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (active : Bool)
    (own : ∀ home ∈ layout.homes, home.register = none ∨ active = false →
      SlotSame s t (homeAddress a layout home))
    (ancestors : ∀ ancestor ∈ image.allocation.frames, ∀ home ∈ ancestor.homes,
      home.register = none → SlotSame s t (homeAddress a ancestor home))
    (registers : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r)
    (related : BindingRel image a ir s frame layout active) : BindingRel image a ir t frame layout active := by
  intro binding hb
  obtain ⟨home, hm, name, ty, aliases, values⟩ := related binding hb
  cases register : home.register with
  | none =>
    have slot := own home hm (Or.inl register)
    let target := if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8 else homeAddress a layout home
    have targetSame : SlotSame s t target := by
      unfold target
      split
      · rename_i indirect
        obtain ⟨_, caller, older, ancestor, ha, af, ah, hah, _, ar, _, address, _⟩ := aliases indirect
        simp only [indirect, ite_true] at address
        rw [address]
        exact ancestors ancestor ha ah hah ar
      · exact slot
    refine ⟨home, hm, name, ty, ?_, ?_⟩
    · intro indirect
      obtain ⟨initialized, caller, older, ancestor, ha, af, ah, hah, direct, ar, aty, address, owner⟩ := aliases indirect
      exact ⟨slotSame_initialized s t _ slot initialized, caller, older, ancestor, ha, af,
        ah, hah, direct, ar, aty, by simpa only [slot.1] using address, owner⟩
    · intro value hv
      obtain ⟨typed, stored⟩ := values value hv
      refine ⟨typed, ?_⟩
      simp only [register, Option.isSome_none, Bool.and_false, Bool.false_and,
        Bool.false_eq_true, ite_false] at stored ⊢
      change SlotInitialized t (if home.indirect then t.machine.mem.readLE _ 8 else _) ∧ _
      rw [slot.1]
      exact ⟨slotSame_initialized s t target targetSame stored.1,
        (slotSame_read s t target targetSame binding.decl.ty
          (by rw [← ty]; exact home_scalar p candidate image static layout member home hm)).trans stored.2.1,
        targetSame.1.trans stored.2.2⟩
  | some r =>
    have direct := (allocated_register_bounds p image.allocation static.allocation layout member home hm r register).2
    refine ⟨home, hm, name, ty, ?_, ?_⟩
    · simp only [direct, Bool.false_eq_true, false_implies, implies_true]
    · intro value hv
      obtain ⟨typed, stored⟩ := values value hv
      refine ⟨typed, ?_⟩
      cases flag : active with
      | true =>
        simpa only [flag, register, direct, Option.isSome_some, Option.getD_some,
          Bool.not_false, Bool.and_self, ite_true, registers home hm r register] using stored
      | false =>
        have slot := own home hm (Or.inr flag)
        simp only [flag, register, direct, Bool.false_and, Bool.false_eq_true, ite_false] at stored ⊢
        exact ⟨slotSame_initialized s t _ slot stored.1,
          (slotSame_read s t _ slot binding.decl.ty
            (by rw [← ty]; exact home_scalar p candidate image static layout member home hm)).trans stored.2.1,
          slot.1.trans stored.2.2⟩
theorem placed_of_public_agreement (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (bytes : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr) : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem := by
  apply Word.placed_of_memory_frame image.words a.imageBase s.machine.mem t.machine.mem related.placed
  intro j hj k hk
  apply bytes ⟨"$image", .constant, a.imageBase, a.imageBytes, 4, false⟩
  · simp [entryRegions]
  · change BufferRole.constant ≠ BufferRole.frames
    decide
  · change a.imageBase.toNat ≤ (a.imageBase + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 k).toNat ∧
      (a.imageBase + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 k).toNat < a.imageBase.toNat + a.imageBytes
    have noWrap := related.artifactEntry.noWrap
    have extent := related.extent
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat a.imageBase (4*j+k) (by omega)]
    omega
theorem dataRel_spillFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (homes : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes,
      home.register = none ∨ layout.function ≠ ir.frame.function → SlotSame s t (homeAddress a layout home))
    (descriptors : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.descriptors,
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.baseOffset)) ∧
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.lengthOffset)))
    (links : ∀ layout ∈ image.allocation.frames,
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)))
    (entry : t.entry = s.entry)
    (publicBytes : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr)
    (host : ∀ j, j < 10 → SlotSame s t (a.frames + BitVec.ofNat 64 (8*j)))
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    DataRel p image a ir t := by
  refine ⟨s.machine.pc, {
    entryContract := by simpa only [withPC, entry] using related.entryContract
    rawEntry := by simpa only [withPC, entry] using related.rawEntry
    artifactEntry := by simpa only [withPC, entry] using related.artifactEntry
    placed := placed_of_public_agreement p image a ir s t related
      (fun region member role addr inside => (publicBytes region member role addr inside).1)
    extent := related.extent
    snapshot := by simpa only [withPC, entry] using related.snapshot
    publicMemory := fun region member role addr inside =>
      ((publicBytes region member role addr inside).1).trans (related.publicMemory region member role addr inside)
    publicInitialized := fun region member role addr inside =>
      ((publicBytes region member role addr inside).2).trans (related.publicInitialized region member role addr inside)
    current := ?_
    callers := ?_
    control := by simpa only [withPC] using related.control
    completeControl := by simpa only [ControlContext.Current, withPC] using related.completeControl
    suspendedControl := suspended_slots p image a s t links _ _ related.suspendedControl
    frameShape := related.frameShape
    cellShape := related.cellShape
    suspendedRegisters := by
      intro caller hc layout hl hf home hh reg
      have different : layout.function ≠ ir.frame.function := by
        rw [hf]
        exact Ne.symm ((List.pairwise_cons.mp related.activeDistinct).1 caller.frame.function
          (List.mem_map.mpr ⟨caller, hc, rfl⟩))
      exact slotSame_initialized s t _ (homes layout hl home hh (Or.inr different))
        (related.suspendedRegisters caller hc layout hl hf home hh reg)
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := (stack.trans related.stack).trans (congrArg (fun snapshot => snapshot.machine.sp) entry.symm) }⟩
  · obtain ⟨layout, member, function, bindings, descriptor⟩ := related.current
    refine ⟨layout, member, function, ?_, descriptorRel_slots a ir.frame layout s _ (descriptors layout member) descriptor⟩
    apply bindingRel_spillFrame p candidate image static a ir s _ ir.frame layout member true ?_
      (fun ancestor member home hm none => homes ancestor member home hm (Or.inl none))
      (registers layout member) bindings
    intro home hm allowed
    rcases allowed with none | impossible
    · exact homes layout member home hm (Or.inl none)
    · cases impossible
  · intro caller member
    obtain ⟨layout, lm, function, bindings, descriptor⟩ := related.callers caller member
    have different : layout.function ≠ ir.frame.function := by
      rw [function]
      exact Ne.symm ((List.pairwise_cons.mp related.activeDistinct).1 caller.frame.function
        (List.mem_map.mpr ⟨caller, member, rfl⟩))
    exact ⟨layout, lm, function, bindingRel_spillFrame p candidate image static a ir s _ caller.frame layout lm false
      (fun home hm _ => homes layout lm home hm (Or.inr different))
      (fun ancestor member home hm none => homes ancestor member home hm (Or.inl none))
      (registers layout lm) bindings, descriptorRel_slots a caller.frame layout s _ (descriptors layout lm) descriptor⟩
  · rw [savedLinks_withPC]
    exact savedLinks_slots p image a s t entry links _ _ related.savedLinks
  · intro j hj
    obtain ⟨initialized, value⟩ := related.savedHost j hj
    have same := host j hj
    exact ⟨slotSame_initialized s t _ same initialized,
      same.1.trans (by simpa only [withPC, entry] using value)⟩
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun snapshot => snapshot.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun snapshot => snapshot.machine.x 29) entry.symm),
      fun r low high => ((reserved.2.2 r low high).trans (related.reserved.2.2 r low high)).trans
        (congrArg (fun snapshot => snapshot.machine.v r) entry.symm)⟩

#print axioms dataRel_spillFrame
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
