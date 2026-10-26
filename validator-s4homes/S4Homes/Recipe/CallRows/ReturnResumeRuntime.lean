import S4Homes.Recipe.CallRows.Contracts
import S4Homes.R3.ReadOnly
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.Egress
import Validator.Lower.FragmentV1.Simulation.Frames.ReloadExecution

/-!
[observed] Port of S3 saved-link egress, caller pop and register reload transported to
S4's defined-only relation. Reload safety uses suspendedRegisters precisely
for homes with an allocated register; untouched non-register homes need no
initialization. Every relation constructor retains that invariant.
-- @ref LLP 0002.003#118-s4-the-route — resume without unconditional home storage.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Machine Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option backward.isDefEq.respectTransparency false

theorem layout_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (left right : FunctionFrame)
    (hl : left ∈ image.allocation.frames) (hr : right ∈ image.allocation.frames)
    (same : left.function = right.function) : left = right := by
  apply key_injective (·.function) image.allocation.frames _ left right hl hr same
  rw [static.allocation.1]
  exact valid_function_names p static.valid

/-- This invariant lemma is independent of how egress and reloads are located.
The execution proof must supply the actual reload values and target control. -/
theorem stateRel_pop_void (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s t : FragmentV1Machine.State) (caller : Caller) (rest : List Caller)
    (h : S4Homes.StateRel p image a ir s) (hc : ir.callers = caller :: rest)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (entry : t.entry = s.entry)
    (registers : ∀ layout ∈ image.allocation.frames, layout.function = caller.frame.function →
      ∀ home ∈ layout.homes, ∀ r, home.register = some r →
        t.machine.x r = s.machine.mem.readLE (homeAddress a layout home) 8)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r)
    (control : ControlContext.Current p image a (resumed ir caller rest) t) :
    S4Homes.StateRel p image a (resumed ir caller rest) t := by
  have member : caller ∈ ir.callers := by simp [hc]
  have frames : ∀ frame ∈ caller.frame :: rest.map (·.frame),
      frame ∈ ir.frame :: ir.callers.map (·.frame) := by
    intro frame hf
    simp only [hc, List.map_cons, List.mem_cons] at hf ⊢
    exact Or.inr hf
  obtain ⟨layout, hl, hf, binding, descriptor⟩ := h.callers caller member
  refine {
    entryContract := ?_
    rawEntry := ?_
    artifactEntry := ?_
    placed := ?_
    extent := h.extent
    snapshot := ?_
    publicMemory := ?_
    publicInitialized := ?_
    current := ?_
    callers := ?_
    control := control.head p image a _ t
    completeControl := control
    suspendedControl := ?_
    frameShape := ?_
    cellShape := ?_
    suspendedRegisters := ?_
    activeDistinct := ?_
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := ?_
    frameBase := base.trans h.frameBase
    stack := ?_ }
  · simpa only [entry] using h.entryContract
  · simpa only [entry] using h.rawEntry
  · simpa only [entry] using h.artifactEntry
  · simpa only [memory] using h.placed
  · simpa only [entry] using h.snapshot
  · simpa only [resumed, memory] using h.publicMemory
  · simpa only [resumed, initialized] using h.publicInitialized
  · refine ⟨layout, hl, hf, bindingRel_reactivate image a ir _ s t caller.frame layout
        rfl memory initialized ?_ (registers layout hl hf) binding, ?_⟩
    · exact (olderCallers_pop ir caller rest hc h.activeDistinct caller.frame (by simp)).symm
    · simpa only [DescriptorRel, resumed, memory, initialized, SlotInitialized] using descriptor
  · intro older ho
    change older ∈ rest at ho
    obtain ⟨layout, hl, hf, binding, descriptor⟩ := h.callers older (by simp [hc, ho])
    refine ⟨layout, hl, hf, bindingRel_memory_congr image a ir _ s t older.frame layout
      rfl memory initialized ?_ binding, ?_⟩
    · exact (olderCallers_pop ir caller rest hc h.activeDistinct older.frame
        (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨older, ho, rfl⟩))).symm
    · simpa only [DescriptorRel, resumed, memory, initialized, SlotInitialized] using descriptor
  · have suspended := h.suspendedControl
    rw [hc] at suspended
    obtain ⟨_, _, _, _, _, _, _, _, _, _, tail⟩ := suspended
    simpa only [resumed, memory, initialized] using tail.2
  · intro older ho layout hl he home hh registered
    have oldMember : older ∈ ir.callers := by
      change older ∈ rest at ho
      simp [hc, ho]
    simpa only [SlotInitialized, initialized] using
      h.suspendedRegisters older oldMember layout hl he home hh registered
  · exact ⟨h.frameShape.2 caller member, fun older ho => h.frameShape.2 older (by simpa only [hc, List.mem_cons, resumed] using Or.inr ho)⟩
  · rcases h.cellShape with ⟨bounds, fresh, owners⟩
    refine ⟨fun frame hf b hb => bounds frame (frames frame hf) b hb, fresh, ?_⟩
    simpa [resumed, hc, List.flatMap_cons, List.map_append] using
      (List.nodup_append.mp (show
        ((ControlContext.ownedBindings p ir.frame).map (·.cell) ++
          ((ir.callers.map (·.frame)).flatMap (ControlContext.ownedBindings p)).map (·.cell)).Nodup
        from by simpa using owners)).2.1
  · simpa [resumed, hc] using h.activeDistinct.tail
  · have links := h.savedLinks
    rw [hc] at links
    exact (savedLinks_memory_congr p image a s t _ _ memory initialized entry).mpr links.2
  · simpa only [memory, initialized, entry, SlotInitialized] using h.savedHost
  · exact ⟨(reserved.1.trans h.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans h.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun r hl hu => ((reserved.2.2 r hl hu).trans (h.reserved.2.2 r hl hu)).trans
        (congrArg (fun x => x.machine.v r) entry.symm)⟩
  · intro frame hf buffer hb constant
    exact h.constants frame (frames frame hf) buffer hb constant
  · exact (stack.trans h.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)


theorem encoded_nestedReturn_data (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)))
    (target : Addr) (value : s.machine.mem.readLE
      (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) 8 = target)
    (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ R3.nestedReturn layout ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    Word.Segment image s (Word.execute (R3.nestedReturn layout) s) ∧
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
  refine ⟨⟨_, rfl, located, ?_⟩, ?_, ?_, memory, init⟩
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

/-- The site comes from the full suspended recipeCall, including its path and
destinations; the weaker saved-link projection alone would lose those facts. -/
theorem ready_saved_return (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (ready : R3.ReturnReady p image a ir next s) :
    ∃ values layout before after caller rest fn source destinations args location site,
      R3.DataRel p image a ir s ∧
      returnValues ir values = .ok (.next next) ∧
      ir.callers = caller :: rest ∧
      p.function caller.frame.function = .ok fn ∧
      source ∈ ControlContext.function fn ∧
      source.source = .statement (.call destinations ir.frame.function args location) ∧
      caller.destinations = destinations ∧ caller.rest.map ControlContext.point = source.tail ∧
      site ∈ image.calls ∧ site.caller = caller.frame.function ∧ site.callee = ir.frame.function ∧
      site.path = source.path ∧ site.continuation = source.tail.headD .endFunction ∧
      layout ∈ image.allocation.frames ∧ layout.function = ir.frame.function ∧
      R3.ResultSlots a layout values s ∧
      image.intentions = before ++ R3.nestedReturn layout ++ after ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) ∧
      SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) ∧
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) 8 =
        a.imageBase + BitVec.ofNat 64 site.returnByte := by
  obtain ⟨values, layout, before, after, data, returned, member, function, slots, code, pc⟩ := ready
  obtain ⟨caller, rest, callers, _⟩ := returnValues_next ir next values returned
  obtain ⟨ghost, related⟩ := data
  have suspended := related.suspendedControl
  rw [callers] at suspended
  obtain ⟨fn, lookup, source, sourceMember, destinations, args, location,
    recipeCall, destinationsEq, tailEq, saved, _⟩ := suspended
  obtain ⟨site, siteMember, siteCaller, siteCallee, path, continuation,
    savedLayout, savedMember, savedFunction, initialized, value⟩ := saved
  have same := layout_unique p candidate image static savedLayout layout savedMember member
    (savedFunction.trans function.symm)
  subst savedLayout
  exact ⟨values, layout, before, after, caller, rest, fn, source, destinations, args, location,
    site, ⟨ghost, related⟩, returned, callers, lookup, sourceMember, recipeCall, destinationsEq, tailEq,
    siteMember, siteCaller, siteCallee, path, continuation, member, function, slots, code, pc,
    initialized, value⟩


