import S6.LexSpans.Entry
import Validator.Showcase.LexerCore.RootInit.Paths

/-!
[inferred] Expose S3's exact initialization store model for byte-for-byte source
composition, including every unchanged padding byte and initialization bit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the complete store relation.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare.CoreRules RootSplit RootSplit.Init
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem ir_stores_exact (live : LiveFrame fn c) (buf : RootBuffers a c)
    (agree : Symbolic.Agrees c.frame c.state (resultEnv a))
    (todo : c.todo = .stmt stores :: rest) :
    ∃ t, Path a c t ∧ LiveFrame fn t ∧ RootBuffers a t ∧
      Symbolic.Agrees t.frame t.state (storesEnv a) ∧ t.todo = rest ∧
      LevelPrefix t a.scratch 1 ∧ levelIndent t a.scratch 0 = 0 ∧
      t.state.mem = (model a c.state).mem ∧ t.state.initialized = (model a c.state).initialized := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,rel,agrees⟩ := Hoare.execStores_sound (env := (resultEnv a,c.state)) lexerS3 a d
    (levelLookup a) (level_lookup_sound buf) d live.shape live.distinct agree
    (Hoare.storeRelation_refl d _) (lengths_sound buf) (stores_run a c.state)
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have todo' : t.todo = rest := by cases checked.segment <;> assumption
  have nowrap := level_nowrap buf
  have effect := store_effect (Split.live_todo live rest) callers rel (model_effect nowrap)
  have path : Path a c t := by
    have path : Path a {d with todo := .stmt stores :: d.todo} t :=
      ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,effect⟩
    simpa only [d,Split.restore_todo todo] using path
  have buf' : RootBuffers a t :=
    ⟨context_of_immutable buf.1 frame effect.2.2.2.2.2.1 checked.immutable,
      by rw [frame]; exact buf.2⟩
  refine ⟨t,path,Split.live_after live path.effect,buf',agrees,todo',?_,?_,rel.2.2.1,rel.2.2.2.1⟩
  · intro i hi j hj
    have iz : i = 0 := by omega
    subst i
    change t.state.initialized (a.scratch+BitVec.ofNat 64 (16*0+j)) = true
    rw [rel.2.2.2.1]
    simpa only [Nat.mul_zero,Nat.zero_add] using model_initialized (s := c.state) nowrap j hj
  · change (t.state.mem.readLE (a.scratch+BitVec.ofNat 64 (16*0)) 8 : BitVec 64).toNat = 0
    rw [rel.2.2.1]
    change ((model a c.state).mem.readLE (a.scratch+0) 8 : BitVec 64).toNat = 0
    exact (congrArg (fun address : Addr => ((model a c.state).mem.readLE address 8 : BitVec 64).toNat)
      (BitVec.add_zero a.scratch)).trans (model_indent (s := c.state) nowrap)


#print axioms ir_stores_exact
end S6.LexSpans
