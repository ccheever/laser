import Validator.Lower.FragmentV1.Simulation.Frames.ResultSafety
import Validator.Lower.FragmentV1.Simulation.Frames.Pop

/-!
[inferred] The caller relation supplies a writable destination and canonical
high bytes even when the copied result is the first value of that source cell.
Forwarded destinations use the same ancestor home as the source alias.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — copy results through canonical direct or ancestor slots.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem olderCallers_mem (ir : Config) (frame : Frame) (caller : Caller)
    (member : caller ∈ olderCallers ir frame) : caller ∈ ir.callers := by
  unfold olderCallers at member
  split at member
  · exact member
  · exact (List.dropWhile_sublist _).subset (List.mem_of_mem_drop member)

def resultTarget (a : EntryInput) (s : FragmentV1Machine.State) (layout : FunctionFrame) (home : Home) : Addr :=
  if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8 else homeAddress a layout home

theorem binding_home_storage (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (frame : Frame)
    (active : frame ∈ ir.frame :: ir.callers.map (·.frame)) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (flag : Bool) (bindings : BindingRel image a ir s frame layout flag)
    (binding : Binding) (hb : binding ∈ frame.bindings) :
    ∃ home ∈ layout.homes, home.name = binding.decl.name ∧ home.ty = binding.decl.ty ∧
      SlotInitialized s (homeAddress a layout home) ∧
      AccessAllowed s ⟨false, resultTarget a s layout home, 8⟩ ∧
      (home.indirect = true ∨ home.register = none →
        s.machine.mem.readLE (resultTarget a s layout home) 8 =
          valueBits (home.ty.read s.machine.mem (resultTarget a s layout home))) := by
  obtain ⟨home, hm, name, ty, aliases, _⟩ := bindings binding hb
  have storage := related.homeStorage frame active layout member function home hm
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [related.snapshot.2]
    exact privateFrameRegion_mem p a
  refine ⟨home, hm, name, ty, storage.1, ?_, ?_⟩
  · cases indirect : home.indirect with
    | false =>
      simp only [resultTarget, indirect, Bool.false_eq_true, ite_false]
      change AccessAllowed s ⟨false, homeAddress a layout home, 8⟩
      exact slot_access p a s (layout.offset + home.offset) false related.frameBase region
        related.artifactEntry.frameNoWrap
        (allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm))
        (by simp)
    | true =>
      obtain ⟨_, caller, older, ancestor, ha, _, ah, hah, _, _, _, address, _⟩ := aliases indirect
      simp only [resultTarget, indirect, ite_true] at address ⊢
      rw [address]
      exact slot_access p a s (ancestor.offset + ah.offset) false related.frameBase region
        related.artifactEntry.frameNoWrap
        (allocation_slot_bound p image.allocation static.allocation ancestor ha ah.offset (home_is_slot ancestor ah hah))
        (by simp)
  · intro stored
    cases indirect : home.indirect with
    | false =>
      have register : home.register = none := stored.resolve_left (by simp [indirect])
      simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false] using storage.2 indirect register
    | true =>
      obtain ⟨_, caller, older, ancestor, ha, function, ah, hah, direct, register, ty, address, _⟩ := aliases indirect
      have ancestorActive : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
        List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir frame caller older, rfl⟩)
      have canonical := (related.homeStorage caller.frame ancestorActive ancestor ha function ah hah).2 direct register
      simp only [resultTarget, indirect, ite_true]
      simp only [indirect, ite_true] at address
      rw [address, ← ty]
      exact canonical

theorem copyResult_linear (result : Nat) (layout : FunctionFrame) (home : Home) :
    linear (copyResult result layout home) = true := by
  unfold copyResult
  rw [linear_append, compactMemoryAt_linear, Bool.true_and]
  unfold compactWriteHome
  split
  · simp [linear_append, compactMemoryAt_linear]
  · cases home.register with
    | none => exact compactMemoryAt_linear _ _ _ _ _
    | some r => rfl

/-- This is an encoded segment, not a postulated write-home transition. The
canonical destination premise is supplied by binding_home_storage above. -/
theorem encoded_copyResult (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (frame : Frame)
    (active : frame ∈ ir.frame :: ir.callers.map (·.frame)) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (home : Home) (hm : home ∈ layout.homes) (result : Nat) (value : Value)
    (scalar : home.ty ≠ .lane128) (typed : home.ty.accepts value = true)
    (bound : result + 8 ≤ p.entry.frameBytes)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 result))
    (valueAt : s.machine.mem.readLE (a.frames + BitVec.ofNat 64 result) 8 = valueBits value)
    (writable : home.indirect = true → AccessAllowed s
      ⟨false, s.machine.mem.readLE (homeAddress a layout home) 8, 8⟩)
    (canonical : home.indirect = true ∨ home.register = none →
      s.machine.mem.readLE (resultTarget a s layout home) 8 =
        valueBits (home.ty.read s.machine.mem (resultTarget a s layout home)))
    (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ copyResult result layout home ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    ∃ t, Word.Segment image s t ∧
      (home.indirect = false → ∀ r, home.register = some r → t.machine.x r = valueBits value) ∧
      (home.indirect = true ∨ home.register = none →
        t.machine.mem.readLE (resultTarget a s layout home) 8 = valueBits value) := by
  refine ⟨Word.execute (copyResult result layout home) s,
    ⟨_, rfl, ?_, ?_⟩, ?_, ?_⟩
  · apply located_linear_append image s before _ after (copyResult_linear result layout home) instructions
    simpa only [related.snapshot.1] using pc
  · apply copyResult_safe p a s result layout home related.frameBase ?_ related.artifactEntry.frameNoWrap bound
      (allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm))
      initialized (related.homeStorage frame active layout member function home hm).1 scalar writable
    rw [related.snapshot.2]
    exact privateFrameRegion_mem p a
  · intro direct r register
    rw [Word.execute_machine]
    exact ((copyResult_register s.machine result layout home r direct register).1).trans
      (by simpa only [related.frameBase] using valueAt)
  · intro stored
    rw [Word.execute_machine]
    cases indirect : home.indirect with
    | true =>
      simpa only [resultTarget, indirect, ite_true, related.frameBase, homeAddress] using
        copyResult_indirect_canonical s.machine result layout home value indirect scalar typed
          (by simpa only [related.frameBase] using valueAt)
          (by simpa only [resultTarget, indirect, ite_true, related.frameBase, homeAddress] using canonical stored)
    | false =>
      have register : home.register = none := stored.resolve_left (by simp [indirect])
      simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false, related.frameBase, homeAddress] using
        copyResult_frame_canonical s.machine result layout home value indirect register scalar typed
          (by simpa only [related.frameBase] using valueAt)
          (by simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false, related.frameBase, homeAddress] using canonical stored)

#print axioms binding_home_storage
#print axioms encoded_copyResult

end Validator.Lower.FragmentV1.Simulation.Frames
