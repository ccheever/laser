import S4Shape.V2.RootMemory.RefusalFieldCode
import S4Shape.V2.RootMemory.RefusalFieldSource

-- @ref LLP 0002.003#118-s4-the-route — pair all three actual refusal fields, their initialized bytes and complete twelve-byte record footprint.
namespace S4Shape.V2.RootMemory.RefusalFields
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def source : Stmt := .seq idPart (.seq linePart colPart)
def literal : Stmt := .seq RefusalFieldCode.idPart (.seq RefusalFieldCode.linePart RefusalFieldCode.colPart)
def sourceEnv (i refusal line col : Nat) : Symbolic.Env :=
  ("$index287",u64 i)::[("s@5117.nref",u64 i),("refusal@6753",u32 refusal),("s@5117.line",u32 line),("bad_col@6782",u32 col)]
def literalEnv (i refusal line col : Nat) : Symbolic.Env :=
  [("s@5117.nref",u64 i),("refusal@6753",u32 refusal),("s@5117.line",u32 line),("bad_col@6782",u32 col)]
def finalSourceEnv (i refusal line col : Nat) : Symbolic.Env :=
  RefusalFieldSource.colEnv i col (RefusalFieldSource.lineEnv i line (("$assignmentRhs288",u32 refusal)::sourceEnv i refusal line col))

theorem source_exec (a : EntryInput) (st : State) (i refusal line col : Nat) (index : i < 20) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals keep lengths)
      LaserFragment.fn_935.locals keep lengths (sourceEnv i refusal line col,st) source =
      .ok ((finalSourceEnv i refusal line col,refusalModel a st i refusal line col),none) := by
  have first := RefusalFieldSource.id_exec a st i refusal (sourceEnv i refusal line col) index
    (by simp [sourceEnv,read_cons]) (by simp [sourceEnv,read_cons])
  have second := RefusalFieldSource.line_exec a (idModel a st i refusal) i line
    (("$assignmentRhs288",u32 refusal)::sourceEnv i refusal line col) index
    (by simp [sourceEnv,read_cons]) (by simp [sourceEnv,read_cons])
  have third := RefusalFieldSource.col_exec a (lineModel a (idModel a st i refusal) i line) i col
    (RefusalFieldSource.lineEnv i line (("$assignmentRhs288",u32 refusal)::sourceEnv i refusal line col)) index
    (by simp [RefusalFieldSource.lineEnv,read_cons])
    (by simp [RefusalFieldSource.lineEnv,sourceEnv,read_cons])
    (by simp [RefusalFieldSource.lineEnv,sourceEnv,read_cons])
  unfold source
  rw [execTracked,first]
  simp only [Bind.bind,Except.bind]
  rw [execTracked,second]
  simpa only [Bind.bind,Except.bind,refusalModel,finalSourceEnv] using third

theorem literal_exec (a : EntryInput) (st : State) (i refusal line col : Nat) (index : i < 20) :
    execTracked (memoryAtom (lookup a) shapeRoot.locals keep lengths)
      shapeRoot.locals keep lengths (literalEnv i refusal line col,st) literal =
      .ok ((literalEnv i refusal line col,refusalModel a st i refusal line col),none) := by
  have first := RefusalFieldCode.id_exec a st i refusal (literalEnv i refusal line col) index
    (by simp [literalEnv,read_cons]) (by simp [literalEnv,read_cons])
  have second := RefusalFieldCode.line_exec a (idModel a st i refusal) i line
    (literalEnv i refusal line col) index (by simp [literalEnv,read_cons]) (by simp [literalEnv,read_cons])
  have third := RefusalFieldCode.col_exec a (lineModel a (idModel a st i refusal) i line) i col
    (literalEnv i refusal line col) index (by simp [literalEnv,read_cons])
    (by simp [literalEnv,read_cons]) (by simp [literalEnv,read_cons])
  unfold literal
  rw [execTracked,first]
  simp only [Bind.bind,Except.bind]
  rw [execTracked,second]
  simpa only [Bind.bind,Except.bind,refusalModel] using third

