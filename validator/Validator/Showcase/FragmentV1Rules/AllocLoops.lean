import Validator.Showcase.FragmentV1Rules.SummaryCalls

/-!+[inferred] Finite read-only paths and well-founded loop composition. Every
iteration must prove its actual annotation and guard transitions. The rank is
proof-side data; this rule never assumes a successful run or a fuel bound.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structured loops and nearest exits.
-/
namespace Validator.Showcase.FragmentV1.Hoare

def AllocReadPath (p : Program) (a : EntryInput) (readonly : List Name) (c t : Config) : Prop :=
  ∃ n, Steps p n c t ∧ AccessSafe p a n c ∧ ImmutablePreserved p a c.state.mem t.state.mem ∧
    t.frame = c.frame ∧ t.callers = c.callers ∧ AllocReadEffect readonly c.frame c.state t.state

theorem AllocReadPath.refl (p : Program) (a : EntryInput) (readonly : List Name) (c : Config) :
    AllocReadPath p a readonly c c := by
  exact ⟨0,.refl _,trivial,immutable_refl p a _,rfl,rfl,
    AllocReadEffect.localUpdate (LocalEffect.refl _ _ _)⟩

theorem AllocReadPath.trans (h : AllocReadPath p a readonly c t) (k : AllocReadPath p a readonly t u) :
    AllocReadPath p a readonly c u := by
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := h
  obtain ⟨m,kp,ks,km,kf,kc,ke⟩ := k
  exact ⟨n+m,hp.trans kp,access_safe_append hp hs ks,immutable_trans hm km,kf.trans hf,
    kc.trans hc,he.trans (by simpa only [hf] using ke)⟩

/-- Administrative steps may alter the continuation, but no byte or cell state. -/
theorem AllocReadPath.todoStep (p : Program) (a : EntryInput) (readonly : List Name) (c : Config)
    (h : step p c = .next { c with todo := todo }) :
    AllocReadPath p a readonly c { c with todo := todo } := by
  refine ⟨1,.single h,?_,immutable_refl p a _,rfl,rfl,
    AllocReadEffect.localUpdate (LocalEffect.refl _ _ _)⟩
  simp only [AccessSafe,h]
  exact ⟨Or.inl rfl,trivial⟩

theorem Checked.allocReadPath (h : Checked p a stmt c exit_ vs t) (frame : t.frame = c.frame)
    (effect : AllocReadEffect readonly c.frame c.state t.state) :
    AllocReadPath p a readonly { c with todo := .stmt stmt :: c.todo } t := by
  have callers : t.callers = c.callers := by cases h.segment <;> assumption
  exact ⟨h.count,h.segment.path,h.safe,h.immutable,frame,callers,effect⟩

/-- A scope-local path may stop at a loop exit or an enclosing pending return;
the post predicate chooses its exact boundary. -/
theorem AllocReadPath.by_rank (p : Program) (a : EntryInput) (readonly : List Name)
    (inv : Config → Prop) (rank : Config → Nat) (post : Config → Prop)
    (progress : ∀ c, inv c →
      (∃ t, AllocReadPath p a readonly c t ∧ post t) ∨
      ∃ t, AllocReadPath p a readonly c t ∧ inv t ∧ rank t < rank c) :
    ∀ c, inv c → ∃ t, AllocReadPath p a readonly c t ∧ post t := by
  suffices ∀ n c, rank c = n → inv c → ∃ t, AllocReadPath p a readonly c t ∧ post t by
    intro c hc; exact this (rank c) c rfl hc
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro c hr hc
    rcases progress c hc with done | ⟨middle,hpath,hinv,hlt⟩
    · exact done
    · obtain ⟨t,hpath',hpost⟩ := ih (rank middle) (by omega) middle rfl hinv
      exact ⟨t,hpath.trans hpath',hpost⟩

theorem checked_while_from_alloc_path (p : Program) (a : EntryInput) (c : Config) (cond : Expr)
    (path : AllocReadPath p a readonly
      { c with todo := .loopHead prep cond ann body none :: c.todo } t)
    (rest : t.todo = c.todo) : Checked p a (.while prep cond ann body) c .normal [] t := by
  obtain ⟨n,hp,hs,hm,hf,hc,he⟩ := path
  refine ⟨n+1,.normal (.cons (step_while p c prep body cond ann) hp) rest hc,?_,hm⟩
  rw [AccessSafe,step_while]
  exact ⟨Or.inl rfl,hs⟩

#print axioms AllocReadPath.by_rank
#print axioms checked_while_from_alloc_path
end Validator.Showcase.FragmentV1.Hoare
