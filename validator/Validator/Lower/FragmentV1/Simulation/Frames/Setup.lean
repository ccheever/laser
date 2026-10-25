import Validator.Lower.FragmentV1.Simulation.Frames.Source

/-!
[inferred] Source call setup preserves public storage and modifies only the
fresh callee's cells. These facts justify using caller expressions while the
encoded prefix fills the callee's static slots.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — argument snapshots precede later borrows.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem allocateFrame_effect (fn : Function) (s : State) (frame : Frame) (t : State)
    (h : allocateFrame fn s = .ok (frame, t)) :
    frame.function = fn.name ∧ frame.results = fn.results ∧ frame.buffers = [] ∧
      t = {s with nextCell := s.nextCell + fn.locals.length} := by
  simp only [allocateFrame, bind, Except.bind, pure, Except.pure] at h
  split at h <;> split at h <;> simp_all
  rcases h with ⟨rfl, rfl⟩
  exact ⟨rfl, rfl, rfl⟩

theorem prepareArg_preserves (caller : Frame) (before after : Prepared)
    (param : Param) (arg : CallArg)
    (h : prepareArg caller before param arg = .ok after) :
    after.state.mem = before.state.mem ∧ after.state.initialized = before.state.initialized ∧
      after.state.accesses = before.state.accesses ∧ after.state.nextCell = before.state.nextCell ∧
      after.callee.function = before.callee.function ∧ after.callee.results = before.callee.results := by
  cases param <;> cases arg <;>
    simp only [prepareArg] at h
  all_goals try contradiction
  case value.value dst expr =>
    cases read : reads caller expr with
    | error message => simp [read, bind, Except.bind] at h
    | ok roots =>
      simp only [read, bind, Except.bind] at h
      split at h
      · contradiction
      · split at h
        · contradiction
        · cases evaluated : Showcase.FragmentV1.eval caller before.state expr with
          | error message => simp [evaluated] at h
          | ok value =>
            simp only [evaluated] at h
            cases written : before.callee.write before.state dst value with
            | error message => simp [written] at h
            | ok state =>
              have same : after = {before with state, supplied := dst :: before.supplied} := by
                simpa [written, bind, Except.bind, pure, Except.pure] using h.symm
              subst after
              have stateEffect := write_preserves before.callee before.state state dst value written
              exact ⟨stateEffect.1, stateEffect.2.1, stateEffect.2.2.1, stateEffect.2.2.2, rfl, rfl⟩
  case inout.inout dsts names =>
    cases sources : rootBindings caller names with
    | error message => simp [sources, bind, Except.bind] at h
    | ok srcs =>
      simp only [sources, bind, Except.bind] at h
      cases targets : rootBindings before.callee dsts with
      | error message => simp [targets] at h
      | ok targets =>
        simp only [targets] at h
        split at h
        · contradiction
        · cases first : srcs.head?.toExcept "empty inout" with
          | error message => simp [first] at h
          | ok first =>
            simp only [first] at h
            split at h
            · contradiction
            · split at h
              · contradiction
              · split at h
                · contradiction
                · cases h
                  exact ⟨rfl, rfl, rfl, rfl, rfl, rfl⟩
  case buffer.buffer spec name =>
    cases buffer : caller.buffer name with
    | error message => simp [buffer, bind, Except.bind] at h
    | ok buffer =>
      simp only [buffer, bind, Except.bind] at h
      split at h
      · contradiction
      · split at h
        · contradiction
        · split at h
          · contradiction
          · cases h
            exact ⟨rfl, rfl, rfl, rfl, rfl, rfl⟩

