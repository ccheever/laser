import Validator.Showcase.LexerCore.RootIndentScan.Focus

/-!
[inferred] Instantiate the subtree zipper with initialized reads. The relation
accumulates only real read effects from the original configuration.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve root resources during indentation admission.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def focusReadRun (readonly : List Name) (lengths : Name → EvalM Value) (fetch : Fetch)
    (env : Env × Unit) (stmt : Stmt) : EvalM ((Env × Unit) × Option (List Value)) := do
  let (after,out) ← execWith (readAtom LaserFragment.fn_935.locals readonly lengths fetch)
    LaserFragment.fn_935.locals readonly lengths env.1 stmt
  pure ((after,()),out)

theorem focus_read_path (a : EntryInput) (c : Config) (route : Focus) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_935 c) (todo : c.todo = .stmt stmt :: rest)
    (agree : Agrees c.frame c.state env)
    (protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (lens : ∀ n, Sound (lengths n) (eval c.frame c.state (.len n)))
    (fetchSound : FetchSound lexerS3 a c.frame c.state.mem c.state.initialized fetch)
    (ran : focusRun (focusReadRun readonly lengths fetch) lengths route stmt rest (env,()) = .ok ((env',()),tasks)) :
    ∃ t, Path a c t ∧ t.todo = tasks ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      ReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' := by
  let Rel := fun f s (_ : Unit) => f = c.frame ∧ ReadEffect readonly c.frame c.state s
  have execute : ∀ (env env' : Env × Unit) stmt d,
      LiveFrame LaserFragment.fn_935 d → Agrees d.frame d.state env.1 → Rel d.frame d.state env.2 →
      (∀ n, Sound (lengths n) (eval d.frame d.state (.len n))) →
      focusReadRun readonly lengths fetch env stmt = .ok (env',none) →
      ∃ t, Checked lexerS3 a stmt d .normal [] t ∧ t.frame = d.frame ∧
        LiveFrame LaserFragment.fn_935 t ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
    intro env env' stmt d dlive dagree rel dlens run
    rcases bind_ok.mp run with ⟨⟨after,out⟩,run,result⟩
    cases result
    obtain ⟨t,checked,frame,effect,afterAgree⟩ := execRead_sound lexerS3 a stmt d dlive.shape dlive.distinct
      dagree dlens (by rw [rel.1,rel.2.1.2.1,rel.2.1.2.2.1]; exact fetchSound) run
    have callers : t.callers = d.callers := by cases checked.segment; assumption
    have complete := effect_of_read dlive frame callers ⟨effect.1.restrict protectedNames,effect.2⟩
    exact ⟨t,checked,frame,Split.live_after dlive complete,
      ⟨frame.trans rel.1,rel.2.trans (by simpa only [rel.1] using effect)⟩,afterAgree⟩
  obtain ⟨t,walked,afterTodo,afterLive,rel,afterAgree⟩ := focus_sound a
    (focusReadRun readonly lengths fetch) lengths Rel execute route stmt rest (env,()) (env',()) tasks c
    live agree ⟨rfl,ReadEffect.localUpdate (LocalEffect.refl _ _ _)⟩ lens todo ran
  exact ⟨t,walked.path ((effect_of_read live walked.frame walked.callers
    ⟨rel.2.1.restrict protectedNames,rel.2.2⟩).weaken (fun _ h => False.elim h)),
    afterTodo,walked.frame,walked.callers,rel.2,afterAgree⟩

#print axioms focus_read_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
