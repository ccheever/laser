import Validator.Lower.FragmentV1.Simulation.Frames.MemoryFrame
import Validator.Lower.FragmentV1.Simulation.Frames.MetadataMemory
import Validator.Lower.FragmentV1.Simulation.Frames.ReloadExecution

/-!
[inferred] Spilling a live register may replace that register's old home
bytes. Active register bindings need only their registers; inactive bindings
and all ancestor alias targets still require their full canonical slots.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve caller relations while filling spill homes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1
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

theorem descriptorRel_slots (a : EntryInput) (frame : Frame) (layout : FunctionFrame)
    (s t : FragmentV1Machine.State)
    (same : ∀ home ∈ layout.descriptors,
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.baseOffset)) ∧
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.lengthOffset)))
    (related : DescriptorRel a frame layout s) : DescriptorRel a frame layout t := by
  intro buffer hb role known
  obtain ⟨home, hm, name, baseValue, lengthValue, baseInitialized, lengthInitialized⟩ := related buffer hb role known
  have slots := same home hm
  have base : SlotSame s t ((a.frames + BitVec.ofNat 64 layout.offset) + BitVec.ofNat 64 home.baseOffset) := by
    simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using slots.1
  have length : SlotSame s t ((a.frames + BitVec.ofNat 64 layout.offset) + BitVec.ofNat 64 home.lengthOffset) := by
    simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using slots.2
  exact ⟨home, hm, name, base.1.trans baseValue, length.1.trans lengthValue,
    slotSame_initialized s t _ base baseInitialized, slotSame_initialized s t _ length lengthInitialized⟩

theorem savedLinks_slots (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State) (entry : t.entry = s.entry)
    (same : ∀ layout ∈ image.allocation.frames,
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)))
    (frames : List Frame) (callers : List Caller)
    (related : SavedLinkRel p image a s frames callers) : SavedLinkRel p image a t frames callers := by
  induction frames generalizing callers with
  | nil => cases callers <;> cases related
  | cons frame frames ih =>
    cases callers with
    | nil =>
      cases frames with
      | nil =>
        obtain ⟨root, layout, hl, function, initialized, value⟩ := related
        have slot := same layout hl
        exact ⟨root, layout, hl, function, slotSame_initialized s t _ slot initialized,
          slot.1.trans (by simpa only [entry] using value)⟩
      | cons next rest => cases related
    | cons caller rest =>
      cases frames
      all_goals
        obtain ⟨head, tail⟩ := related
        obtain ⟨layout, hl, function, initialized, site, hs, callerName, calleeName, continuation, value⟩ := head
        have slot := same layout hl
        exact ⟨⟨layout, hl, function, slotSame_initialized s t _ slot initialized,
          site, hs, callerName, calleeName, continuation, slot.1.trans value⟩, ih rest tail⟩

theorem suspended_slots (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State)
    (same : ∀ layout ∈ image.allocation.frames,
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)))
    (callee : Name) (callers : List Caller)
    (related : ControlContext.Suspended p image a s.machine.mem s.initialized callee callers) :
    ControlContext.Suspended p image a t.machine.mem t.initialized callee callers := by
  induction callers generalizing callee with
  | nil => trivial
  | cons caller rest ih =>
    obtain ⟨fn, lookup, source, hs, destinations, args, location, call, dest, tail, site, older⟩ := related
    obtain ⟨boundary, hb, callerName, calleeName, path, continuation,
      layout, hl, function, initialized, value⟩ := site
    have slot := same layout hl
    exact ⟨fn, lookup, source, hs, destinations, args, location, call, dest, tail,
      ⟨boundary, hb, callerName, calleeName, path, continuation, layout, hl, function,
        slotSame_initialized s t _ slot initialized, slot.1.trans value⟩, ih caller.frame.function older⟩

#print axioms bindingRel_spillFrame
#print axioms savedLinks_slots
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
