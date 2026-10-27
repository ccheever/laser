import SInline.RootFocus
import SInline.ReadRewrite

-- @ref LLP 0002.003#118-s4-the-route — walk literal indentation prefixes using initialized stack-read certificates.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def focusReadRunV (readonly : List Name) (lengths : Name → EvalM Value) (fetch : Fetch)
    (env : Hoare.CoreRules.Symbolic.Env × Unit) (stmt : Stmt) : EvalM ((Hoare.CoreRules.Symbolic.Env × Unit) × Option (List Value)) := do
  let (after,out) ← execWith (readAtom inlineRoot.locals readonly lengths fetch)
    inlineRoot.locals readonly lengths env.1 stmt
  pure ((after,()),out)

theorem variant_focus_read_path (a : EntryInput) (c : Config) (route : Focus) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame inlineRoot c) (todo : c.todo = .stmt stmt :: rest)
    (agree : Agrees c.frame c.state env)
    (protectedNames : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ readonly)
    (lens : ∀ n, Sound (lengths n) (eval c.frame c.state (.len n)))
    (fetchSound : FetchSound inlineProgram a c.frame c.state.mem c.state.initialized fetch)
    (ran : focusRun (focusReadRunV readonly lengths fetch) lengths route stmt rest (env,()) = .ok ((env',()),tasks)) :
    ∃ t, RootTrace a inlineRoot (rootWrites a) [] c t ∧ t.todo = tasks ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      ReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' := by
  let Rel := fun f s (_ : Unit) => f = c.frame ∧ ReadEffect readonly c.frame c.state s
  have execute : ∀ (env env' : Hoare.CoreRules.Symbolic.Env × Unit) stmt d,
      LiveFrame inlineRoot d → Agrees d.frame d.state env.1 → Rel d.frame d.state env.2 →
      (∀ n, Sound (lengths n) (eval d.frame d.state (.len n))) →
      focusReadRunV readonly lengths fetch env stmt = .ok (env',none) →
      ∃ t, Checked inlineProgram a stmt d .normal [] t ∧ t.frame = d.frame ∧
        LiveFrame inlineRoot t ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
    intro env env' stmt d dlive dagree rel dlens run
    rcases bind_ok.mp run with ⟨⟨after,out⟩,run,result⟩
    cases result
    obtain ⟨t,checked,frame,effect,afterAgree⟩ := execRead_sound inlineProgram a stmt d dlive.shape dlive.distinct
      dagree dlens (by rw [rel.1,rel.2.1.2.1,rel.2.1.2.2.1]; exact fetchSound) run
    have callers : t.callers = d.callers := by cases checked.segment; assumption
    have complete := effect_of_read dlive frame callers ⟨effect.1.restrict protectedNames,effect.2⟩
    exact ⟨t,checked,frame,Split.live_after dlive complete,
      ⟨frame.trans rel.1,rel.2.trans (by simpa only [rel.1] using effect)⟩,afterAgree⟩
  obtain ⟨t,walked,afterTodo,afterLive,rel,afterAgree⟩ := RootFocus.focus_sound a
    (focusReadRunV readonly lengths fetch) lengths Rel execute route stmt rest (env,()) (env',()) tasks c
    live agree ⟨rfl,ReadEffect.localUpdate (LocalEffect.refl _ _ _)⟩ lens todo ran
  exact ⟨t,walked.path ((effect_of_read live walked.frame walked.callers
    ⟨rel.2.1.restrict protectedNames,rel.2.2⟩).weaken (fun _ h => False.elim h)),
    afterTodo,walked.frame,walked.callers,rel.2,afterAgree⟩

#print axioms variant_focus_read_path
end SInline.RootIndentation
