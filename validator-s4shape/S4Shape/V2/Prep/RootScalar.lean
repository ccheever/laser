import S4Shape.V2.Prep.SourceSyntax
import Validator.Showcase.LexerCore.RootStructural.Execution

-- @ref LLP 0002.003#118-s4-the-route — retain exact allocation preservation in root scalar groups so source call checkpoints can be matched without a step-budget hypothesis.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit.Structural
set_option backward.isDefEq.respectTransparency false
variable {env env' : Hoare.Symbolic.Env}

 theorem root_pure_no_allocation (a : EntryInput) (stmt : Stmt) (c : Config) (readonly : List Name)
    (live : LiveFrame LaserFragment.fn_935 c)
    (subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (inputs : Inputs c env)
    (run : Hoare.Symbolic.exec LaserFragment.fn_935.locals readonly Hoare.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Checked lexerS3 a stmt c .normal [] t ∧ LiveFrame LaserFragment.fn_935 t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Hoare.Symbolic.Agrees t.frame t.state env' ∧
      Keeps readonly c t ∧ t.state.nextCell = c.state.nextCell := by
  have agree : Hoare.Symbolic.Agrees c.frame c.state env := by
    simpa only [Hoare.Symbolic.Agrees,Hoare.Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputs
  obtain ⟨t,checked,frame,localEffect,agrees⟩ := Hoare.Symbolic.exec_sound lexerS3 a stmt c
    live.shape live.distinct agree (Hoare.Symbolic.noLengths_sound c.frame c.state) run
  have effect : CoreRules.LocalEffect c.frame readonly c.state t.state := by
    simpa only [CoreRules.LocalEffect,Hoare.LocalEffect] using localEffect
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  exact ⟨t,checked,live.local frame callers effect,
    effect_of_local live frame callers (effect_params_of_subset effect subset),agrees,
    (fun n hn => by rw [frame]; exact localEffect.2.2.2.2.2 n hn),effect.1⟩

#print axioms root_pure_no_allocation
end S4Shape.Callee
