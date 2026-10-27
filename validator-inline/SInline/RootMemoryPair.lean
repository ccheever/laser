import SInline.RootRecordResources
import SInline.RootStageBlocks
import SInline.ExtendMemory
import S4Shape.V2.RootJoint.RefusalDepth

-- @ref LLP 0002.003#118-s4-the-route — pair finite actual record fragments with their shared public-byte model.
namespace SInline.RootMemoryPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem block (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Symbolic.Env) (modelF modelV : Showcase.FragmentV1.State) (allowed : Addr → Prop)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputsF : Inputs c envF) (inputsV : Inputs d envV)
    (execF : execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals keep lengths)
      LaserFragment.fn_935.locals keep lengths (envF,c.state) stmtF = .ok ((outF,modelF),none))
    (execV : execTracked (memoryAtom (lookup a) S4Shape.V2.shapeRoot.locals keep lengths)
      S4Shape.V2.shapeRoot.locals keep lengths (envV,d.state) stmtV = .ok ((outV,modelV),none))
    (bytesF : ByteEffect allowed c.state modelF) (bytesV : ByteEffect allowed d.state modelV)
    (equal : PublicEqual (Public a) {c with state := modelF} {d with state := modelV}) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked inlineProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t allowed ∧ Effect inlineRoot d u allowed ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧
      StoreRelation c keep t.frame t.state modelF ∧ StoreRelation d keep u.frame u.state modelV ∧
      Symbolic.Agrees t.frame t.state outF ∧ Symbolic.Agrees u.frame u.state outV := by
  obtain ⟨t,checkedF,frameF,relF,agreeF⟩ := execMemory_sound lexerS3 a c (lookup a)
    (lookup_sound buffers) c live.shape live.distinct (agrees_hoare inputsF)
    (storeRelation_refl c keep) (lengths_sound buffers) execF
  have extended := ExtendMemory.execute (lookup a) S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    keep lengths stmtV _ _ none execV
  obtain ⟨u,checkedV,frameV,relV,agreeV⟩ := execMemory_sound inlineProgram a d (lookup a)
    (RootRecordResources.lookup buffers pair) d liveV.shape liveV.distinct (agrees_hoare inputsV)
    (storeRelation_refl d keep) (RootRecordResources.lengths buffers pair) extended
  have paramsV : ∀ name ∈ inlineRoot.params.flatMap paramNames, name ∈ keep := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]
    exact keep_params
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have effectF := Recovery.effect_of_model live callersF (CopyReplay.params_relation relF keep_params) bytesF
  have effectV := Recovery.effect_of_model liveV callersV (CopyReplay.params_relation relV paramsV) bytesV
  have keptF : Keeps keep c t := by
    intro name member
    simpa only [Frame.read,frameF] using relF.2.1.2.2.2.2.2 name member
  have keptV : Keeps keep d u := by
    intro name member
    simpa only [Frame.read,frameV] using relV.2.1.2.2.2.2.2 name member
  have bytes : PublicEqual (Public a) t u := by
    have models := equal
    intro addr member
    obtain ⟨memory,initialized⟩ := models addr member
    exact ⟨(congrFun relF.2.2.1 addr).trans (memory.trans (congrFun relV.2.2.1 addr).symm),
      (congrFun relF.2.2.2.1 addr).trans (initialized.trans (congrFun relV.2.2.2.1 addr).symm)⟩
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,
    RootStageBlocks.paired_after pair liveV effectF effectV bytes keptF keptV,keptF,keptV,relF,relV,agreeF,agreeV⟩

#print axioms block
end SInline.RootMemoryPair
