import S4Shape.V2.ScanJoint.SitesStackSyntax

-- @ref LLP 0002.003#118-s4-the-route — lift detached helper execution to the actual suspended caller stack, retaining every state and nested return exactly.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Lower.FragmentV1.Simulation
open Hoare.Symbolic (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

def stackSuffix (suffix : List Caller) (c : Config) : Config := {c with callers := c.callers ++ suffix}

def Outside (allowed : CallSignature → Bool) (suffix : List Caller) : Prop :=
  ∀ signature, allowed signature = true → suffix.any (·.frame.function == signature.name) = false

theorem prepareCall_stack (outside : suffix.any (·.frame.function == name) = false)
    (prepared : prepareCall p c dst name args = .ok d) :
    prepareCall p (stackSuffix suffix c) dst name args = .ok (stackSuffix suffix d) := by
  unfold prepareCall at prepared ⊢
  simp only [stackSuffix,List.any_append,outside,Bool.or_false]
  simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at prepared ⊢
  repeat' (split at prepared <;> (try simp_all [Bind.bind,Except.bind,Pure.pure,Except.pure]))
  all_goals cases prepared
  all_goals simp_all [stackSuffix,List.cons_append]
  all_goals grind

theorem returnValues_stack (returned : returnValues c values = .ok (.next d)) :
    returnValues (stackSuffix suffix c) values = .ok (.next (stackSuffix suffix d)) := by
  unfold returnValues at returned ⊢
  simp only [stackSuffix]
  simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at returned ⊢
  split at returned
  · contradiction
  · rename_i accepted
    simp only [accepted,ite_false]
    cases callers : c.callers with
    | nil => simp only [callers] at returned; cases returned
    | cons saved older =>
      simp only [callers] at returned
      simp only [callers,List.cons_append]
      cases assigned : assignValues saved.frame c.state saved.destinations values with
      | error message => simp only [assigned] at returned; cases returned
      | ok state =>
        simp only [assigned,Except.ok.injEq,Transition.next.injEq] at returned
        subst d
        simp [assigned,stackSuffix]

theorem performStmt_stack
    (allowedCall : ∀ dst name args site, stmt = .call dst name args site →
      suffix.any (·.frame.function == name) = false)
    (actual : performStmt p c stmt = .ok (.next d)) :
    performStmt p (stackSuffix suffix c) stmt = .ok (.next (stackSuffix suffix d)) := by
  cases stmt with
  | call dst name args site =>
    obtain ⟨entered,prepared,done⟩ := bind_ok.mp actual
    cases done
    simp only [performStmt,prepareCall_stack (allowedCall dst name args site rfl) prepared,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  | ret es =>
    obtain ⟨values,evaluated,returned⟩ := bind_ok.mp actual
    simp only [performStmt,stackSuffix,evaluated,Bind.bind,Except.bind]
    exact returnValues_stack returned
  | _ =>
    all_goals simp only [performStmt,stackSuffix,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
    all_goals repeat' (split at actual <;> (try simp_all [Bind.bind,Except.bind,Pure.pure,Except.pure]))
    all_goals cases actual
    all_goals simp_all [stackSuffix,Functor.map,Except.map]

theorem step_stack (inside : ClosedStack allowed c) (outside : Outside allowed suffix)
    (next : step p c = .next d) : step p (stackSuffix suffix c) = .next (stackSuffix suffix d) := by
  have actual := perform_of_next next
  have transported : perform p (stackSuffix suffix c) = .ok (.next (stackSuffix suffix d)) := by
    cases todo : c.todo with
    | nil => exact False.elim (flowTasks_nonempty inside.current todo)
    | cons task rest =>
      cases task with
      | stmt stmt =>
        have executed : performStmt p {c with todo := rest} stmt = .ok (.next d) := by simpa only [perform,todo] using actual
        have transported := performStmt_stack (c := {c with todo := rest}) (suffix := suffix) (by
          intro dst name args site same
          subst stmt
          have valid : FlowTasks allowed (.stmt (.call dst name args site) :: rest) := todo ▸ inside.current
          exact outside ⟨dst,name,args,site⟩ (flowTasks_call_tail valid).2) executed
        simpa only [perform,stackSuffix,todo] using transported
      | _ =>
        all_goals simp only [perform,stackSuffix,todo,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
        all_goals repeat' (split at actual <;> (try simp_all [Bind.bind,Except.bind,Pure.pure,Except.pure]))
        all_goals cases actual
        all_goals simp_all [stackSuffix,Functor.map,Except.map]
  simp only [step,transported]

theorem steps_stack (closed : ClosedBodies p allowed) (inside : ClosedStack allowed c)
    (outside : Outside allowed suffix) (path : Steps p n c d) :
    Steps p n (stackSuffix suffix c) (stackSuffix suffix d) := by
  induction path with
  | refl => exact .refl _
  | cons first rest ih => exact .cons (step_stack inside outside first) (ih (inside.next closed first))

theorem safe_stack (closed : ClosedBodies p allowed) (inside : ClosedStack allowed c)
    (outside : Outside allowed suffix) (path : Steps p n c d) (safe : AccessSafe p a n c) :
    AccessSafe p a n (stackSuffix suffix c) := by
  induction path with
  | refl => trivial
  | cons first rest ih =>
    simp only [AccessSafe,first] at safe
    rw [AccessSafe,step_stack inside outside first]
    exact ⟨safe.1,ih (inside.next closed first) safe.2⟩

theorem segment_stack (closed : ClosedBodies p allowed)
    (inside : ClosedStack allowed {c with todo := .stmt body :: c.todo})
    (outside : Outside allowed suffix) (segment : Segment p body c .returned values t n) :
    Segment p body (stackSuffix suffix c) .returned values (stackSuffix suffix t) n := by
  cases segment with
  | returned path pending scope evaluated =>
    exact .returned (steps_stack closed inside outside path) pending (by simp only [stackSuffix,scope]) evaluated

#print axioms steps_stack
#print axioms safe_stack
#print axioms segment_stack
end S4Shape.V2.ScanJoint.Sites
