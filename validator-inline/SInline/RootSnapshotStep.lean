import SInline.RootSnapshotModel
import SInline.StoreEffects

-- @ref LLP 0002.003#118-s4-the-route — extend the frozen initialized snapshot prefix after the same paired record-copy iteration.
namespace SInline.RootSnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem params_relation {c t : Config} {fn : Function} {model : Showcase.FragmentV1.State} (rel : StoreRelation c keep t.frame t.state model)
    (params : ∀ name ∈ fn.params.flatMap paramNames, name ∈ keep) :
    StoreRelation c (fn.params.flatMap paramNames) t.frame t.state model := by
  have h := rel.2.1
  exact ⟨rel.1,⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,fun n hn => h.2.2.2.2.2 n (params n hn)⟩,rel.2.2⟩

theorem body_replay (a : EntryInput) (c d : Config) (i count paid : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (stack : IndentStack a c a.scratch count paid) (copied : CopiedPrefix a c i)
    (inside : i < count) (cap : count ≤ 5793)
    (inputsF : Inputs c (("j@6629",u64 i)::copyHeaderEnv i count))
    (inputsV : Inputs d (("j@6629",u64 i)::headerV i count)) :
    ∃ t u, Checked lexerS3 a copyBody c .normal [] t ∧ Checked inlineProgram a SnapshotCopy.body d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (SavedWrites a) ∧ Effect inlineRoot d u (SavedWrites a) ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ IndentStack a t a.scratch count paid ∧ CopiedPrefix a t (i+1) ∧
      Keeps keep c t ∧ Keeps keep d u ∧ Inputs t (copyHeaderEnv (i+1) count) ∧ Inputs u (headerV (i+1) count) := by
  let env := ("j@6629",u64 i)::copyHeaderEnv i count
  let envV := ("j@6629",u64 i)::headerV i count
  have index : i < 5793 := by omega
  have initialized := copy_reads_initialized stack.2.2.2.1 inside
  have publicInit := RecordByteLockstep.initialized buffers pair.memory .levels i 0 8 index (by decide +kernel)
  have initIndentV : initializedRange d.state (levelAddress a false i 0) 8 = true := publicInit.symm.trans initialized.1
  have modelPair := indent_equal buffers pair.memory index
  have publicAttr := RecordByteLockstep.initialized buffers modelPair .levels i 8 1 index (by decide +kernel)
  have initAttrV : initializedRange (copyIndent a d.state i) (levelAddress a false i 8) 1 = true := publicAttr.symm.trans initialized.2
  have execF := copy_body_exec a c.state i env index (by rfl)
    (by simp [env,copyHeaderEnv,sym_read_cons]) initialized.1 initialized.2
  have execV := body_exec a d.state i envV index (by rfl)
    (by simp [envV,headerV,sym_read_cons]) initIndentV initAttrV
  have agreeF : Agrees c.frame c.state env := by
    simpa only [Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputsF
  have agreeV : Agrees d.frame d.state envV := by
    simpa only [Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputsV
  obtain ⟨t,checkedF,frameF,relF,afterF⟩ := execReadStores_sound lexerS3 a c (copyLookup a)
    (copy_lookup_sound buffers) c live.shape live.distinct agreeF (storeRelation_refl c keep) (copy_lengths buffers) execF
  obtain ⟨u,checkedV,frameV,relV,afterV⟩ := execReadStores_sound inlineProgram a d (copyLookup a)
    (variant_lookup buffers pair) d liveV.shape liveV.distinct agreeV (storeRelation_refl d keep) (variant_lengths buffers pair) execV
  have checkedF' : Checked lexerS3 a copyBody c .normal [] t := by rw [copy_body_code]; exact checkedF
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have paramsV : ∀ name ∈ inlineRoot.params.flatMap paramNames, name ∈ keep := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact copy_keep_params
  have narrowF := effect_of_storeRelation live frameF callersF (params_relation relF copy_keep_params) (copyModel_effect buffers c.state i index)
  have narrowV : Effect inlineRoot d u (CopyWrites a i) := StoreEffects.effect liveV callersV relV
    (copyModel_effect buffers d.state i index) (fun name member _ => paramsV name member)
  have effectF := narrowF.weaken (fun _ h => copy_writes_saved index h)
  have effectV := narrowV.weaken (fun _ h => copy_writes_saved index h)
  have keptF : Keeps keep c t := fun name member => by
    simpa only [Frame.read,frameF] using relF.2.1.2.2.2.2.2 name member
  have keptV : Keeps keep d u := fun name member => by
    simpa only [Frame.read,frameV] using relV.2.1.2.2.2.2.2 name member
  have bytes : PublicEqual (Public a) t u := by
    have models := iteration_equal buffers pair.memory index
    intro addr member
    obtain ⟨memory,initialized⟩ := models addr member
    exact ⟨(congrFun relF.2.2.1 addr).trans (memory.trans (congrFun relV.2.2.1 addr).symm),
      (congrFun relF.2.2.2.1 addr).trans (initialized.trans (congrFun relV.2.2.2.1 addr).symm)⟩
  have sameLive : ∀ j, j < count → levelIndent t a.scratch j = levelIndent c a.scratch j :=
    fun j hj => live_indent_after_saved buffers effectF (by omega)
  have copied' : CopiedPrefix a t (i+1) := by
    constructor
    · intro j hj k hk
      by_cases earlier : j < i
      · exact effectF.2.2.2.2.2.1 _ (copied.1 j earlier k hk)
      · have eq : j = i := by omega
        subst j
        rw [relF.2.2.2.1]
        exact copyModel_initialized buffers c.state i index k hk
    · intro j hj
      by_cases earlier : j < i
      · have prior : levelIndent t (savedBase a) j = levelIndent c (savedBase a) j := by
          unfold levelIndent
          rw [relF.2.2.1,copyModel_prior_indent buffers c.state i j index earlier]
        exact prior.trans ((copied.2 j earlier).trans (sameLive j (by omega)).symm)
      · have eq : j = i := by omega
        subst j
        have newest : levelIndent t (savedBase a) i = levelIndent c a.scratch i := by
          unfold levelIndent
          rw [relF.2.2.1]
          exact copyModel_indent buffers c.state i index
        exact newest.trans (sameLive i inside).symm
  refine ⟨t,u,checkedF',checkedV,effectF,effectV,RootStageBlocks.paired_after pair liveV effectF effectV bytes keptF keptV,
    live_stack_after_saved buffers effectF stack,copied',keptF,keptV,?_,?_⟩
  · intro nv member
    apply afterF
    simp only [copyHeaderEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> simp [copyEnvAfter,env,copyHeaderEnv,sym_read_cons]
  · intro nv member
    apply afterV
    simp only [headerV,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> simp [bodyOut,envV,headerV,sym_read_cons]

#print axioms body_replay
end SInline.RootSnapshotCopy
