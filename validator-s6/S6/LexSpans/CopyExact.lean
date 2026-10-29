import S6.LexSpans.Entry
import Validator.Showcase.LexerCore.RootSnapshot.CopyBody

/-!
[inferred] Expose the exact memory model already checked by S3's finite copy
certificate. This retains every byte and initialized bit, including padding.
-- @ref LLP 0002.003.001#8-the-s6-pilot — pair saved/live Level copies with exact heap updates.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem copy_body_exact (a : EntryInput) (c : Config) (i count paid : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid) (copied : CopiedPrefix a c i)
    (inside : i < count) (cap : count ≤ 5793)
    (inputs : Inputs c (("j@6629",u64 i)::copyHeaderEnv i count)) :
    ∃ t, Checked lexerS3 a copyBody c .normal [] t ∧
      LiveFrame LaserFragment.fn_935 t ∧ Effect LaserFragment.fn_935 c t (SavedWrites a) ∧
      Keeps keep c t ∧ IndentStack a t a.scratch count paid ∧ CopiedPrefix a t (i+1) ∧
      Inputs t (copyHeaderEnv (i+1) count) ∧
      t.state.mem = (copyModel a c.state i).mem ∧
      t.state.initialized = (copyModel a c.state i).initialized := by
  let env := ("j@6629",u64 i)::copyHeaderEnv i count
  have agree : Symbolic.Agrees c.frame c.state env := by
    simpa only [Symbolic.Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputs
  have initialized := copy_reads_initialized stack.2.2.2.1 inside
  have run := copy_body_exec a c.state i env (by omega) (by rfl)
    (by simp [env,copyHeaderEnv,sym_read_cons]) initialized.1 initialized.2
  obtain ⟨t,checked,frame,rel,agrees⟩ := execReadStores_sound lexerS3 a c (copyLookup a)
    (copy_lookup_sound buffers) c live.shape live.distinct agree (storeRelation_refl c keep)
    (copy_lengths buffers) run
  have rel' : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state (copyModel a c.state i) := by
    refine ⟨rel.1,?_,rel.2.2⟩
    have localEffect := rel.2.1
    exact ⟨localEffect.1,localEffect.2.1,localEffect.2.2.1,localEffect.2.2.2.1,
      localEffect.2.2.2.2.1,fun n hn => localEffect.2.2.2.2.2 n (copy_keep_params n hn)⟩
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have narrow := effect_of_storeRelation live frame callers rel' (copyModel_effect buffers c.state i (by omega))
  have effect : Effect LaserFragment.fn_935 c t (SavedWrites a) := narrow.weaken (fun _ h => copy_writes_saved (by omega) h)
  have sameLive : ∀ j, j < count → levelIndent t a.scratch j = levelIndent c a.scratch j :=
    fun j hj => live_indent_after_saved buffers effect (by omega)
  refine ⟨t,?_,Split.live_after live effect,effect,?_,live_stack_after_saved buffers effect stack,?_,?_,rel.2.2.1,rel.2.2.2.1⟩
  · rw [copy_body_code]
    exact checked
  · intro n hn
    have hr := rel.2.1.2.2.2.2.2 n hn
    simpa only [Frame.read,frame] using hr
  · constructor
    · intro j hj k hk
      by_cases earlier : j < i
      · exact effect.2.2.2.2.2.1 _ (copied.1 j earlier k hk)
      · have eq : j = i := by omega
        subst j
        rw [rel.2.2.2.1]
        exact copyModel_initialized buffers c.state i (by omega) k hk
    · intro j hj
      by_cases earlier : j < i
      · have prior : levelIndent t (savedBase a) j = levelIndent c (savedBase a) j := by
          unfold levelIndent
          rw [rel.2.2.1,copyModel_prior_indent buffers c.state i j (by omega) earlier]
        exact prior.trans ((copied.2 j earlier).trans (sameLive j (by omega)).symm)
      · have eq : j = i := by omega
        subst j
        have newest : levelIndent t (savedBase a) i = levelIndent c a.scratch i := by
          unfold levelIndent
          rw [rel.2.2.1]
          exact copyModel_indent buffers c.state i (by omega)
        exact newest.trans (sameLive i inside).symm
  · intro nv hn
    apply agrees
    simp only [copyHeaderEnv,List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | rfl | rfl
    all_goals simp [copyEnvAfter,env,copyHeaderEnv,sym_read_cons]

#print axioms copy_body_exact
end S6.LexSpans
