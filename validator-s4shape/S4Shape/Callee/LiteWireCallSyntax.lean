import S4Shape.Callee.InternalInstances

-- @ref LLP 0002.003#118-s4-the-route — discharge call-site rows for bodies with no calls by tracking source syntax.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def taskCalls : Task → List Name
  | .stmt stmt => calls stmt
  | .branch _ yes no => calls yes ++ calls no
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    calls prep ++ calls body
  | .loopBreak _ => []

def CallsOrigin (fn : Function) (tasks : List Task) : Prop :=
  ∀ task ∈ tasks, ∀ name ∈ taskCalls task, name ∈ calls fn.body

theorem callsOrigin_tail (origin : CallsOrigin fn (task :: rest)) : CallsOrigin fn rest :=
  fun t member => origin t (List.mem_cons_of_mem _ member)

theorem callsOrigin_cons_iff : CallsOrigin fn (task :: rest) ↔
    (∀ name ∈ taskCalls task, name ∈ calls fn.body) ∧ CallsOrigin fn rest := by
  constructor
  · intro h
    exact ⟨h task (by simp),callsOrigin_tail h⟩
  · rintro ⟨head,tail⟩ task member
    rcases List.mem_cons.mp member with rfl | member
    · exact head
    · exact tail task member

theorem callsOrigin_loopExit (origin : CallsOrigin fn before)
    (exited : loopExit mode before = .ok after_) : CallsOrigin fn after_ := by
  induction before with
  | nil => cases exited
  | cons task rest ih =>
    have tail := callsOrigin_tail origin
    cases task <;> try { exact ih tail exited }
    case loopNext prep cond ann body rank =>
      simp only [loopExit] at exited
      cases mode <;> cases exited
      all_goals simp only [Bool.false_eq_true,Bool.true_eq,ite_false,ite_true]
      · intro task member name used
        rcases List.mem_cons.mp member with rfl | member
        · cases used
        · exact tail task member name used
      · simpa only [callsOrigin_cons_iff,taskCalls] using origin

theorem ControlStep.callsOrigin (control : ControlStep fn f s before after_)
    (origin : CallsOrigin fn before) : CallsOrigin fn after_ := by
  cases control with
  | breakLoop exited | continueLoop exited => exact callsOrigin_loopExit (callsOrigin_tail origin) exited
  | _ =>
    all_goals simp only [callsOrigin_cons_iff,taskCalls,calls,List.mem_append] at origin ⊢
    all_goals try split
    all_goals grind

structure CallsTracked (fn : Function) (entry c : Config) : Prop where
  current : c.frame = entry.frame → ∃ active, c.todo = active ++ entry.todo ∧ CallsOrigin fn active
  suspended : ∀ caller ∈ c.callers, caller.frame = entry.frame →
    ∃ active, caller.rest = active ++ entry.todo ∧ CallsOrigin fn active

theorem CallsTracked.returned (tracked : CallsTracked fn entry c)
    (returned : returnValues {c with todo := rest} values = .ok (.next t)) : CallsTracked fn entry t := by
  obtain ⟨caller,older,scope,_,_,_,frameEq,todoEq,callersEq⟩ := Frames.returnValues_next _ t values returned
  refine ⟨?_,?_⟩
  · intro frame
    obtain ⟨active,shape,origin⟩ := tracked.suspended caller (by rw [scope]; simp) (frameEq.symm.trans frame)
    exact ⟨active,todoEq.trans shape,origin⟩
  · intro suspended member same
    apply tracked.suspended suspended _ same
    rw [scope]
    rw [callersEq] at member
    exact List.mem_cons_of_mem _ member

