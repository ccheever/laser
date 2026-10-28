import S6.ScanLine.CallerCalls

/-!
[inferred] A stopped suspended continuation can be replaced by its original
continuation along the complete local body prefix, with the same safety trace.
No caller-stack emptiness or source completion is assumed.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic arbitrary-caller witness transport.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {c t : Config}

def StoppedExit (base : List Caller) (t : Config) : Prop :=
  t.todo = [.stmt boundaryStop] ∧ t.callers.length+1 = (stoppedCallers base).length

theorem bottom_return_stop (scope : c.callers = stoppedCallers base)
    (returned : returnValues c values = .ok (.next t)) : StoppedExit base t := by
  obtain ⟨caller,older,stack,_,_,_,_,todo,callers⟩ :=
    Lower.FragmentV1.Simulation.Frames.returnValues_next c t values returned
  have stacks := scope.symm.trans stack
  cases base with
  | nil => simp [stoppedCallers] at stacks
  | cons first tail =>
    have equal : stoppedCaller first = caller ∧ stoppedCallers tail = older := by
      simpa only [stoppedCallers,List.map_cons,List.cons.injEq] using stacks
    obtain ⟨rfl,rfl⟩ := equal
    exact ⟨by simpa only [stoppedCaller] using todo,by simp [callers,stoppedCallers]⟩

theorem nested_return_scope (scope : c.callers = first::older)
    (returned : returnValues c values = .ok (.next t)) : t.callers = older := by
  obtain ⟨caller,tail,stack,_,_,_,_,_,after⟩ :=
    Lower.FragmentV1.Simulation.Frames.returnValues_next c t values returned
  have same := (List.cons.inj (stack.symm.trans scope)).2
  exact after.trans same

theorem step_callers (scope : c.callers = above ++ stoppedCallers base)
    (next : step p c = .next t) :
    (∃ afterPrefix, t.callers = afterPrefix ++ stoppedCallers base ∧
      step p {c with callers := above++base} = .next {t with callers := afterPrefix++base}) ∨ StoppedExit base t := by
  by_cases transfer : Lower.FragmentV1.Simulation.FrameTransfer c
  · cases Lower.FragmentV1.Simulation.Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest pending prepared =>
      have calls : t.callers = ⟨c.frame,rest,dst⟩::c.callers := by
        obtain ⟨fn,frame,state,arguments,_,_,_,same⟩ :=
          Lower.FragmentV1.Simulation.Frames.prepareCall_effect p _ t dst name args prepared
        exact congrArg Config.callers same
      have checks : c.callers.any (·.frame.function == name) = (above++base).any (·.frame.function == name) := by
        rw [scope]
        exact stopped_callers_checks
      exact Or.inl ⟨⟨c.frame,rest,dst⟩::above,by simpa only [scope,List.cons_append] using calls,
        by simpa only [List.cons_append] using call_step_callers pending prepared checks⟩
    | returned expressions values rest pending evaluated returned =>
      cases above with
      | nil => exact Or.inr (bottom_return_stop (c := {c with todo := rest}) scope returned)
      | cons first tail =>
        have headScope : c.callers = first::(tail++stoppedCallers base) := scope
        exact Or.inl ⟨tail,nested_return_scope (c := {c with todo := rest}) headScope returned,
          return_step_callers pending evaluated headScope returned⟩
    | implicit empty void returned =>
      cases above with
      | nil => exact Or.inr (bottom_return_stop scope returned)
      | cons first tail =>
        have headScope : c.callers = first::(tail++stoppedCallers base) := scope
        exact Or.inl ⟨tail,nested_return_scope headScope returned,
          implicit_step_callers empty void headScope returned⟩
  · obtain ⟨same,transported⟩ := ordinary_step_callers (callers := above++base) transfer next
    exact Or.inl ⟨above,same.trans scope,transported⟩

theorem stopped_exit_no_scope (stopped : StoppedExit base c) (path : Steps p count c t)
    (scope : t.callers = stoppedCallers base) : False := by
  cases count with
  | zero =>
    cases path
    have lengthEq := congrArg List.length scope
    have shorter := stopped.2
    omega
  | succ count => exact steps_no_halt path (boundary_stop stopped.1)

theorem steps_callers (path : Steps p count c t) (safe : AccessSafe p a count c)
    (scope : c.callers = above++stoppedCallers base) (lastScope : t.callers = stoppedCallers base) :
    Steps p count {c with callers := above++base} {t with callers := base} ∧
      AccessSafe p a count {c with callers := above++base} := by
  induction path generalizing above with
  | refl =>
    have lengthEq := congrArg List.length (scope.symm.trans lastScope)
    have empty : above.length = 0 := by simp only [List.length_append] at lengthEq; omega
    have same : above = [] := by cases above <;> simp_all
    subst above
    exact ⟨.refl _,trivial⟩
  | @cons before middle count end_ next suffix_ ih =>
    rcases step_callers scope next with ⟨afterPrefix,afterScope,transported⟩ | escaped
    · have safeParts : SafeTransition p a before.state middle.state ∧ AccessSafe p a count middle := by
        simpa only [AccessSafe,next] using safe
      obtain ⟨tailPath,tailSafe⟩ := ih safeParts.2 afterScope lastScope
      refine ⟨.cons transported tailPath,?_⟩
      simpa only [AccessSafe,transported] using And.intro safeParts.1 tailSafe
    · exact False.elim (stopped_exit_no_scope escaped suffix_ lastScope)

theorem checked_callers_transport
    (checked : Checked p a stmt {c with callers := stoppedCallers base} mode values t) :
    Checked p a stmt {c with callers := base} mode values {t with callers := base} := by
  obtain ⟨count,segment,safe,immutable⟩ := checked
  have scope : t.callers = stoppedCallers base := by cases segment <;> assumption
  obtain ⟨path,newSafe⟩ := steps_callers segment.path safe (above := []) rfl scope
  refine ⟨count,?_,newSafe,immutable⟩
  cases segment with
  | normal _ rest _ => exact .normal path rest rfl
  | returned _ pending _ evaluated => exact .returned path pending rfl evaluated
  | breakLoop _ pending _ => exact .breakLoop path pending rfl
  | continueLoop _ pending _ => exact .continueLoop path pending rfl

#print axioms checked_callers_transport
end S6.ScanLine
