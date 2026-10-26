import S4Shape.V2.Prep.RootEofCheckpoint

-- @ref LLP 0002.003#118-s4-the-route — retain the scalar prefix's unchanged allocator as well as the original S3 EOF resources.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c : Config} {s next : LexState}
  {count consumed available nextAvailable : Nat} {stmt : Stmt} {env env' : CoreRules.Symbolic.Env}

 theorem eof_scalar_no_allocation
    (ready : Eof.Ready a c s count consumed available) (reads : Inputs c env)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_935.locals
      (LaserFragment.fn_935.params.flatMap paramNames) CoreRules.Symbolic.noLengths env stmt = .ok (env',none))
    (ntok : next.ntok = s.ntok) (nref : next.nref = s.nref)
    (bounded : next.Bounded a) (credit : Credit a next.ntok nextAvailable)
    (lookups : ∀ nv ∈ Eof.inputs a next count consumed, CoreRules.Symbolic.read env' nv.1 = .ok nv.2) :
    ∃ t, CoreRules.Checked lexerS3 a stmt c .normal [] t ∧ Eof.Ready a t next count consumed nextAvailable ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ CoreRules.Symbolic.Agrees t.frame t.state env' ∧
      t.state.nextCell = c.state.nextCell := by
  obtain ⟨t,checked,frame,effect,agree⟩ := CoreRules.Symbolic.exec_sound lexerS3 a stmt c
    ready.live.shape ready.live.distinct (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  exact ⟨t,checked,ready.local frame callers effect ntok nref bounded credit (inputs_of_agrees agree lookups),
    (effect_of_local ready.live frame callers effect).weaken (fun _ h => h.elim),agree,effect.1⟩

#print axioms eof_scalar_no_allocation
end S4Shape.Callee
