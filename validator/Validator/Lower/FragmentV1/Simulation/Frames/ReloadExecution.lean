import Validator.Lower.FragmentV1.Simulation.Frames.Arguments
import Validator.Lower.FragmentV1.Simulation.Frames.Pop
import Validator.Lower.FragmentV1.Simulation.Frames.ReadOnly

/-!
[inferred] Execute the actual compact reload list and reactivate a suspended
caller. The remaining control premise concerns the certificate's destination
node; no source-statement execution or callee summary is assumed.
-- @ref LLP 0002.003#34-producers — connect the spill-all reload recipe to the frame relation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem allocated_register_bounds (p : Program) (candidate : AllocationCandidate)
    (valid : AllocationValid p candidate) (layout : FunctionFrame) (member : layout ∈ candidate.frames)
    (home : Home) (hm : home ∈ layout.homes) (r : Fin 31) (hr : home.register = some r) :
    (9 ≤ r.val ∧ r.val ≤ 15 ∨ 19 ≤ r.val ∧ r.val ≤ 28) ∧ home.indirect = false :=
  (valid.2.2.1 layout member).2.2.2.2.2.2.2.2.1 home hm r hr

theorem registerCode_safe (p : Program) (a : EntryInput) (layout : FunctionFrame)
    (homes : List Home) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = a.frames) (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (bound : ∀ home ∈ homes, layout.offset + home.offset + 8 ≤ p.entry.frameBytes)
    (nonbase : ∀ home ∈ homes, home.register ≠ some 6)
    (initialized : ∀ home ∈ homes, SlotInitialized s (homeAddress a layout home)) :
    Word.Safe (registerCode layout true homes) s := by
  induction homes generalizing s with
  | nil => trivial
  | cons home homes ih =>
    rw [registerCode_cons]
    cases register : home.register with
    | none =>
      simpa only [List.nil_append] using ih s base region
        (fun h hh => bound h (by simp [hh]))
        (fun h hh => nonbase h (by simp [hh]))
        (fun h hh => initialized h (by simp [hh]))
    | some r =>
      apply (Word.safe_append _ _ s).mpr
      refine ⟨compactSlot_safe p a s r _ true base region noWrap (bound home (by simp))
        (fun _ => initialized home (by simp)), ?_⟩
      apply ih (Word.execute (compactMemoryAt true .x r 6 (layout.offset + home.offset)) s)
      · rw [Word.execute_machine]
        have ne : (6 : Fin 31) ≠ r := by
          intro eq
          exact nonbase home (by simp) (eq ▸ register)
        exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide) ne (by decide)).trans base
      · simpa only [Word.execute_entry] using region
      · exact fun h hh => bound h (by simp [hh])
      · exact fun h hh => nonbase h (by simp [hh])
      · intro h hh
        simpa only [SlotInitialized, execute_no_stores _ _ (compactLoad_no_stores r 6 _)] using
          initialized h (by simp [hh])

theorem reload_safe_of_dataRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (frame : Frame)
    (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = frame.function) :
    Word.Safe (registerCode layout true layout.homes) s := by
  obtain ⟨pc, related⟩ := data
  refine registerCode_safe p a layout layout.homes s related.frameBase ?_
    related.artifactEntry.frameNoWrap ?_ ?_ ?_
  · have regions : s.entry.regions = entryRegions p a := related.snapshot.2
    rw [regions]
    exact privateFrameRegion_mem p a
  · intro home hm
    exact allocation_slot_bound p image.allocation static.allocation layout member home.offset
      (home_is_slot layout home hm)
  · intro home hm hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation layout member home hm 6 hr).1
    change (9 ≤ 6 ∧ 6 ≤ 15 ∨ 19 ≤ 6 ∧ 6 ≤ 28) at bounds
    omega
  · intro home hm
    exact (related.homeStorage frame active layout member function home hm).1

/-- A real encoded reload segment, with every recovered register tied to its
saved full slot. This can be used independently of a return's control proof. -/
theorem encoded_reload (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (frame : Frame)
    (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = frame.function)
    (located : Word.Located image (registerCode layout true layout.homes) s) :
    ∃ t, t = Word.execute (registerCode layout true layout.homes) s ∧
      Word.Segment image s t ∧ t.machine.mem = s.machine.mem ∧
      t.initialized = s.initialized ∧ t.entry = s.entry ∧
      (∀ home ∈ layout.homes, ∀ r, home.register = some r →
        t.machine.x r = s.machine.mem.readLE (homeAddress a layout home) 8) ∧
      t.machine.x 6 = s.machine.x 6 ∧ t.machine.sp = s.machine.sp ∧
      t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r := by
  obtain ⟨pc, related⟩ := data
  let code := registerCode layout true layout.homes
  have preserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨Word.execute code s, rfl, ⟨code, rfl, located,
    reload_safe_of_dataRel p candidate image static a ir s ⟨pc, related⟩ frame active layout member function⟩,
    ?_, registerCode_initialized layout layout.homes s, Word.execute_entry code s,
    ?_, preserved.2.1, preserved.1, preserved.2.2⟩
  · rw [Word.execute_machine]
    exact registerCode_mem layout layout.homes s.machine
  · intro home hm r hr
    rw [Word.execute_machine]
    have scratch : r ≠ (17 : Fin 31) := by
      have bounds := (allocated_register_bounds p image.allocation static.allocation layout member home hm r hr).1
      intro same
      subst r
      change (9 ≤ 17 ∧ 17 ≤ 15 ∨ 19 ≤ 17 ∧ 17 ≤ 28) at bounds
      omega
    have nonbase : ∀ h ∈ layout.homes, h.register ≠ some 6 := by
      intro h hh register
      have bounds := (allocated_register_bounds p image.allocation static.allocation layout member h hh 6 register).1
      change (9 ≤ 6 ∧ 6 ≤ 15 ∨ 19 ≤ 6 ∧ 6 ≤ 28) at bounds
      omega
    have distinct := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.2.2
    have base : s.machine.x 6 = a.frames := related.frameBase
    simpa only [homeAddress, base] using
      registerCode_value layout layout.homes s.machine home hm r hr scratch nonbase distinct

theorem encoded_reload_pop_void (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (caller : Caller) (rest : List Caller)
    (callers : ir.callers = caller :: rest) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (function : layout.function = caller.frame.function)
    (located : Word.Located image (registerCode layout true layout.homes) s)
    (control : ControlContext.Current p image a (resumed ir caller rest)
      (Word.execute (registerCode layout true layout.homes) s)) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a (resumed ir caller rest) t := by
  obtain ⟨t, same, segment, memory, initialized, entry, registers, base, stack, reserved⟩ :=
    encoded_reload p candidate image static a ir s (dataRel_of_stateRel p image a ir s related) caller.frame
      (by simp [callers]) layout member function located
  refine ⟨t, segment, stateRel_pop_void p image a ir s t caller rest related callers
    memory initialized entry ?_ base stack reserved ?_⟩
  · intro other ho hf
    have sameLayout := layout_unique p candidate image static other layout ho member (hf.trans function.symm)
    subst other
    exact registers
  · simpa only [same] using control

#print axioms encoded_reload
#print axioms encoded_reload_pop_void

end Validator.Lower.FragmentV1.Simulation.Frames
