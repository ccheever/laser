import Validator.Showcase.LexerCore.Effects
import Validator.Showcase.LexerCore.Rules.Loops

/-!+[inferred] Finite safe paths with the caller's complete effect, shared only by
the two composition proofs. No successful-execution premise is hidden here.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose bounded writes and initialized accesses.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Split
open Hoare Hoare.CoreRules

theorem self_todo (c : Config) : { c with todo := c.todo } = c := by cases c; rfl

theorem restore_todo {c : Config} {todo : List Task} (h : c.todo = todo) : { c with todo := todo } = c := by
  cases c
  cases h
  rfl

theorem live_todo (live : LiveFrame fn c) (todo : List Task) :
    LiveFrame fn { c with todo := todo } := live.after rfl rfl (Nat.le_refl _) live.fresh

def Path (a : EntryInput) (fn : Function) (writes : Addr → Prop)
    (mutable : List Name) (c t : Config) : Prop :=
  ∃ count, Steps lexerS3 count c t ∧ AccessSafe lexerS3 a count c ∧
    ImmutablePreserved lexerS3 a c.state.mem t.state.mem ∧
    Effect fn c t writes mutable

noncomputable def Path.count (h : Path a fn writes mutable c t) : Nat := h.choose
theorem Path.steps (h : Path a fn writes mutable c t) :
    Steps lexerS3 h.count c t := h.choose_spec.1
theorem Path.safe (h : Path a fn writes mutable c t) :
    AccessSafe lexerS3 a h.count c := h.choose_spec.2.1
theorem Path.immutable (h : Path a fn writes mutable c t) :
    ImmutablePreserved lexerS3 a c.state.mem t.state.mem := h.choose_spec.2.2.1
theorem Path.effect (h : Path a fn writes mutable c t) :
    Effect fn c t writes mutable := h.choose_spec.2.2.2

theorem Path.trans (h : Path a fn writes mutable c t)
    (k : Path a fn writes mutable t u) : Path a fn writes mutable c u := by
  obtain ⟨n,hp,hs,hm,he⟩ := h
  obtain ⟨m,kp,ks,km,ke⟩ := k
  exact ⟨n+m,hp.trans kp,access_safe_append hp hs ks,immutable_trans hm km,he.trans ke⟩

theorem effect_refl (live : LiveFrame fn c) : Effect fn c c writes mutable := by
  exact ((effect_of_local live rfl rfl (LocalEffect.refl _ _ _)).weaken
    (fun _ h => False.elim h)).allow_mutable (by simp)

theorem Path.refl (a : EntryInput) (live : LiveFrame fn c) :
    Path a fn writes mutable c c :=
  ⟨0,.refl _,trivial,immutable_refl _ _ _,effect_refl live⟩

theorem Path.todoStep (a : EntryInput) (live : LiveFrame fn c)
    (h : step lexerS3 c = .next { c with todo := todo }) :
    Path a fn writes mutable c { c with todo := todo } := by
  refine ⟨1,.single h,?_,immutable_refl _ _ _,?_⟩
  · simp only [AccessSafe,h]
    exact ⟨Or.inl rfl,trivial⟩
  · exact effect_refl (c := c) live

theorem Path.of_read (live : LiveFrame fn c)
    (h : ReadPath lexerS3 a (fn.params.flatMap paramNames) c t) :
    Path a fn writes mutable c t := by
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := h
  exact ⟨n,hp,hs,hm,((effect_of_read live hf hc he).weaken
    (fun _ h => False.elim h)).allow_mutable (by simp)⟩

theorem live_after (live : LiveFrame fn c) (h : Effect fn c t writes mutable) :
    LiveFrame fn t := live.after h.1 h.2.1 h.2.2.1 h.2.2.2.1

end Validator.Showcase.FragmentV1.Lexer.Split
