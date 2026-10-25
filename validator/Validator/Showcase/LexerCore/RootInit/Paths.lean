import Validator.Showcase.LexerCore.RootInit.Execute

/-!
[inferred] Lift the scalar and store certificates to actual finite root paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — task continuations and complete effects.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem unfold_seq (live : LiveFrame fn c)
    (todo : c.todo = .stmt (.seq l r) :: rest) :
    Path a c {c with todo := .stmt l :: .stmt r :: rest} := by
  apply Split.Path.todoStep a live
  simp only [step,perform,todo,performStmt]
  rfl

theorem scalar_path (live : LiveFrame fn c) (buf : RootBuffers a c)
    (agree : Symbolic.Agrees c.frame c.state initialEnv)
    (executed : Symbolic.exec fn.locals (fn.params.flatMap paramNames) (lengths a) initialEnv stmt =
      .ok (finalEnv,none)) (todo : c.todo = .stmt stmt :: rest) :
    ∃ t, Path a c t ∧ LiveFrame fn t ∧ RootBuffers a t ∧
      Symbolic.Agrees t.frame t.state finalEnv ∧ t.todo = rest ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,eff,agrees⟩ := Symbolic.exec_sound lexerS3 a stmt d
    live.shape live.distinct agree (lengths_sound buf) executed
  have readPath := checked.readPath frame (ReadEffect.localUpdate eff)
  have path : Path a c t := by
    have path : Path a {c with todo := .stmt stmt :: rest} t := Split.Path.of_read (Split.live_todo live (.stmt stmt :: rest)) readPath
    simpa only [d,Split.restore_todo todo] using path
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have todo' : t.todo = rest := by cases checked.segment <;> assumption
  have bytes : t.state.mem = c.state.mem := eff.2.1
  have init : t.state.initialized = c.state.initialized := eff.2.2.1
  exact ⟨t,path,Split.live_after live path.effect,
    ⟨context_of_same_bytes buf.1 frame bytes init,by rw [frame]; exact buf.2⟩,
    agrees,todo',bytes,init⟩

theorem stores_path (live : LiveFrame fn c) (buf : RootBuffers a c)
    (agree : Symbolic.Agrees c.frame c.state (resultEnv a))
    (todo : c.todo = .stmt stores :: rest) :
    ∃ t, Path a c t ∧ LiveFrame fn t ∧ RootBuffers a t ∧
      Symbolic.Agrees t.frame t.state (storesEnv a) ∧ t.todo = rest ∧
      LevelPrefix t a.scratch 1 ∧ levelIndent t a.scratch 0 = 0 := by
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
  refine ⟨t,path,Split.live_after live path.effect,buf',agrees,todo',?_,?_⟩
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

#print axioms scalar_path
#print axioms stores_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