theorem CallsTracked.next (tracked : CallsTracked fn entry c) (source : SourceTracked fn entry c)
    (cert : ordinarySyntaxSupported fn mutable = true)
    (old : OldActivation p entry.frame entry.state.nextCell)
    (bound : entry.state.nextCell ≤ c.state.nextCell)
    (next : step p c = .next t) : CallsTracked fn entry t := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,callee,_,_,_,_,_,callersEq⟩ := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      refine ⟨?_,?_⟩
      · intro same
        exact False.elim (old.not_prepared (c := {c with todo := rest}) bound prepared same)
      · intro caller member same
        rw [callersEq] at member
        rcases List.mem_cons.mp member with rfl | member
        · obtain ⟨active,shape,origin⟩ := tracked.current same
          obtain ⟨actual,actualShape,support⟩ := source.current same
          have equal : active = actual := List.append_cancel_right (shape.symm.trans actualShape)
          obtain ⟨localRest,rfl,restEq⟩ := active_head (todo.symm.trans shape)
            (equal ▸ endsReturn_nonempty support.returns)
          exact ⟨localRest,restEq,callsOrigin_tail origin⟩
        · exact tracked.suspended caller member same
    | returned es values rest todo evaluated returned => exact tracked.returned returned
    | implicit todo void returned => exact tracked.returned returned
  · obtain ⟨frameEq,callersEq,_⟩ := Statements.preserves_frame transfer next
    refine ⟨?_,?_⟩
    · intro same
      have frame : c.frame = entry.frame := frameEq.symm.trans same
      obtain ⟨active,todo,origin⟩ := tracked.current frame
      obtain ⟨actual,actualShape,support⟩ := source.current frame
      have equal : actual = active := List.append_cancel_right (actualShape.symm.trans todo)
      subst actual
      cases active with
      | nil => exact False.elim (endsReturn_nonempty support.returns rfl)
      | cons task rest =>
        have headTodo : c.todo = task :: (rest ++ entry.todo) := todo
        have kinds : IsAtom task ∨ IsControl task := by
          cases task with
          | stmt stmt => cases stmt <;> simp_all [IsAtom,IsControl,FrameTransfer,headTodo]
          | _ => exact Or.inr trivial
        rcases kinds with atom | control
        · exact ⟨rest,atom_next_todo atom headTodo next,callsOrigin_tail origin⟩
        · obtain ⟨after_,ready⟩ := control_of_next control
            (controlSyntax_of_origin cert (tasksOrigin_cons support.origin).1)
            (sourceActive_exits support) headTodo next
          have shape : t = {c with todo := after_ ++ entry.todo} :=
            Transition.next.inj (next.symm.trans (ready.actual (p := p) headTodo))
          exact ⟨after_,by rw [shape],ControlStep.callsOrigin ready origin⟩
    · intro caller member same
      exact tracked.suspended caller (by simpa only [callersEq] using member) same

theorem CallsTracked.steps (tracked : CallsTracked fn entry c) (source : SourceTracked fn entry c)
    (cert : ordinarySyntaxSupported fn mutable = true)
    (old : OldActivation p entry.frame entry.state.nextCell)
    (bound : entry.state.nextCell ≤ c.state.nextCell) (path : Steps p count c t) : CallsTracked fn entry t := by
  induction path with
  | refl => exact tracked
  | cons first rest ih =>
    exact ih (tracked.next source cert old bound first) (source.next cert old bound first)
      (Nat.le_trans bound (step_nextCell_mono first))

theorem sync_no_call {footprint : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync footprint mutable i c d)
    (cert : ordinarySyntaxSupported fn mutable = true)
    (scope : stmtScoped false fn.body = true) (returns : tailReturn fn.body = true)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (empty : calls fn.body = []) : ¬ CallHead c := by
  have source : SourceTracked fn i.frozen {i.frozen with todo := .stmt fn.body :: i.frozen.todo} := by
    refine ⟨fun _ => ⟨[.stmt fn.body],rfl,sourceActive_initial scope returns⟩,?_⟩
    intro caller member same
    exact False.elim (invocation_callers_exclude i caller member same)
  have initial : CallsTracked fn i.frozen {i.frozen with todo := .stmt fn.body :: i.frozen.todo} := by
    refine ⟨fun _ => ⟨[.stmt fn.body],rfl,?_⟩,?_⟩
    · intro task member name used
      have same := List.mem_singleton.mp member
      subst task
      exact used
    · intro caller member same
      exact False.elim (invocation_callers_exclude i caller member same)
  obtain ⟨count,reached⟩ := paired.reached
  obtain ⟨active,shape,origin⟩ := (initial.steps source cert old (Nat.le_refl _) reached).current paired.frozenEffect.1
  intro ⟨dst,name,args,site,rest,pending⟩
  obtain ⟨actual,actualShape,support⟩ := (source.steps cert old (Nat.le_refl _) reached).current paired.frozenEffect.1
  have same : active = actual := List.append_cancel_right (shape.symm.trans actualShape)
  obtain ⟨tail,rfl,_⟩ := active_head (pending.symm.trans shape) (same ▸ endsReturn_nonempty support.returns)
  have member := origin (.stmt (.call dst name args site)) (by simp) name (by simp [taskCalls,calls])
  rw [empty] at member
  cases member

end S4Shape.Callee.LiteWire
