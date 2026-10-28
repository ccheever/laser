import S6.ScanLine.IR

/-!
[inferred] Finite checked completion rules out every admitted guard/annotation
failure before the captured return. Caller failures are explicitly excluded by
`Within`; neither an empty caller stack nor source completion is used.
-- @ref LLP 0002.003.001#8-the-s6-pilot — arbitrary-caller trap closure.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare
set_option linter.unusedSimpArgs false

theorem steps_same_length (left : Steps p n c t) (right : Steps p n c u) : t = u := by
  induction left generalizing u with
  | refl => cases right; rfl
  | cons step rest ih =>
    cases right with
    | cons other tail =>
      have same := Transition.next.inj (step.symm.trans other)
      subst same
      exact ih tail

theorem steps_split (path : Steps p (n+m) c t) :
    ∃ middle, Steps p n c middle ∧ Steps p m middle t := by
  induction n generalizing c with
  | zero => exact ⟨c,.refl _,by simpa using path⟩
  | succ n ih =>
    have path' : Steps p ((n+m)+1) c t := by simpa [Nat.add_assoc,Nat.add_comm,Nat.add_left_comm] using path
    cases path' with
    | cons step rest =>
      obtain ⟨middle,first,last⟩ := ih rest
      exact ⟨middle,.cons step first,last⟩

theorem steps_no_halt (path : Steps p (n+1) c t)
    (halt : step p c = .halt out trapped) : False := by
  cases path with
  | cons next _ => rw [next] at halt; cases halt

theorem returnValues_next_callers (run : returnValues c vs = .ok (.next t)) :
    t.callers.length + 1 = c.callers.length := by
  by_cases invalid : (vs.length != c.frame.results.length ||
      !(c.frame.results.zip vs).all (fun (ty,v) => ty.accepts v)) = true
  · simp [returnValues,invalid,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,Functor.map] at run
  · cases callers : c.callers with
    | nil => simp [returnValues,invalid,callers,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,Functor.map] at run
    | cons caller tail =>
      cases assign : assignValues caller.frame c.state caller.destinations vs with
      | error e => simp [returnValues,invalid,callers,assign,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,Functor.map] at run
      | ok state =>
        have equal : ({state,frame := caller.frame,todo := caller.rest,callers := tail} : Config) = t := by
          simpa [returnValues,invalid,callers,assign,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,Functor.map] using run
        rw [← equal]
        rfl

theorem returnValues_halt (run : returnValues c vs = .ok (.halt out trapped)) :
    out = .returned vs := by
  by_cases invalid : (vs.length != c.frame.results.length ||
      !(c.frame.results.zip vs).all (fun (ty,v) => ty.accepts v)) = true
  · simp [returnValues,invalid,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,Functor.map] at run
  · cases callers : c.callers with
    | nil =>
      have equal : Outcome.returned vs = out := by
        have equal : Transition.halt (.returned vs) c = .halt out trapped := by
          simpa [returnValues,invalid,callers,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,Functor.map] using run
        exact (Transition.halt.inj equal).1
      exact equal.symm
    | cons caller tail =>
      cases assign : assignValues caller.frame c.state caller.destinations vs with
      | error e => simp [returnValues,invalid,callers,assign,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,Functor.map] at run
      | ok state => simp [returnValues,invalid,callers,assign,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,Functor.map] at run

theorem return_next_callers (pending : c.todo = .stmt (.ret es) :: rest)
    (next : step p c = .next t) : t.callers.length + 1 = c.callers.length := by
  cases values : evalList c.frame c.state es with
  | error e => simp [step,perform,pending,performStmt,values,Bind.bind,Except.bind] at next
  | ok vs =>
    cases ret : returnValues {c with todo := rest} vs with
    | error e => simp [step,perform,pending,performStmt,values,Bind.bind,Except.bind,ret] at next
    | ok transition =>
      have equal : transition = .next t := by
        simpa [step,perform,pending,performStmt,values,Bind.bind,Except.bind,ret] using next
      subst transition
      exact returnValues_next_callers (c := {c with todo := rest}) ret

theorem return_no_failure (pending : c.todo = .stmt (.ret es) :: rest)
    (halt : step p c = .halt out trapped) (failure : Joint.FailureCode out code) : False := by
  cases values : evalList c.frame c.state es with
  | error e =>
    have equal : Outcome.malformed e = out := by
      have equal : Transition.halt (.malformed e) c = .halt out trapped := by
        simpa [step,perform,pending,performStmt,values,Bind.bind,Except.bind] using halt
      exact (Transition.halt.inj equal).1
    subst out
    cases failure
  | ok vs =>
    cases ret : returnValues {c with todo := rest} vs with
    | error e =>
      have equal : Outcome.malformed e = out := by
        have equal : Transition.halt (.malformed e) c = .halt out trapped := by
          simpa [step,perform,pending,performStmt,values,Bind.bind,Except.bind,ret] using halt
        exact (Transition.halt.inj equal).1
      subst out
      cases failure
    | ok transition =>
      have equal : transition = .halt out trapped := by
        simpa [step,perform,pending,performStmt,values,Bind.bind,Except.bind,ret] using halt
      subst transition
      have equal := returnValues_halt ret
      subst out
      cases failure

theorem checked_no_within_failure (checked : Checked lexerS3 a fn.body c .returned values t)
    (within : Joint.Within fn c stopped) (halt : step lexerS3 stopped = .halt out trapped)
    (failure : Joint.FailureCode out code) : False := by
  obtain ⟨count,segment,_,_⟩ := checked
  cases segment with
  | returned good pending scope eval =>
    obtain ⟨badCount,bad,inside⟩ := within
    by_cases before : badCount ≤ count
    · obtain ⟨extra,equal⟩ := Nat.exists_eq_add_of_le before
      rw [equal] at good
      obtain ⟨middle,prefix_,suffix_⟩ := steps_split good
      have same := steps_same_length bad prefix_
      subst middle
      cases extra with
      | zero => cases suffix_; exact return_no_failure pending halt failure
      | succ extra => exact steps_no_halt suffix_ halt
    · have after : count+1 ≤ badCount := by omega
      obtain ⟨extra,equal⟩ := Nat.exists_eq_add_of_le after
      rw [equal] at bad
      have reordered : Steps lexerS3 (count+(extra+1))
          {c with todo := .stmt fn.body :: c.todo} stopped := by
        simpa [Nat.add_assoc,Nat.add_comm,Nat.add_left_comm] using bad
      obtain ⟨middle,prefix_,suffix_⟩ := steps_split reordered
      have same := steps_same_length good prefix_
      subst middle
      cases suffix_ with
      | cons next rest =>
        have short := return_next_callers pending next
        have badPrefix := good.trans (Steps.single next)
        have bound := (inside (count+1) _ after badPrefix).1
        rw [scope] at short
        omega

theorem scan_line_trap : Callees → Joint.Trap scanLineFn Pilot.scanLine ScanLineEntry := by
  intro _ a c entry ready contract stopped trapped out code within halt failure
  obtain ⟨initial,start,finish,available,scan,inputs,_⟩ := contract
  obtain ⟨values,t,checked,_⟩ := scan_line_ir a c initial start finish available ready scan inputs
  exact False.elim (checked_no_within_failure checked within halt failure)

#print axioms checked_no_within_failure
#print axioms scan_line_trap
end S6.ScanLine
