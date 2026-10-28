import SInline.RootRead
import S4Shape.V2.RootJoint.ScalarLocal

-- @ref LLP 0002.003#118-s4-the-route — retain the scalar local effects needed by the frozen recovery resource transfer.
namespace SInline.RootScalarLocal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem block (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Hoare.CoreRules.Symbolic.Env)
    (readonly : List Name) (synced : ∀ name ∈ Stages.readNames target,
      (∃ value, Hoare.CoreRules.Symbolic.read outF name = .ok value ∧ Hoare.CoreRules.Symbolic.read outV name = .ok value) ∨
      (name ∈ readonly ∧ name ∈ Stages.readNames stage))
    (paramsF : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (live : LiveFrame LaserFragment.fn_935 c) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Hoare.CoreRules.Symbolic.Agrees c.frame c.state envF) (inputsV : Hoare.CoreRules.Symbolic.Agrees d.frame d.state envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals readonly Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked inlineProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect inlineRoot d u (fun _ => False) ∧
      Stages.StatePair a target t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps readonly c t ∧ Keeps readonly d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV ∧
      Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state ∧
      Hoare.CoreRules.LocalEffect d.frame readonly d.state u.state := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct inputsF (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  have extended := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    readonly Hoare.CoreRules.Symbolic.noLengths stmtV envV outV none execV
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound inlineProgram a stmtV d
    liveV.shape liveV.distinct inputsV (Hoare.CoreRules.Symbolic.noLengths_sound _ _) extended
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
      rw [frameF,frameV]; exact pair.buffers name member
    · intro name member
      have afterRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_after liveV effectV).shape name
        (RootProjection.stage_names target name member)
      change t.frame.read t.state name = (Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
      rw [afterRead]
      rcases synced name member with ⟨value,readF,readV⟩ | ⟨kept,old⟩
      · exact (agreeF name value readF).trans (agreeV name value readV).symm
      · have prior := Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape name
          (RootProjection.stage_names stage name old)
        exact (keepF name kept).trans ((pair.reads name old).trans (prior.trans (keepV name kept).symm))
    · change distinct (u.frame.buffers.map (·.name)) = true
      rw [frameV]; exact pair.bufferDistinct),keepF,keepV,agreeF,agreeV,localF,localV⟩

#print axioms block
end SInline.RootScalarLocal
