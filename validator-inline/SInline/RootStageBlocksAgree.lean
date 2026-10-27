import SInline.RootStageBlocks

-- @ref LLP 0002.003#118-s4-the-route — preserve symbolic shadowing when scalar snapshot blocks run with extra private declarations.
namespace SInline.RootStageBlocks
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
 theorem pure_agrees (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Hoare.CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_935 c)
    (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Hoare.CoreRules.Symbolic.Agrees c.frame c.state envF)
    (inputsV : Hoare.CoreRules.Symbolic.Agrees d.frame d.state envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked inlineProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect inlineRoot d u (fun _ => False) ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct inputsF (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  have extended := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    keep Hoare.CoreRules.Symbolic.noLengths stmtV envV outV none execV
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound inlineProgram a stmtV d
    liveV.shape liveV.distinct inputsV (Hoare.CoreRules.Symbolic.noLengths_sound _ _) extended
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ keep := by
    have params : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [params]; exact keep_params
  have effectF := effect_of_local live frameF callersF (effect_params_of_subset localF keep_params)
  have effectV := effect_of_local liveV frameV callersV (effect_params_of_subset localV paramsV)
  have keepF : Keeps keep c t := fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member
  have keepV : Keeps keep d u := fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member
  have before : PublicEqual (Public a) c d := pair.memory
  have bytes := public_equal_of_effects before effectF effectV (fun _ impossible => impossible.elim)
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,paired_after pair liveV effectF effectV bytes keepF keepV,keepF,keepV,agreeF,agreeV⟩


#print axioms pure_agrees
end SInline.RootStageBlocks