theorem model_equal (before : PublicEqual (Public a) c d) (i refusal line col : Nat) :
    PublicEqual (Public a)
      {c with state := refusalModel a c.state i refusal line col}
      {d with state := refusalModel a d.state i refusal line col} := by
  have first := StoreLockstep.store_public_equal before (areaBuffer a .refs) (areaBuffer a .refs)
    (refField "id" 0) (address a .refs i 0) (u32 refusal) ⟨"lexer.lsr",300,7,[]⟩ ⟨"lexer.lsr",300,7,[]⟩
  have second := StoreLockstep.store_public_equal first (areaBuffer a .refs) (areaBuffer a .refs)
    (refField "line" 4) (address a .refs i 4) (u32 line) ⟨"lexer.lsr",301,7,[]⟩ ⟨"lexer.lsr",301,7,[]⟩
  have third := StoreLockstep.store_public_equal second (areaBuffer a .refs) (areaBuffer a .refs)
    (refField "col" 8) (address a .refs i 8) (u32 col) ⟨"lexer.lsr",302,7,[]⟩ ⟨"lexer.lsr",302,7,[]⟩
  exact third

theorem replay (a : EntryInput) (c d : Config) (i refusal line col : Nat) (index : i < 20)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (pair : Stages.StatePair a (.recovery base) c d)
    (inputsF : Inputs c (sourceEnv i refusal line col)) (inputsV : Inputs d (literalEnv i refusal line col)) :
    ∃ t u, Checked lexerS3 a source c .normal [] t ∧ Checked shapeProgram a literal d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (refWrites a i) ∧ Effect shapeRoot d u (refWrites a i) ∧
      Stages.StatePair a (.recovery base) t u ∧ Keeps keep c t ∧ Keeps keep d u ∧
      StoreRelation c keep t.frame t.state (refusalModel a c.state i refusal line col) ∧
      StoreRelation d keep u.frame u.state (refusalModel a d.state i refusal line col) := by
  obtain ⟨t,checkedF,frameF,relF,agreeF⟩ := execMemory_sound lexerS3 a c (lookup a)
    (lookup_sound buffers) c live.shape live.distinct (agrees_hoare inputsF)
    (storeRelation_refl c keep) (lengths_sound buffers) (source_exec a c.state i refusal line col index)
  obtain ⟨u,checkedV,frameV,relV,agreeV⟩ := execMemory_sound shapeProgram a d (lookup a)
    (RecordMemoryLockstep.variant_lookup buffers pair) d pair.live.shape pair.live.distinct (agrees_hoare inputsV)
    (storeRelation_refl d keep) (CopyReplay.variant_lengths buffers pair) (literal_exec a d.state i refusal line col index)
  have paramsV : ∀ name ∈ shapeRoot.params.flatMap paramNames, name ∈ keep := by
    have same : shapeRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]
    exact keep_params
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have effectF := Recovery.effect_of_model live callersF (CopyReplay.params_relation relF keep_params) (refusal_bytes buffers index c.state)
  have effectV := Recovery.effect_of_model pair.live callersV (CopyReplay.params_relation relV paramsV) (refusal_bytes buffers index d.state)
  have keptF : Keeps keep c t := by
    intro name member
    simpa only [Frame.read,frameF] using relF.2.1.2.2.2.2.2 name member
  have keptV : Keeps keep d u := by
    intro name member
    simpa only [Frame.read,frameV] using relV.2.1.2.2.2.2.2 name member
  have bytes : PublicEqual (Public a) t u := by
    have models := model_equal pair.memory i refusal line col
    intro addr member
    obtain ⟨memory,initialized⟩ := models addr member
    exact ⟨(congrFun relF.2.2.1 addr).trans (memory.trans (congrFun relV.2.2.1 addr).symm),
      (congrFun relF.2.2.2.1 addr).trans (initialized.trans (congrFun relV.2.2.2.1 addr).symm)⟩
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,
    AttributeStep.paired_after pair _ effectF effectV bytes keptF keptV,keptF,keptV,relF,relV⟩

#print axioms replay
end S4Shape.V2.RootMemory.RefusalFields
