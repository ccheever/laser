import S4Shape.Callee.SourceHead
import S4Shape.Callee.LocalBound

-- @ref LLP 0002.003#118-s4-the-route — carry original-frame syntax through suspended callers and fresh nested activations.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 2000000

structure SourceTracked (fn : Function) (entry c : Config) : Prop where
  current : c.frame = entry.frame →
    ∃ active, c.todo = active ++ entry.todo ∧ SourceActive fn active
  suspended : ∀ caller ∈ c.callers, caller.frame = entry.frame →
    ∃ active, caller.rest = active ++ entry.todo ∧ SourceActive fn active

theorem active_head (shape : task :: rest = active ++ tail) (nonempty : active ≠ []) :
    ∃ localRest, active = task :: localRest ∧ rest = localRest ++ tail := by
  cases active with
  | nil => exact False.elim (nonempty rfl)
  | cons head localRest =>
    obtain ⟨rfl,restEq⟩ := List.cons.inj shape
    exact ⟨localRest,rfl,restEq⟩

theorem SourceTracked.returned (tracked : SourceTracked fn entry c)
    (returned : returnValues {c with todo := rest} values = .ok (.next t)) :
    SourceTracked fn entry t := by
  obtain ⟨caller,older,scope,_,_,_,frameEq,todoEq,callersEq⟩ :=
    Frames.returnValues_next _ t values returned
  refine ⟨?_,?_⟩
  · intro frame
    obtain ⟨active,shape,support⟩ := tracked.suspended caller (by rw [scope]; simp)
      (frameEq.symm.trans frame)
    exact ⟨active,todoEq.trans shape,support⟩
  · intro suspended member same
    apply tracked.suspended suspended _ same
    rw [scope]
    rw [callersEq] at member
    exact List.mem_cons_of_mem _ member

theorem SourceTracked.next (tracked : SourceTracked fn entry c)
    (cert : ordinarySyntaxSupported fn mutable = true)
    (old : OldActivation p entry.frame entry.state.nextCell)
    (bound : entry.state.nextCell ≤ c.state.nextCell)
    (next : step p c = .next t) : SourceTracked fn entry t := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,callee,_,_,_,_,_,callersEq⟩ :=
        Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      refine ⟨?_,?_⟩
      · intro same
        exact False.elim (old.not_prepared (c := {c with todo := rest}) bound prepared same)
      · intro caller member same
        rw [callersEq] at member
        rcases List.mem_cons.mp member with rfl | member
        · obtain ⟨active,shape,support⟩ := tracked.current same
          obtain ⟨localRest,rfl,restEq⟩ := active_head (todo.symm.trans shape)
            (endsReturn_nonempty support.returns)
          exact ⟨localRest,restEq,support.pop rfl⟩
        · exact tracked.suspended caller member same
    | returned es values rest todo evaluated returned => exact tracked.returned returned
    | implicit todo void returned => exact tracked.returned returned
  · obtain ⟨frameEq,callersEq,_⟩ := Statements.preserves_frame transfer next
    refine ⟨?_,?_⟩
    · intro same
      obtain ⟨active,todo,support⟩ := tracked.current (frameEq.symm.trans same)
      cases active with
      | nil => exact False.elim (endsReturn_nonempty support.returns rfl)
      | cons task rest =>
        have headTodo : c.todo = task :: (rest ++ entry.todo) := todo
        have kinds : IsAtom task ∨ IsControl task := by
          cases task with
          | stmt stmt => cases stmt <;> simp_all [IsAtom,IsControl,FrameTransfer,headTodo]
          | _ => exact Or.inr trivial
        rcases kinds with atom | control
        · have tailTodo := atom_next_todo atom headTodo next
          have ordinary : taskReturns task = false := by
            cases task with
            | stmt stmt => cases stmt <;> simp_all [IsAtom,taskReturns,tailReturn]
            | _ => cases atom
          exact ⟨rest,tailTodo,support.pop ordinary⟩
        · obtain ⟨after_,ready⟩ := control_of_next control
            (controlSyntax_of_origin cert (tasksOrigin_cons support.origin).1)
            (sourceActive_exits support) headTodo next
          have first := ready.actual (p := p) headTodo
          have shape : t = {c with todo := after_ ++ entry.todo} :=
            Transition.next.inj (next.symm.trans first)
          exact ⟨after_,by rw [shape],ready.sourceActive support⟩
    · intro caller member same
      exact tracked.suspended caller (by simpa only [callersEq] using member) same

theorem SourceTracked.steps (tracked : SourceTracked fn entry c)
    (cert : ordinarySyntaxSupported fn mutable = true)
    (old : OldActivation p entry.frame entry.state.nextCell)
    (bound : entry.state.nextCell ≤ c.state.nextCell)
    (path : Steps p count c t) : SourceTracked fn entry t := by
  induction path with
  | refl => exact tracked
  | cons first rest ih =>
    exact ih (tracked.next cert old bound first) (Nat.le_trans bound (step_nextCell_mono first))

theorem invocation_sourceActive (i : Invocation q fn fn P)
    (cert : ordinarySyntaxSupported fn mutable = true)
    (scope : stmtScoped false fn.body = true) (returns : tailReturn fn.body = true)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (reached : Steps lexerS3 count {i.frozen with todo := .stmt fn.body :: i.frozen.todo} c)
    (frame : c.frame = i.frozen.frame) (todo : c.todo = active ++ i.frozen.todo) :
    SourceActive fn active := by
  have initial : SourceTracked fn i.frozen {i.frozen with todo := .stmt fn.body :: i.frozen.todo} := by
    refine ⟨?_,?_⟩
    · intro _
      exact ⟨[.stmt fn.body],rfl,sourceActive_initial scope returns⟩
    · intro caller member same
      exact False.elim (invocation_callers_exclude i caller member same)
  have tracked := initial.steps cert old (Nat.le_refl _) reached
  obtain ⟨actual,shape,support⟩ := tracked.current frame
  have equal : actual = active := List.append_cancel_right (shape.symm.trans todo)
  exact equal ▸ support

#print axioms SourceTracked.steps
#print axioms invocation_sourceActive
end S4Shape.Callee
