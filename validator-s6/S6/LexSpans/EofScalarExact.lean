import S6.LexSpans.EmitJoint
import Validator.Showcase.LexerCore.RootEof.Code

/-!
[inferred] Finite scalar and emit steps of EOF retain the explicit resources;
only an actual helper summary spends one token slot.
-- @ref LLP 0002.003.001#8-the-s6-pilot — retain exact EOF scalar memory/init effect.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open RootSplit RootSplit.Eof
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {c t : Config} {s next : LexState}
  {count consumed available nextAvailable : Nat} {stmt : Validator.Showcase.FragmentV1.Stmt} {env env' : Hoare.CoreRules.Symbolic.Env}

theorem eof_scalar_exact (ready : Ready a c s count consumed available) (reads : Inputs c env)
    (executed : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals
      (LaserFragment.fn_935.params.flatMap paramNames) Hoare.CoreRules.Symbolic.noLengths env stmt = .ok (env',none))
    (ntok : next.ntok = s.ntok) (nref : next.nref = s.nref)
    (bounded : next.Bounded a) (credit : Credit a next.ntok nextAvailable)
    (lookups : ∀ nv ∈ inputs a next count consumed, Symbolic.read env' nv.1 = .ok nv.2) :
    ∃ t, Hoare.CoreRules.Checked lexerS3 a stmt c .normal [] t ∧ Ready a t next count consumed nextAvailable ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Hoare.CoreRules.Symbolic.Agrees t.frame t.state env' ∧
      Hoare.CoreRules.LocalEffect c.frame (LaserFragment.fn_935.params.flatMap paramNames) c.state t.state := by
  obtain ⟨t,checked,frame,effect,agree⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmt c
    ready.live.shape ready.live.distinct (agrees_of_inputs reads)
    (Hoare.CoreRules.Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  exact ⟨t,checked,ready.local frame callers effect ntok nref bounded credit (inputs_of_agrees agree lookups),
    (effect_of_local ready.live frame callers effect).weaken (fun _ h => h.elim),agree,effect⟩


#print axioms eof_scalar_exact
end S6.LexSpans
