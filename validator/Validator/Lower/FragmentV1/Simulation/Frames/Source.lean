import Validator.Lower.FragmentV1.Simulation.Contracts

/-!
[inferred] Invert only successful frame transfers. The witnesses retain the
actual source argument preparation and result assignment; no callee execution
or statement simulation is assumed.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — calls allocate fresh cells and returns restore the saved continuation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

inductive SourceTransfer (p : Program) (ir next : Config) : Prop where
  | call (destinations : List Name) (callee : Name) (args : List CallArg)
      (site : Site) (rest : List Task)
      (todo : ir.todo = .stmt (.call destinations callee args site) :: rest)
      (prepared : prepareCall p {ir with todo := rest} destinations callee args = .ok next)
  | returned (expressions : List Expr) (values : List Value) (rest : List Task)
      (todo : ir.todo = .stmt (.ret expressions) :: rest)
      (evaluated : evalList ir.frame ir.state expressions = .ok values)
      (returned : returnValues {ir with todo := rest} values = .ok (.next next))
  | implicit (todo : ir.todo = []) (void : ir.frame.results = [])
      (returned : returnValues ir [] = .ok (.next next))

theorem sourceTransfer (p : Program) (ir next : Config)
    (ht : FrameTransfer ir) (hs : step p ir = .next next) : SourceTransfer p ir next := by
  cases todo : ir.todo with
  | nil =>
    cases results : ir.frame.results with
    | cons ty tys => simp [step, perform, todo, results] at hs
    | nil =>
      cases callers : ir.callers with
      | nil => simp [step, perform, todo, results, callers, pure, Except.pure] at hs
      | cons caller rest =>
        cases returned : returnValues ir [] with
        | error message => simp [step, perform, todo, results, callers, returned] at hs
        | ok transition =>
          have he : transition = .next next := by
            simpa [step, perform, todo, results, callers, returned] using hs
          exact .implicit todo results (returned.trans (congrArg Except.ok he))
  | cons task rest =>
    cases task with
    | stmt statement =>
      cases statement <;> try {simp [FrameTransfer, todo] at ht}
      case call dst name args site =>
        cases prepared : prepareCall p {ir with todo := rest} dst name args with
        | error message => simp [step, perform, performStmt, todo, prepared, bind, Except.bind] at hs
        | ok callee =>
          have he : callee = next := by
            simpa [step, perform, performStmt, todo, prepared, bind, Except.bind, pure, Except.pure, Functor.map, Except.map] using hs
          exact .call dst name args site rest todo (prepared.trans (congrArg Except.ok he))
      case ret expressions =>
        cases evaluated : evalList ir.frame ir.state expressions with
        | error message => simp [step, perform, performStmt, todo, evaluated, bind, Except.bind] at hs
        | ok values =>
          cases returned : returnValues {ir with todo := rest} values with
          | error message => simp [step, perform, performStmt, todo, evaluated, returned, bind, Except.bind] at hs
          | ok transition =>
            have he : transition = .next next := by
              simpa [step, perform, performStmt, todo, evaluated, returned, bind, Except.bind, pure, Except.pure] using hs
            exact .returned expressions values rest todo evaluated
              (returned.trans (congrArg Except.ok he))
    | branch _ _ _ | loopHead _ _ _ _ _ | loopTest _ _ _ _ _ | loopBreak _ | loopNext _ _ _ _ _ =>
      simp [FrameTransfer, todo] at ht

theorem write_effect (frame : Frame) (s t : State) (name : Name) (value : Value)
    (h : frame.write s name value = .ok t) :
    ∃ binding, frame.binding name = .ok binding ∧
      binding ∈ frame.bindings ∧ binding.decl.name = name ∧
      binding.decl.ty.accepts value = true ∧ t = s.setCell binding.cell value := by
  cases hb : frame.binding name with
  | error message => simp [Frame.write, hb, bind, Except.bind] at h
  | ok binding =>
    cases typed : binding.decl.ty.accepts value with
    | false => simp [Frame.write, hb, typed, bind, Except.bind] at h
    | true =>
      have ht : t = s.setCell binding.cell value := by
        simpa [Frame.write, hb, typed, bind, Except.bind, pure, Except.pure] using h.symm
      have found : frame.bindings.find? (fun b => b.decl.name == name) = some binding := by
        cases hx : frame.bindings.find? (fun b => b.decl.name == name) with
        | none => simp [Frame.binding, hx, Option.toExcept] at hb
        | some b => simpa [Frame.binding, hx, Option.toExcept] using hb
      exact ⟨binding, rfl, List.mem_of_find?_eq_some found,
        by simpa using List.find?_some found, typed, ht⟩

