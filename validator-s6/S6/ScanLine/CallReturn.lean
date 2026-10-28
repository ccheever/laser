import S6.ScanLine.Execution

/-!
[inferred] A prepared call, a checked callee body and its actual return compose
without choosing a helper implementation or restricting caller continuations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic checked call/return composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
variable {c callee last t : Config} {fn : Validator.Showcase.FragmentV1.Function}

theorem call_body_checked (prepared : prepareCall lexerS3 c destinations name args =
      .ok {callee with todo := .stmt fn.body::callee.todo})
    (entryAccess : callee.state.accesses = c.state.accesses) (entryMemory : callee.state.mem = c.state.mem)
    (body : Checked lexerS3 a fn.body callee .returned values last)
    (resume : step lexerS3 last = .next t)
    (returnAccess : t.state.accesses = last.state.accesses) (returnMemory : t.state.mem = last.state.mem)
    (todo : t.todo = c.todo) (callers : t.callers = c.callers) :
    Checked lexerS3 a (.call destinations name args site) c .normal [] t := by
  let initial := {c with todo := .stmt (.call destinations name args site)::c.todo}
  have first : step lexerS3 initial = .next {callee with todo := .stmt fn.body::callee.todo} := by
    simp only [step,perform,initial,performStmt,prepared,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have prefixPath : SafePath a initial {callee with todo := .stmt fn.body::callee.todo} :=
    ⟨1,.single first,(by simp only [AccessSafe,first]; exact ⟨Or.inl entryAccess,trivial⟩),by
      rw [entryMemory]; exact immutable_refl lexerS3 a _⟩
  have returnPath : SafePath a last t :=
    ⟨1,.single resume,(by simp only [AccessSafe,resume]; exact ⟨Or.inl returnAccess,trivial⟩),by
      rw [returnMemory]; exact immutable_refl lexerS3 a _⟩
  exact SafePath.normal (prefixPath.trans ((SafePath.of_checked body).trans returnPath)) todo callers

#print axioms call_body_checked
end S6.ScanLine
