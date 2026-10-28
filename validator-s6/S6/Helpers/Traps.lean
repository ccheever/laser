import S6.Joint

-- @ref LLP 0002.003.001#8-the-s6-pilot — successful finite segments exclude failures only inside the captured body.
namespace S6.Joint
open Validator Validator.Showcase.FragmentV1 Hoare
set_option linter.unusedSimpArgs false

/-- A halted path cannot be shorter than a finite next-only prefix. -/
theorem halted_suffix (path : Steps p n initial last) (failed : Steps p m initial stopped)
    (halt : step p stopped = .halt outcome trapped) :
    n ≤ m ∧ Steps p (m-n) last stopped := by
  induction path generalizing m stopped with
  | refl => exact ⟨Nat.zero_le _,by simpa using failed⟩
  | @cons initial middle count last next rest ih =>
    cases failed with
    | refl => rw [next] at halt; cases halt
    | cons other suffix =>
      have equal := Transition.next.inj (next.symm.trans other)
      subst equal
      obtain ⟨bound,path⟩ := ih suffix halt
      exact ⟨Nat.succ_le_succ bound,by simpa using path⟩

theorem return_cannot_fail (pending : t.todo = .stmt (.ret es) :: rest)
    (values : evalList t.frame t.state es = .ok vs)
    (halt : step p t = .halt outcome trapped) (failure : FailureCode outcome code) : False := by
  simp only [step,perform,pending,performStmt,values,Bind.bind,Except.bind] at halt
  by_cases bad : (vs.length != t.frame.results.length ||
      !(t.frame.results.zip vs).all (fun (ty,v) => ty.accepts v)) = true
  · simp [step,perform,pending,performStmt,values,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure,bad] at halt
    obtain ⟨rfl,_⟩ := halt
    cases failure
  · cases callers : t.callers with
    | nil =>
      simp [step,perform,pending,performStmt,values,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure,bad,callers] at halt
      obtain ⟨rfl,_⟩ := halt
      cases failure
    | cons caller callers =>
      cases assigned : assignValues caller.frame t.state caller.destinations vs with
      | error error =>
        simp [step,perform,pending,performStmt,values,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure,bad,callers,assigned] at halt
        obtain ⟨rfl,_⟩ := halt
        cases failure
      | ok state =>
        simp [step,perform,pending,performStmt,values,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure,bad,callers,assigned] at halt

theorem return_pops (pending : t.todo = .stmt (.ret es) :: rest)
    (values : evalList t.frame t.state es = .ok vs)
    (next : step p t = .next after) : after.callers.length < t.callers.length := by
  simp only [step,perform,pending,performStmt,values,Bind.bind,Except.bind] at next
  by_cases bad : (vs.length != t.frame.results.length ||
      !(t.frame.results.zip vs).all (fun (ty,v) => ty.accepts v)) = true
  · simp [step,perform,pending,performStmt,values,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure,bad] at next
  · cases callers : t.callers with
    | nil => simp [step,perform,pending,performStmt,values,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure,bad,callers] at next
    | cons caller callers =>
      cases assigned : assignValues caller.frame t.state caller.destinations vs with
      | error error =>
        simp [step,perform,pending,performStmt,values,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure,bad,callers,assigned] at next
      | ok state =>
        simp only [step,perform,pending,performStmt,values,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure,bad,callers,assigned,
          Bool.false_eq_true,↓reduceIte,Bind.bind,Except.bind,Pure.pure,Except.pure,
          Transition.next.injEq] at next
        subst after
        simp

theorem returned_no_failure (path : Steps lexerS3 count
      {c with todo := .stmt fn.body :: c.todo} last)
    (pending : last.todo = .stmt (.ret es) :: rest)
    (values : evalList last.frame last.state es = .ok vs)
    (scope : last.callers = c.callers)
    (within : Within fn c stopped) (halt : step lexerS3 stopped = .halt outcome trapped)
    (failure : FailureCode outcome code) : False := by
  obtain ⟨m,failed,inside⟩ := within
  obtain ⟨bound,suffix⟩ := halted_suffix path failed halt
  generalize remaining : m-count = length at suffix
  cases suffix with
  | refl => exact return_cannot_fail pending values halt failure
  | @cons initial after n final next tail =>
    have short := return_pops pending values next
    have all : count + 1 ≤ m := by omega
    have admissible := (inside (count+1) after all (path.trans (Steps.single next))).1
    rw [scope] at short
    omega

theorem checked_no_failure (checked : Checked lexerS3 a fn.body c .returned vs last)
    (within : Within fn c stopped) (halt : step lexerS3 stopped = .halt outcome trapped)
    (failure : FailureCode outcome code) : False := by
  obtain ⟨count,segment,_,_⟩ := checked
  cases segment with
  | returned path pending scope values =>
    exact returned_no_failure path pending values scope within halt failure

/-- All admitted failure cases are impossible on an entry with a proved normal
segment. Arbitrary caller failures are excluded by Within, not by a caller ban. -/
theorem trap_of_normal (normal : Normal fn surface contract) : Trap fn surface contract := by
  intro a c entry ready input stopped trapped outcome code within halt failure
  obtain ⟨values,last,result,final,checked,_⟩ := normal a c entry ready input
  exact False.elim (checked_no_failure checked within halt failure)

#print axioms halted_suffix
#print axioms return_cannot_fail
#print axioms return_pops
#print axioms returned_no_failure
#print axioms checked_no_failure
#print axioms trap_of_normal
end S6.Joint
