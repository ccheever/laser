import Validator.Lower.FragmentV1.Simulation.Frames.Setup

/-!
[inferred] A void return changes no source or machine memory. Reloading the
saved caller's registers makes its inactive binding relation active again.
Older aliases retain exactly the same permitted ancestor list after the pop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — restore caller registers without changing ancestor aliases.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

def resumed (ir : Config) (caller : Caller) (rest : List Caller) : Config :=
  ⟨ir.state, caller.frame, caller.rest, rest⟩

theorem returnValues_void (ir next : Config)
    (h : returnValues ir [] = .ok (.next next)) :
    ∃ caller rest, ir.callers = caller :: rest ∧ caller.destinations = [] ∧
      next = resumed ir caller rest := by
  obtain ⟨caller, rest, hc, _, _, assigned, hf, ht, hr⟩ := returnValues_next ir next [] h
  cases names : caller.destinations with
  | cons name names => simp [assignValues, names] at assigned
  | nil =>
    have state : next.state = ir.state := by simpa [assignValues, names, pure, Except.pure] using assigned.symm
    refine ⟨caller, rest, hc, names, ?_⟩
    cases next
    simp_all [resumed]

theorem olderCallers_pop (ir : Config) (caller : Caller) (rest : List Caller)
    (hc : ir.callers = caller :: rest)
    (distinct : (ir.frame.function :: ir.callers.map (·.frame.function)).Pairwise Ne)
    (frame : Frame) (hm : frame ∈ caller.frame :: rest.map (·.frame)) :
    olderCallers ir frame = olderCallers (resumed ir caller rest) frame := by
  have names : frame.function ∈ (caller :: rest).map (·.frame.function) := by
    have mapped : frame.function ∈ (caller.frame :: rest.map (·.frame)).map (·.function) :=
      List.mem_map.mpr ⟨frame, hm, rfl⟩
    simpa [List.map_map, Function.comp_def] using mapped
  have neCurrent : frame.function ≠ ir.frame.function := by
    exact Ne.symm ((List.pairwise_cons.mp distinct).1 frame.function (hc ▸ names))
  by_cases he : frame.function = caller.frame.function
  · have ne : caller.frame.function ≠ ir.frame.function := he ▸ neCurrent
    simp [olderCallers, resumed, hc, ne, he]
  · simp [olderCallers, resumed, hc, neCurrent, he, Ne.symm he]

theorem bindingRel_memory_congr (image : Image) (a : EntryInput) (ir next : Config)
    (s t : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame)
    (state : next.state = ir.state) (memory : t.machine.mem = s.machine.mem)
    (initialized : t.initialized = s.initialized)
    (older : olderCallers next frame = olderCallers ir frame)
    (h : BindingRel image a ir s frame layout false) :
    BindingRel image a next t frame layout false := by
  simpa [BindingRel, state, memory, initialized, older, SlotInitialized] using h

theorem bindingRel_reactivate (image : Image) (a : EntryInput) (ir next : Config)
    (s t : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame)
    (state : next.state = ir.state) (memory : t.machine.mem = s.machine.mem)
    (initialized : t.initialized = s.initialized)
    (older : olderCallers next frame = olderCallers ir frame)
    (reload : ∀ home ∈ layout.homes, ∀ r, home.register = some r →
      t.machine.x r = s.machine.mem.readLE (homeAddress a layout home) 8)
    (h : BindingRel image a ir s frame layout false) :
    BindingRel image a next t frame layout true := by
  intro binding hb
  obtain ⟨home, hh, hn, hty, halias, hvalue⟩ := h binding hb
  refine ⟨home, hh, hn, hty, ?_, ?_⟩
  · simpa only [memory, initialized, older, SlotInitialized] using halias
  · intro value hv
    rw [state] at hv
    obtain ⟨typed, stored⟩ := hvalue value hv
    simp only [Bool.false_and, Bool.false_eq_true, ite_false] at stored
    refine ⟨typed, ?_⟩
    cases indirect : home.indirect with
    | true => simpa [memory, initialized, SlotInitialized, indirect] using stored
    | false =>
      cases register : home.register with
      | none => simpa [memory, initialized, SlotInitialized, indirect, register] using stored
      | some r =>
        have bits : s.machine.mem.readLE (homeAddress a layout home) 8 = valueBits value := by
          simpa [indirect] using stored.2.2
        simpa [indirect, register] using (reload home hh r register).trans bits

theorem savedLinks_memory_congr (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State) (frames : List Frame) (callers : List Caller)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (entry : t.entry = s.entry) :
    SavedLinkRel p image a t frames callers ↔ SavedLinkRel p image a s frames callers := by
  induction frames generalizing callers with
  | nil => cases callers <;> rfl
  | cons frame frames ih =>
    cases callers with
    | nil => cases frames <;> simp [SavedLinkRel, SlotInitialized, memory, initialized, entry]
    | cons caller callers =>
      simp only [SavedLinkRel, SlotInitialized, memory, initialized, ih]

/-- This invariant lemma is independent of how egress and reloads are located.
The execution proof must supply the actual reload values and target control. -/
theorem stateRel_pop_void (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s t : FragmentV1Machine.State) (caller : Caller) (rest : List Caller)
    (h : StateRel p image a ir s) (hc : ir.callers = caller :: rest)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (entry : t.entry = s.entry)
    (registers : ∀ layout ∈ image.allocation.frames, layout.function = caller.frame.function →
      ∀ home ∈ layout.homes, ∀ r, home.register = some r →
        t.machine.x r = s.machine.mem.readLE (homeAddress a layout home) 8)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r)
    (control : ControlContext.Current p image a (resumed ir caller rest) t) :
    StateRel p image a (resumed ir caller rest) t := by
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
    homeStorage := ?_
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
  · exact ⟨h.frameShape.2 caller member, fun older ho => h.frameShape.2 older (by simpa only [hc, List.mem_cons, resumed] using Or.inr ho)⟩
  · rcases h.cellShape with ⟨bounds, fresh, owners⟩
    refine ⟨fun frame hf b hb => bounds frame (frames frame hf) b hb, fresh, ?_⟩
    simpa [resumed, hc, List.flatMap_cons, List.map_append] using
      (List.nodup_append.mp (show
        ((ControlContext.ownedBindings p ir.frame).map (·.cell) ++
          ((ir.callers.map (·.frame)).flatMap (ControlContext.ownedBindings p)).map (·.cell)).Nodup
        from by simpa using owners)).2.1
  · intro frame hf layout hl he
    simpa only [HomeStorage, memory, initialized, SlotInitialized] using
      h.homeStorage frame (frames frame hf) layout hl he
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

#print axioms olderCallers_pop
#print axioms bindingRel_reactivate
#print axioms stateRel_pop_void

end Validator.Lower.FragmentV1.Simulation.Frames