theorem write_preserves (frame : Frame) (s t : State) (name : Name) (value : Value)
    (h : frame.write s name value = .ok t) :
    t.mem = s.mem ∧ t.initialized = s.initialized ∧
      t.accesses = s.accesses ∧ t.nextCell = s.nextCell := by
  obtain ⟨_, _, _, _, _, rfl⟩ := write_effect frame s t name value h
  exact ⟨rfl, rfl, rfl, rfl⟩

theorem assignValues_preserves (frame : Frame) (s t : State)
    (names : List Name) (values : List Value)
    (h : assignValues frame s names values = .ok t) :
    t.mem = s.mem ∧ t.initialized = s.initialized ∧
      t.accesses = s.accesses ∧ t.nextCell = s.nextCell := by
  induction names generalizing s values with
  | nil =>
    cases values with
    | nil => cases h; exact ⟨rfl, rfl, rfl, rfl⟩
    | cons value values => simp [assignValues] at h
  | cons name names ih =>
    cases values with
    | nil => simp [assignValues] at h
    | cons value values =>
      cases written : frame.write s name value with
      | error message => simp [assignValues, written, bind, Except.bind] at h
      | ok u =>
        have hu : assignValues frame u names values = .ok t := by
          simpa [assignValues, written, bind, Except.bind] using h
        have first := write_preserves frame s u name value written
        have last := ih u values hu
        exact ⟨last.1.trans first.1, last.2.1.trans first.2.1,
          last.2.2.1.trans first.2.2.1, last.2.2.2.trans first.2.2.2⟩

/-- Returning never replaces a saved caller frame or fabricates its tail. -/
theorem returnValues_next (ir next : Config) (values : List Value)
    (h : returnValues ir values = .ok (.next next)) :
    ∃ caller rest, ir.callers = caller :: rest ∧
      values.length = ir.frame.results.length ∧
      (ir.frame.results.zip values).all (fun (ty, v) => ty.accepts v) = true ∧
      assignValues caller.frame ir.state caller.destinations values = .ok next.state ∧
      next.frame = caller.frame ∧ next.todo = caller.rest ∧ next.callers = rest := by
  cases checked : (values.length != ir.frame.results.length ||
      !(ir.frame.results.zip values).all (fun (ty, v) => ty.accepts v)) with
  | true => simp [returnValues, checked, bind, Except.bind] at h
  | false =>
    have arity : values.length = ir.frame.results.length := by
      simpa using (Bool.or_eq_false_iff.mp checked).1
    have typed : (ir.frame.results.zip values).all (fun (ty, v) => ty.accepts v) = true := by
      simpa using (Bool.or_eq_false_iff.mp checked).2
    cases callers : ir.callers with
    | nil => simp [returnValues, checked, callers, pure, Except.pure] at h
    | cons caller rest =>
      cases assigned : assignValues caller.frame ir.state caller.destinations values with
      | error message => simp [returnValues, checked, callers, assigned, bind, Except.bind] at h
      | ok state =>
        have he : next = {state, frame := caller.frame, todo := caller.rest, callers := rest} := by
          simpa [returnValues, checked, callers, assigned, bind, Except.bind, pure, Except.pure,
            Functor.map, Except.map] using h.symm
        subst next
        exact ⟨caller, rest, rfl, arity, typed, assigned, rfl, rfl, rfl⟩

theorem returnValues_preserves (ir next : Config) (values : List Value)
    (h : returnValues ir values = .ok (.next next)) :
    next.state.mem = ir.state.mem ∧ next.state.initialized = ir.state.initialized ∧
      next.state.accesses = ir.state.accesses ∧ next.state.nextCell = ir.state.nextCell := by
  obtain ⟨caller, _, _, _, _, assigned, _⟩ := returnValues_next ir next values h
  exact assignValues_preserves caller.frame ir.state next.state caller.destinations values assigned

theorem root_return_not_next (ir : Config) (values : List Value) (next : Config)
    (callers : ir.callers = []) : returnValues ir values ≠ .ok (.next next) := by
  intro returned
  obtain ⟨_, _, hc, _⟩ := returnValues_next ir next values returned
  simp [callers] at hc