theorem prepareArgs_preserves (caller : Frame) (before after : Prepared)
    (params : List Param) (args : List CallArg)
    (h : prepareArgs caller before params args = .ok after) :
    after.state.mem = before.state.mem ∧ after.state.initialized = before.state.initialized ∧
      after.state.accesses = before.state.accesses ∧ after.state.nextCell = before.state.nextCell ∧
      after.callee.function = before.callee.function ∧ after.callee.results = before.callee.results := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; exact ⟨rfl, rfl, rfl, rfl, rfl, rfl⟩
    | cons arg args => simp [prepareArgs] at h
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at h
    | cons arg args =>
      cases prepared : prepareArg caller before param arg with
      | error message => simp [prepareArgs, prepared, bind, Except.bind] at h
      | ok middle =>
        have tail : prepareArgs caller middle params args = .ok after := by
          simpa [prepareArgs, prepared, bind, Except.bind] using h
        have first := prepareArg_preserves caller before middle param arg prepared
        have last := ih middle args tail
        exact ⟨last.1.trans first.1, last.2.1.trans first.2.1,
          last.2.2.1.trans first.2.2.1, last.2.2.2.1.trans first.2.2.2.1,
          last.2.2.2.2.1.trans first.2.2.2.2.1, last.2.2.2.2.2.trans first.2.2.2.2.2⟩

/-- Inversion retains both allocation and the entire left-to-right preparation. -/
theorem prepareCall_effect (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next) :
    ∃ fn frame state prepared,
      p.function callee = .ok fn ∧ allocateFrame fn ir.state = .ok (frame, state) ∧
      prepareArgs ir.frame {callee := frame, state} fn.params args = .ok prepared ∧
      next = ⟨prepared.state,
        {prepared.callee with buffers :=
          prepared.callee.buffers ++ ir.frame.buffers.filter (·.role == .constant)},
        [.stmt fn.body], ⟨ir.frame, ir.todo, destinations⟩ :: ir.callers⟩ := by
  unfold prepareCall at h
  split at h
  · contradiction
  · cases lookup : p.function callee with
    | error message => simp [lookup, bind, Except.bind] at h
    | ok fn =>
      simp only [lookup, bind, Except.bind] at h
      split at h
      · contradiction
      · cases targets : destinations.mapM ir.frame.binding with
        | error message => simp [targets] at h
        | ok targets =>
          simp only [targets] at h
          split at h
          · contradiction
          · cases allocated : allocateFrame fn ir.state with
            | error message => simp [allocated] at h
            | ok pair =>
              rcases pair with ⟨frame, state⟩
              simp only [allocated] at h
              cases preparation : prepareArgs ir.frame {callee := frame, state} fn.params args with
              | error message => simp [preparation] at h
              | ok prepared =>
                simp only [preparation] at h
                split at h
                · contradiction
                · exact ⟨fn, frame, state, prepared, rfl, allocated, preparation,
                    by simpa [pure, Except.pure] using h.symm⟩

theorem prepareCall_preserves (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next) :
    next.state.mem = ir.state.mem ∧ next.state.initialized = ir.state.initialized ∧
      next.state.accesses = ir.state.accesses ∧
      ∃ fn, p.function callee = .ok fn ∧
        next.state.nextCell = ir.state.nextCell + fn.locals.length ∧
        next.frame.function = fn.name ∧ next.frame.results = fn.results ∧
        next.todo = [.stmt fn.body] ∧
        next.callers = ⟨ir.frame, ir.todo, destinations⟩ :: ir.callers := by
  obtain ⟨fn, frame, state, prepared, lookup, allocated, arguments, rfl⟩ :=
    prepareCall_effect p ir next destinations callee args h
  obtain ⟨hf, hr, _, rfl⟩ := allocateFrame_effect fn ir.state frame state allocated
  have effect := prepareArgs_preserves ir.frame _ prepared fn.params args arguments
  exact ⟨effect.1, effect.2.1, effect.2.2.1, fn, lookup, effect.2.2.2.1,
    effect.2.2.2.2.1.trans hf, effect.2.2.2.2.2.trans hr, rfl, rfl⟩

#print axioms prepareCall_effect
#print axioms prepareCall_preserves

end Validator.Lower.FragmentV1.Simulation.Frames
