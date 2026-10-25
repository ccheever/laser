import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Showcase.FragmentV1Rules.AllocateSteps
import Validator.Showcase.FragmentV1Rules.Distinct

/-!
[inferred] Fresh allocation and source-entry projections, independent of the
encoded prologue. Successful source entry supplies these facts; no initialized
private bytes or runtime source invariant is assumed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the source half of raw ingress.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem allocation_maps (k : Nat) (items : List (Local × Nat)) (bindings : List Binding) :
    ((items.foldl (Hoare.allocBindingStep k) bindings).map (·.decl) =
      bindings.map (·.decl) ++ items.map (·.1)) ∧
    ((items.foldl (Hoare.allocBindingStep k) bindings).map (·.cell) =
      bindings.map (·.cell) ++ items.map (fun item => k+item.2)) := by
  induction items generalizing bindings with
  | nil => simp
  | cons item rest ih =>
    obtain ⟨hd, hc⟩ := ih (Hoare.allocBindingStep k bindings item)
    constructor
    · exact hd.trans (by simp [Hoare.allocBindingStep, List.map_append, List.append_assoc])
    · exact hc.trans (by simp [Hoare.allocBindingStep, List.map_append, List.append_assoc])

theorem allocateFrame_shape (fn : Function) (s : State) (frame : Frame) (t : State)
    (h : allocateFrame fn s = .ok (frame,t)) :
    frame.function = fn.name ∧ frame.bindings.map (·.decl) = fn.locals ∧
    frame.results = fn.results ∧ frame.buffers = [] ∧
    frame.bindings.map (·.cell) = List.range' s.nextCell fn.locals.length ∧
    t = {s with nextCell := s.nextCell+fn.locals.length} := by
  have guards : distinct (fn.locals.map (·.name)) = true ∧
      fn.locals.all (·.ty.valid) = true ∧ fn.results.all Ty.valid = true := by
    cases hn : distinct (fn.locals.map (·.name)) <;>
      cases hl : fn.locals.all (·.ty.valid) <;> cases hr : fn.results.all Ty.valid
    all_goals simp_all [allocateFrame, bind, Except.bind, pure, Except.pure]
  rw [Hoare.allocateFrame_checked fn s guards.1 guards.2.1 guards.2.2] at h
  have he := Except.ok.inj h
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj he
  have hm := allocation_maps s.nextCell fn.locals.zipIdx []
  constructor
  · rfl
  constructor
  · simpa using hm.1
  refine ⟨rfl, rfl, ?_, rfl⟩
  have cells : fn.locals.zipIdx.map (fun item => s.nextCell+item.2) =
      List.range' s.nextCell fn.locals.length := by
    have hc := congrArg (List.map (s.nextCell+·)) (List.zipIdx_map_snd 0 fn.locals)
    simpa only [List.map_map, Function.comp_def, List.map_add_range', Nat.add_zero] using hc
  simpa [cells] using hm.2

theorem write_preserves_bytes (frame : Frame) (s t : State) (name : Name) (value : Value)
    (h : frame.write s name value = .ok t) :
    t.nextCell = s.nextCell ∧ t.mem = s.mem ∧ t.initialized = s.initialized ∧
    t.accesses = s.accesses ∧
    (∀ cell, (∀ binding ∈ frame.bindings, binding.cell ≠ cell) → t.cells cell = s.cells cell) := by
  unfold Frame.write at h
  cases hb : frame.binding name with
  | error message => simp [hb, bind, Except.bind] at h
  | ok binding =>
    simp only [hb, bind, Except.bind] at h
    split at h
    · simp only [pure, Except.pure, Except.ok.injEq] at h
      subst t
      refine ⟨rfl, rfl, rfl, rfl, ?_⟩
      intro cell hc
      simp [State.setCell, Ne.symm (hc binding (Hoare.binding_member hb))]
    · contradiction

theorem input_writes_preserve_bytes (frame : Frame) (inputs : List (Name × Value)) (s t : State)
    (h : inputs.foldlM (fun state input => frame.write state input.1 input.2) s = .ok t) :
    t.nextCell = s.nextCell ∧ t.mem = s.mem ∧ t.initialized = s.initialized ∧
    t.accesses = s.accesses ∧
    (∀ cell, (∀ binding ∈ frame.bindings, binding.cell ≠ cell) → t.cells cell = s.cells cell) := by
  induction inputs generalizing s with
  | nil =>
    have he : s = t := by simpa [pure, Except.pure] using h
    subst t
    exact ⟨rfl, rfl, rfl, rfl, fun _ _ => rfl⟩
  | cons input inputs ih =>
    cases hw : frame.write s input.1 input.2 with
    | error message => simp [hw, bind, Except.bind] at h
    | ok next =>
      have hn : inputs.foldlM (fun state input => frame.write state input.1 input.2) next = .ok t := by
        simpa [hw, bind, Except.bind] using h
      have first := write_preserves_bytes frame s next input.1 input.2 hw
      have rest := ih next hn
      exact ⟨rest.1.trans first.1, rest.2.1.trans first.2.1,
        rest.2.2.1.trans first.2.2.1, rest.2.2.2.1.trans first.2.2.2.1,
        fun cell hc => (rest.2.2.2.2 cell hc).trans (first.2.2.2.2 cell hc)⟩

private theorem returned_after (action : Except ε α) (value result : β)
    (h : (do let _ ← action; pure value) = .ok result) : result = value := by
  cases action <;> simp_all [bind, Except.bind, pure, Except.pure]

theorem start_shape (p : Program) (name : Name) (inputs : List (Name × Value))
    (buffers : List Buffer) (mem : Mem) (initialized : Addr → Bool) (ir : Config)
    (h : start p name inputs buffers mem initialized = .ok ir) :
    ∃ fn, p.function name = .ok fn ∧ ir.frame.function = fn.name ∧
      ir.frame.bindings.map (·.decl) = fn.locals ∧ ir.frame.results = fn.results ∧
      ir.frame.buffers = buffers ∧ ir.todo = [.stmt fn.body] ∧ ir.callers = [] ∧
      ir.frame.bindings.map (·.cell) = List.range fn.locals.length ∧
      ir.state.nextCell = fn.locals.length ∧ ir.state.mem = mem ∧
      ir.state.initialized = initialized ∧ ir.state.accesses = [] ∧
      (∀ cell, fn.locals.length ≤ cell → ir.state.cells cell = none) := by
  cases hf : p.function name with
  | error message => simp [start, hf, bind, Except.bind] at h
  | ok fn =>
    simp only [start, hf, bind, Except.bind] at h
    split at h
    · contradiction
    · cases ha : allocateFrame fn {mem,initialized} with
      | error message => simp only [ha] at h; contradiction
      | ok pair =>
        rcases pair with ⟨frame,state⟩
        simp only [ha] at h
        cases hs : inputs.foldlM (fun s input => Frame.write {frame with buffers} s input.1 input.2) state with
        | error message => simp only [hs] at h; contradiction
        | ok next =>
          simp only [hs] at h
          have he := returned_after _ _ _ h
          subst ir
          obtain ⟨hn, hd, hr, _, hc, rfl⟩ := allocateFrame_shape fn _ frame state ha
          have hw := input_writes_preserve_bytes {frame with buffers} inputs _ next hs
          refine ⟨fn, rfl, hn, hd, hr, rfl, rfl, rfl, ?_, ?_, hw.2.1, hw.2.2.1, hw.2.2.2.1, ?_⟩
          · simpa only [← List.range_eq_range'] using hc
          · simpa using hw.1
          · intro cell hcell
            apply hw.2.2.2.2 cell
            intro binding hb heq
            have hm : binding.cell ∈ List.range fn.locals.length := by
              rw [List.range_eq_range', ← hc]
              exact List.mem_map.mpr ⟨binding,hb,rfl⟩
            have := List.mem_range.mp hm
            omega

theorem entryStart_shape (p : Program) (a : EntryInput) (mem : Mem) (ir : Config)
    (h : entryStart p a mem = .ok ir) :
    ∃ fn, p.function p.entry.function = .ok fn ∧ ir.frame.function = fn.name ∧
      ir.frame.bindings.map (·.decl) = fn.locals ∧ ir.frame.results = fn.results ∧
      ir.frame.buffers = entryBuffers p a ∧ ir.todo = [.stmt fn.body] ∧ ir.callers = [] ∧
      ir.frame.bindings.map (·.cell) = List.range fn.locals.length ∧
      ir.state.nextCell = fn.locals.length ∧ ir.state.mem = mem ∧
      ir.state.initialized = entryInitialized p a ∧ ir.state.accesses = [] ∧
      (∀ cell, fn.locals.length ≤ cell → ir.state.cells cell = none) := by
  cases hv : p.validate with
  | error message => simp [entryStart, startChecked, hv, bind, Except.bind] at h
  | ok result =>
    cases result
    simp only [entryStart, startChecked, hv, bind, Except.bind] at h
    exact start_shape p p.entry.function _ _ mem _ ir h

theorem entryStart_cellShape (p : Program) (a : EntryInput) (mem : Mem) (ir : Config)
    (h : entryStart p a mem = .ok ir) : ControlContext.CellShape p ir := by
  obtain ⟨fn, _, _, _, _, _, _, hcall, hc, hn, _, _, _, hfresh⟩ :=
    entryStart_shape p a mem ir h
  have hd : (ir.frame.bindings.map (·.cell)).Nodup := by rw [hc]; exact List.nodup_range
  simp only [ControlContext.CellShape, hcall, List.map_nil, List.mem_singleton, forall_eq, List.flatMap_cons, List.flatMap_nil, List.append_nil]
  refine ⟨?_, ?_, ?_⟩
  · intro binding hb
    rw [hn]
    have hm : binding.cell ∈ List.range fn.locals.length := by
      rw [← hc]
      exact List.mem_map.mpr ⟨binding, hb, rfl⟩
    exact List.mem_range.mp hm
  · simpa only [hn] using hfresh
  · unfold ControlContext.ownedBindings
    split
    · simp
    · exact hd.sublist (List.filter_sublist.map Binding.cell)

theorem function_name (p : Program) (name : Name) (fn : Function)
    (h : p.function name = .ok fn) : fn.name = name := by
  unfold Program.function at h
  cases hf : p.functions.find? (·.name == name) with
  | none => simp [hf, Option.toExcept] at h
  | some actual =>
    have he : actual = fn := by simpa [hf, Option.toExcept] using h
    subst actual
    have hn := @List.find?_some Function (fun x => x.name == name) fn p.functions hf
    exact of_decide_eq_true hn

theorem start_distinct_buffers (p : Program) (name : Name) (inputs : List (Name × Value))
    (buffers : List Buffer) (mem : Mem) (initialized : Addr → Bool) (ir : Config)
    (h : start p name inputs buffers mem initialized = .ok ir) :
    (buffers.map (·.name)).Nodup := by
  cases hf : p.function name with
  | error message => simp [start, hf, bind, Except.bind] at h
  | ok fn =>
    simp only [start, hf, bind, Except.bind] at h
    split at h
    · contradiction
    · apply Hoare.distinct_nodup
      cases hb : distinct (buffers.map (·.name)) <;> simp_all

theorem entryStart_distinct_buffers (p : Program) (a : EntryInput) (mem : Mem) (ir : Config)
    (h : entryStart p a mem = .ok ir) : ((entryBuffers p a).map (·.name)).Nodup := by
  cases hv : p.validate with
  | error message => simp [entryStart, startChecked, hv, bind, Except.bind] at h
  | ok result =>
    cases result
    simp only [entryStart, startChecked, hv, bind, Except.bind] at h
    exact start_distinct_buffers p p.entry.function _ _ mem _ ir h

theorem entryStart_frameShape (p : Program) (a : EntryInput) (mem : Mem) (ir : Config)
    (hs : EntryShape p) (h : entryStart p a mem = .ok ir) :
    ControlContext.FrameShape p ir.frame := by
  obtain ⟨fn, hf, hn, hd, hr, hb, _, _, hc, _⟩ := entryStart_shape p a mem ir h
  have hname := function_name p p.entry.function fn hf
  have hfunction : p.function ir.frame.function = .ok fn := by rw [hn, hname]; exact hf
  have hparams := hs
  simp only [EntryShape, hf] at hparams
  refine ⟨fn, hfunction, hd, hr, ?_, ?_, ?_, ?_⟩
  · rw [hc]
    exact List.nodup_range
  · rw [hb]
    exact entryStart_distinct_buffers p a mem ir h
  · intro spec hm
    simp only [hparams.1, List.mem_cons, List.not_mem_nil, or_false,
      reduceCtorEq, Param.buffer.injEq, or_false, false_or] at hm
    rcases hm with rfl | rfl | rfl | rfl | rfl
    all_goals simp [hb, entryBuffers]
  · intro buffer hm role
    rw [hb] at hm
    simp only [entryBuffers, List.mem_append, List.mem_cons, List.not_mem_nil, or_false] at hm
    rcases hm with (rfl | rfl | rfl | rfl | rfl | rfl) | hm
    all_goals try { cases role }
    · rfl
    · obtain ⟨region, _, rfl⟩ := List.mem_map.mp hm
      cases role

#print axioms entryStart_cellShape
#print axioms entryStart_frameShape

#print axioms allocateFrame_shape
#print axioms entryStart_shape
end Validator.Lower.FragmentV1.Simulation.Boundary