theorem assignValues_cells_outside (frame : Frame) (s t : State)
    (names : List Name) (values : List Value)
    (h : assignValues frame s names values = .ok t) (cell : Nat)
    (outside : ∀ b ∈ frame.bindings, b.decl.name ∈ names → cell ≠ b.cell) :
    t.cells cell = s.cells cell := by
  induction names generalizing s values with
  | nil =>
    cases values with
    | nil => cases h; rfl
    | cons value values => simp [assignValues] at h
  | cons name names ih =>
    cases values with
    | nil => simp [assignValues] at h
    | cons value values =>
      cases written : frame.write s name value with
      | error message => simp [assignValues, written, bind, Except.bind] at h
      | ok u =>
        obtain ⟨binding, _, hb, hn, _, hu⟩ := write_effect frame s u name value written
        have tail : assignValues frame u names values = .ok t := by
          simpa [assignValues, written, bind, Except.bind] using h
        rw [ih u values tail (fun b hb hn => outside b hb (by simp [hn]))]
        rw [hu]
        exact ite_eq_right (outside binding hb (by simp [hn]))

theorem assignValues_fresh (frame : Frame) (s t : State)
    (names : List Name) (values : List Value)
    (h : assignValues frame s names values = .ok t)
    (bound : ∀ b ∈ frame.bindings, b.cell < s.nextCell)
    (fresh : ∀ cell, s.nextCell ≤ cell → s.cells cell = none) :
    ∀ cell, t.nextCell ≤ cell → t.cells cell = none := by
  have counter := (assignValues_preserves frame s t names values h).2.2.2
  intro cell hc
  rw [counter] at hc
  rw [assignValues_cells_outside frame s t names values h cell
    (fun b hb _ => Nat.ne_of_gt (Nat.lt_of_lt_of_le (bound b hb) hc))]
  exact fresh cell hc

theorem returnValues_frameShape (p : Program) (ir next : Config) (values : List Value)
    (h : returnValues ir values = .ok (.next next))
    (shapes : ∀ caller ∈ ir.callers, ControlContext.FrameShape p caller.frame) :
    ControlContext.FrameShape p next.frame ∧
      ∀ caller ∈ next.callers, ControlContext.FrameShape p caller.frame := by
  obtain ⟨caller, rest, hc, _, _, _, hf, _, hr⟩ := returnValues_next ir next values h
  rw [hf, hr]
  exact ⟨shapes caller (hc ▸ List.mem_cons_self),
    fun older ho => shapes older (hc ▸ List.mem_cons_of_mem caller ho)⟩

theorem returnValues_activeDistinct (ir next : Config) (values : List Value)
    (h : returnValues ir values = .ok (.next next))
    (distinct : (ir.frame.function :: ir.callers.map (·.frame.function)).Pairwise Ne) :
    (next.frame.function :: next.callers.map (·.frame.function)).Pairwise Ne := by
  obtain ⟨caller, rest, hc, _, _, _, hf, _, hr⟩ := returnValues_next ir next values h
  rw [hf, hr]
  simpa [hc] using distinct.tail

theorem returnValues_cellShape (p : Program) (ir next : Config) (values : List Value)
    (h : returnValues ir values = .ok (.next next))
    (shape : ControlContext.CellShape p ir) : ControlContext.CellShape p next := by
  obtain ⟨caller, rest, hc, _, _, assigned, hf, _, hr⟩ := returnValues_next ir next values h
  have counter := (assignValues_preserves caller.frame ir.state next.state
    caller.destinations values assigned).2.2.2
  rcases shape with ⟨bounds, fresh, owners⟩
  refine ⟨?_, ?_, ?_⟩
  · intro frame member binding hb
    rw [counter]
    apply bounds frame _ binding hb
    simpa [hf, hr, hc] using List.mem_cons_of_mem ir.frame member
  · exact assignValues_fresh caller.frame ir.state next.state caller.destinations values assigned
      (fun b hb => bounds caller.frame (by simp [hc]) b hb) fresh
  · simpa [hf, hr, hc, List.flatMap_cons, List.map_append] using
      (List.nodup_append.mp (show
        ((ControlContext.ownedBindings p ir.frame).map (·.cell) ++
          ((ir.callers.map (·.frame)).flatMap (ControlContext.ownedBindings p)).map (·.cell)).Nodup
        from by simpa using owners)).2.1

#print axioms sourceTransfer
#print axioms returnValues_next
#print axioms returnValues_preserves
#print axioms returnValues_cellShape

end Validator.Lower.FragmentV1.Simulation.Frames
