import S4Shape.V2.RootJoint.DeclarationBranch

-- @ref LLP 0002.003#118-s4-the-route — scalar stages retain symbolic shadowing without asserting stale temporary reads.
namespace S4Shape.V2.RootJoint.StageBlocks
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem pure_agrees (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Hoare.CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_935 c) (pair : Stages.StatePair a (.lineTail base) c d)
    (inputsF : Hoare.CoreRules.Symbolic.Agrees c.frame c.state envF) (inputsV : Hoare.CoreRules.Symbolic.Agrees d.frame d.state envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked shapeProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect shapeRoot d u (fun _ => False) ∧
      Stages.StatePair a (.lineTail base) t u ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct inputsF (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound shapeProgram a stmtV d
    pair.live.shape pair.live.distinct inputsV (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execV
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have paramsV : ∀ n ∈ shapeRoot.params.flatMap paramNames, n ∈ keep := by
    have params : shapeRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [params]; exact keep_params
  have effectF := effect_of_local live frameF callersF (effect_params_of_subset localF keep_params)
  have effectV := effect_of_local pair.live frameV callersV (effect_params_of_subset localV paramsV)
  have keepF : Keeps keep c t := fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member
  have keepV : Keeps keep d u := fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member
  have bytes := public_equal_of_effects pair.memory effectF effectV (fun _ impossible => impossible.elim)
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,paired_after pair effectF effectV bytes keepF keepV,keepF,keepV,agreeF,agreeV⟩

#print axioms pure_agrees
end S4Shape.V2.RootJoint.StageBlocks