theorem registerCode_safe (p : Program) (a : EntryInput) (layout : FunctionFrame)
    (homes : List Home) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = a.frames) (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (bound : ∀ home ∈ homes, layout.offset + home.offset + 8 ≤ p.entry.frameBytes)
    (nonbase : ∀ home ∈ homes, home.register ≠ some 6)
    (initialized : ∀ home ∈ homes, home.register.isSome = true → SlotInitialized s (homeAddress a layout home)) :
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
        (fun _ => initialized home (by simp) (by simp [register])), ?_⟩
      apply ih (Word.execute (compactMemoryAt true .x r 6 (layout.offset + home.offset)) s)
      · rw [Word.execute_machine]
        have ne : (6 : Fin 31) ≠ r := by
          intro eq
          exact nonbase home (by simp) (eq ▸ register)
        exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide) ne (by decide)).trans base
      · simpa only [Word.execute_entry] using region
      · exact fun h hh => bound h (by simp [hh])
      · exact fun h hh => nonbase h (by simp [hh])
      · intro h hh registered
        simpa only [SlotInitialized, execute_no_stores _ _ (compactLoad_no_stores r 6 _)] using
          initialized h (by simp [hh]) registered

theorem reload_safe_of_dataRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (caller : Caller)
    (active : caller ∈ ir.callers)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = caller.frame.function) :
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
  · intro home hm registered
    exact related.suspendedRegisters caller active layout member function home hm registered

/-- A real encoded reload segment, with every recovered register tied to its
saved full slot. This can be used independently of a return's control proof. -/
theorem encoded_reload (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (caller : Caller)
    (active : caller ∈ ir.callers)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = caller.frame.function)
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
    reload_safe_of_dataRel p candidate image static a ir s ⟨pc, related⟩ caller active layout member function⟩,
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


#print axioms stateRel_pop_void
#print axioms encoded_nestedReturn_data
#print axioms ready_saved_return
#print axioms encoded_reload
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
