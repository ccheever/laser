import Validator.Showcase.FragmentV1Rules.Loops

/-!
[inferred] Safe paths compose while a separate invariant tracks cumulative byte effects.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finite checked loop paths.
-/
namespace Validator.Showcase.FragmentV1.Hoare

def SafePath (p : Program) (a : EntryInput) (c t : Config) : Prop :=
  ∃ n, Steps p n c t ∧ AccessSafe p a n c ∧ ImmutablePreserved p a c.state.mem t.state.mem ∧
    t.frame = c.frame ∧ t.callers = c.callers

theorem SafePath.trans (h : SafePath p a c t) (k : SafePath p a t u) : SafePath p a c u := by
  obtain ⟨n,hp,hs,hm,hf,hc⟩ := h
  obtain ⟨m,kp,ks,km,kf,kc⟩ := k
  exact ⟨n+m,hp.trans kp,access_safe_append hp hs ks,immutable_trans hm km,kf.trans hf,kc.trans hc⟩

theorem SafePath.todoStep (p : Program) (a : EntryInput) (c : Config)
    (h : step p c = .next {c with todo := todo}) : SafePath p a c {c with todo := todo} := by
  refine ⟨1,.single h,?_,immutable_refl p a _,rfl,rfl⟩
  simp only [AccessSafe,h]
  exact ⟨Or.inl rfl,trivial⟩

theorem Checked.safePath (h : Checked p a stmt c exit_ vs t) (frame : t.frame = c.frame) :
    SafePath p a {c with todo := .stmt stmt :: c.todo} t := by
  have callers : t.callers = c.callers := by cases h.segment <;> assumption
  exact ⟨h.count,h.segment.path,h.safe,h.immutable,frame,callers⟩

theorem SafePath.by_rank (p : Program) (a : EntryInput) (inv : Config → Prop) (rank : Config → Nat) (post : Config → Prop)
    (progress : ∀ c, inv c → (∃ t, SafePath p a c t ∧ post t) ∨ ∃ t, SafePath p a c t ∧ inv t ∧ rank t < rank c) :
    ∀ c, inv c → ∃ t, SafePath p a c t ∧ post t := by
  suffices ∀ n c, rank c = n → inv c → ∃ t, SafePath p a c t ∧ post t by
    intro c hc; exact this (rank c) c rfl hc
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro c hr hc
    rcases progress c hc with done | ⟨middle,path,inv',less⟩
    · exact done
    · obtain ⟨t,rest,post'⟩ := ih (rank middle) (by omega) middle rfl inv'
      exact ⟨t,path.trans rest,post'⟩

theorem Checked.pending_return (h : Checked p a stmt c .returned vs t) :
    ∃ es rest, t.todo = .stmt (.ret es) :: rest ∧ evalList t.frame t.state es = .ok vs := by
  cases h.segment with
  | returned path pending scope values => exact ⟨_,_,pending,values⟩

#print axioms SafePath.by_rank
end Validator.Showcase.FragmentV1.Hoare
