import Validator.Showcase.LexerCore.Rules.ControlRead

/-!
[inferred] Adapted from C1's in-progress rules (read 2026-10-25), for later deduplication.
[inferred] Finite read-only paths and well-founded loop composition. Every
iteration must prove its actual annotation and guard transitions. The rank is
proof-side data; this rule never assumes a successful run or a fuel bound.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structured loops and nearest exits.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

def ReadPath (p : Program) (a : EntryInput) (readonly : List Name) (c t : Config) : Prop :=
  ∃ n, Steps p n c t ∧ AccessSafe p a n c ∧ ImmutablePreserved p a c.state.mem t.state.mem ∧
    t.frame = c.frame ∧ t.callers = c.callers ∧ ReadEffect readonly c.frame c.state t.state

theorem ReadPath.refl (p : Program) (a : EntryInput) (readonly : List Name) (c : Config) :
    ReadPath p a readonly c c := by
  exact ⟨0,.refl _,trivial,immutable_refl p a _,rfl,rfl,
    ReadEffect.localUpdate (LocalEffect.refl _ _ _)⟩

theorem ReadPath.trans (h : ReadPath p a readonly c t) (k : ReadPath p a readonly t u) :
    ReadPath p a readonly c u := by
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := h
  obtain ⟨m,kp,ks,km,kf,kc,ke⟩ := k
  exact ⟨n+m,hp.trans kp,access_safe_append hp hs ks,immutable_trans hm km,kf.trans hf,
    kc.trans hc,he.trans (by simpa only [hf] using ke)⟩

/-- Administrative steps may alter the continuation, but no byte or cell state. -/
theorem ReadPath.todoStep (p : Program) (a : EntryInput) (readonly : List Name) (c : Config)
    (h : step p c = .next { c with todo := todo }) :
    ReadPath p a readonly c { c with todo := todo } := by
  refine ⟨1,.single h,?_,immutable_refl p a _,rfl,rfl,
    ReadEffect.localUpdate (LocalEffect.refl _ _ _)⟩
  simp only [AccessSafe,h]
  exact ⟨Or.inl rfl,trivial⟩

theorem Checked.readPath (h : Checked p a stmt c exit_ vs t) (frame : t.frame = c.frame)
    (effect : ReadEffect readonly c.frame c.state t.state) :
    ReadPath p a readonly { c with todo := .stmt stmt :: c.todo } t := by
  have callers : t.callers = c.callers := by cases h.segment <;> assumption
  exact ⟨h.count,h.segment.path,h.safe,h.immutable,frame,callers,effect⟩

/-- A scope-local path may stop at a loop exit or an enclosing pending return;
the post predicate chooses its exact boundary. -/
theorem ReadPath.by_rank (p : Program) (a : EntryInput) (readonly : List Name)
    (inv : Config → Prop) (rank : Config → Nat) (post : Config → Prop)
    (progress : ∀ c, inv c →
      (∃ t, ReadPath p a readonly c t ∧ post t) ∨
      ∃ t, ReadPath p a readonly c t ∧ inv t ∧ rank t < rank c) :
    ∀ c, inv c → ∃ t, ReadPath p a readonly c t ∧ post t := by
  suffices ∀ n c, rank c = n → inv c → ∃ t, ReadPath p a readonly c t ∧ post t by
    intro c hc; exact this (rank c) c rfl hc
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro c hr hc
    rcases progress c hc with done | ⟨middle,hpath,hinv,hlt⟩
    · exact done
    · obtain ⟨t,hpath',hpost⟩ := ih (rank middle) (by omega) middle rfl hinv
      exact ⟨t,hpath.trans hpath',hpost⟩

theorem checked_while_from_path (p : Program) (a : EntryInput) (c : Config) (cond : Expr)
    (path : ReadPath p a readonly
      { c with todo := .loopHead prep cond ann body none :: c.todo } t)
    (rest : t.todo = c.todo) : Checked p a (.while prep cond ann body) c .normal [] t := by
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := path
  refine ⟨n+1,.normal (.cons (step_while p c prep body cond ann) hp) rest hc,?_,hm⟩
  rw [AccessSafe,step_while]
  exact ⟨Or.inl rfl,hs⟩

#print axioms ReadPath.by_rank
#print axioms checked_while_from_path
end Validator.Showcase.FragmentV1.Hoare.CoreRules
