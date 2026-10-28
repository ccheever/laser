import SInline.RootStageBlocks

-- @ref LLP 0002.003#118-s4-the-route — reuse named scalar certificates around snapshot copying with the inline frame's extra homes.
namespace SInline.RootStageBlocks
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
theorem pure_named (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Hoare.CoreRules.Symbolic.Env)
    (readonly : List Name) (namesKept : ∀ name ∈ Stages.readNames (.lineTail base), name ∈ readonly)
    (paramsF : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (live : LiveFrame LaserFragment.fn_935 c) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Inputs c envF) (inputsV : Inputs d envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals readonly Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked inlineProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect inlineRoot d u (fun _ => False) ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps readonly c t ∧ Keeps readonly d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct (agrees_of_inputs inputsF) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  have extended := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    readonly Hoare.CoreRules.Symbolic.noLengths stmtV envV outV none execV
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound inlineProgram a stmtV d
    liveV.shape liveV.distinct (agrees_of_inputs inputsV) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) extended
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ readonly := by
    have params : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [params]; exact paramsF
  have effectF := effect_of_local live frameF callersF (effect_params_of_subset localF paramsF)
  have effectV := effect_of_local liveV frameV callersV (effect_params_of_subset localV paramsV)
  have keepF : Keeps readonly c t := fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member
  have keepV : Keeps readonly d u := fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member
  have before : PublicEqual (Public a) c d := pair.memory
  have bytes := public_equal_of_effects before effectF effectV (fun _ impossible => impossible.elim)
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,(by
    refine ⟨bytes,?_,Projection.root_live u (Split.live_after liveV effectV),effectV.2.1.trans pair.callers,?_,?_⟩
    · intro name member
      change t.frame.buffer name = u.frame.buffer name
      rw [frameF,frameV]
      exact pair.buffers name member
    · intro name member
      have declared := RootProjection.stage_names (.lineTail base) name member
      have beforeRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape name declared
      have afterRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_after liveV effectV).shape name declared
      exact (keepF name (namesKept name member)).trans ((pair.reads name member).trans
        (beforeRead.trans ((keepV name (namesKept name member)).symm.trans afterRead.symm)))
    · change distinct (u.frame.buffers.map (·.name)) = true
      rw [frameV]; exact pair.bufferDistinct),keepF,keepV,agreeF,agreeV⟩


#print axioms pure_named
end SInline.RootStageBlocks
