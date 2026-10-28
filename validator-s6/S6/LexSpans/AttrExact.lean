import S6.LexSpans.ClearBodyJoint
import Validator.Showcase.LexerCore.RootStructural.AttributeChecks

/-! [inferred] Finite induction for the actual attribute-clear loop.
-- @ref LLP 0002.003.001#8-the-s6-pilot — expose exact successful-line clear-body memory.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem attr_body_exact (a : EntryInput) (c : Config) (i count : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (inside : i < count) (cap : count ≤ 5793)
    (inputs : Inputs c (("j@8550",u64 i)::headerEnv i count)) :
    ∃ t, Checked lexerS3 a attrBody c .normal [] t ∧
      LiveFrame LaserFragment.fn_935 t ∧ Effect LaserFragment.fn_935 c t (AttrWrites a) ∧
      Keeps keep c t ∧ Inputs t (headerEnv (i+1) count) ∧
      t.state.mem = (storedState c.state (levelBuffer a) attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩).mem ∧
      t.state.initialized = (storedState c.state (levelBuffer a) attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩).initialized := by
  let env := ("j@8550",u64 i)::headerEnv i count
  have agree : Symbolic.Agrees c.frame c.state env := by
    simpa only [Symbolic.Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputs
  have run := attr_body_exec a c.state i env (by omega) (by rfl)
    (by simp [env,headerEnv,sym_read_cons])
  obtain ⟨t,checked,frame,rel,agrees⟩ := execStores_sound lexerS3 a c (attrLookup a)
    (attr_lookup_sound buffers) c live.shape live.distinct agree (storeRelation_refl c keep)
    (level_lengths buffers) run
  have rel' : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state
      (storedState c.state (levelBuffer a) attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩) := by
    refine ⟨rel.1,?_,rel.2.2⟩
    have localEffect := rel.2.1
    exact ⟨localEffect.1,localEffect.2.1,localEffect.2.2.1,localEffect.2.2.2.1,
      localEffect.2.2.2.2.1,fun n hn => localEffect.2.2.2.2.2 n (keep_params n hn)⟩
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect := effect_of_storeRelation live frame callers rel'
    (attr_byteEffect a c.state i (by omega) (level_nowrap buffers) ⟨"lexer.lsr",311,11,[]⟩)
  refine ⟨t,checked,Split.live_after live effect,effect,?_,?_,rel.2.2.1,rel.2.2.2.1⟩
  · intro n hn
    have hr := rel.2.1.2.2.2.2.2 n hn
    simpa only [Frame.read,frame] using hr
  · intro nv hn
    simp only [headerEnv,List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | rfl | rfl
    all_goals apply agrees
    all_goals simp [bodyEnv,env,headerEnv,sym_read_cons]


#print axioms attr_body_exact
end S6.LexSpans
