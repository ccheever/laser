import SInline.RootRead
import S4Shape.V2.RootJoint.StageBlocks

-- @ref LLP 0002.003#118-s4-the-route — retain V2's snapshot state relation while scalar blocks execute in the actual enlarged root frame.
namespace SInline.RootStageBlocks
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem all_names (stage : Stages.Stage) : ∀ name ∈ Stages.readNames stage, name ∈ keep := by
   cases stage <;> simp only [Stages.readNames] <;> decide +kernel

 theorem paired_after (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d)
    (effectF : Effect LaserFragment.fn_935 c t allowed) (effectV : Effect inlineRoot d u allowed)
    (bytes : PublicEqual (Public a) t u)
    (keptF : Keeps keep c t) (keptV : Keeps keep d u) :
    Stages.StatePair a stage t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
  have afterLive := Split.live_after live effectV
  refine ⟨bytes,?_,Projection.root_live u afterLive,effectV.2.1.trans pair.callers,?_,?_⟩
  · intro name member
    change t.frame.buffer name = u.frame.buffer name
    rw [effectF.1,effectV.1]
    exact pair.buffers name member
  · intro name member
    have declared := RootProjection.stage_names stage name member
    have beforeRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals live.shape name declared
    have afterRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals afterLive.shape name declared
    exact (keptF name (all_names stage name member)).trans
      ((pair.reads name member).trans (beforeRead.trans ((keptV name (all_names stage name member)).symm.trans afterRead.symm)))
  · change distinct (u.frame.buffers.map (·.name)) = true
    rw [effectV.1]
    exact pair.bufferDistinct

 theorem pure (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Hoare.CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_935 c)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Inputs c envF) (inputsV : Inputs d envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked inlineProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect inlineRoot d u (fun _ => False) ∧
      Stages.StatePair a stage t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct (agrees_of_inputs inputsF) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  have extended := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    keep Hoare.CoreRules.Symbolic.noLengths stmtV envV outV none execV
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound inlineProgram a stmtV d
    liveV.shape liveV.distinct (agrees_of_inputs inputsV) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) extended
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

#print axioms pure
end SInline.RootStageBlocks
