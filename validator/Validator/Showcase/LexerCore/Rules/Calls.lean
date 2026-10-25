import Validator.Showcase.LexerCore.Rules.Paths

/-!
[inferred] A summary's actual scope-local return boundary is passed to the
resume proof. The scalar postcondition need not duplicate pending syntax.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — resume the actual prepared caller.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

 theorem checked_call_summary (p : Program) (a : EntryInput) (caller callee : Config)
    (fn : Function) (dst : List Name) (name : Name) (args : List CallArg) (site : Site)
    (pre : Assertion) (returned : List Value → Assertion) (post : Assertion)
    (prepared : prepareCall p caller dst name args =
      .ok { callee with todo := .stmt fn.body :: callee.todo })
    (summary : Triple p a pre fn.body ⟨(fun _ => False),returned,(fun _ => False),(fun _ => False)⟩)
    (admitted : pre callee)
    (entrySafe : SafeTransition p a caller.state callee.state)
    (entryImmutable : ImmutablePreserved p a caller.state.mem callee.state.mem)
    (finish : ∀ vs t es rest, returned vs t →
      t.todo = .stmt (.ret es) :: rest → evalList t.frame t.state es = .ok vs →
      ∃ resumed, step p t = .next resumed ∧
        SafeTransition p a t.state resumed.state ∧
        ImmutablePreserved p a t.state.mem resumed.state.mem ∧
        resumed.todo = caller.todo ∧ resumed.callers = caller.callers ∧ post resumed) :
    ∃ resumed, Checked p a (.call dst name args site) caller .normal [] resumed ∧ post resumed := by
  obtain ⟨exit_,vs,t,n,segment,hpost,safe,immutable⟩ := summary callee admitted
  cases exit_ <;> simp only [Posts.at] at hpost
  case returned =>
    cases segment with
    | returned middle pending scope values =>
      obtain ⟨resumed,last,lastSafe,lastImmutable,rest,scope,post⟩ :=
        finish vs t _ _ hpost pending values
      have first := Steps.single (step_call p caller _ dst name args site prepared)
      have lastPath := Steps.single last
      have lastAccess : AccessSafe p a 1 t := by
        simp only [AccessSafe,last]; exact ⟨lastSafe,trivial⟩
      have firstAccess : AccessSafe p a 1
          { caller with todo := .stmt (.call dst name args site) :: caller.todo } := by
        simp only [AccessSafe,step_call p caller _ dst name args site prepared]
        exact ⟨entrySafe,trivial⟩
      exact ⟨resumed,⟨1+(n+1),.normal (first.trans (middle.trans lastPath)) rest scope,
        access_safe_append first firstAccess (access_safe_append middle safe lastAccess),
        immutable_trans entryImmutable (immutable_trans immutable lastImmutable)⟩,post⟩

#print axioms checked_call_summary
end Validator.Showcase.FragmentV1.Hoare.CoreRules
