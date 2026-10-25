import Validator.Showcase.FragmentV1Rules.ControlRead

/-!
[inferred] Return-aware use of frozen summaries; allocation is kept explicit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — summaries compose through actual call transitions.
-/
namespace Validator.Showcase.FragmentV1.Hoare

/-- A summary's returned post alone does not constrain its continuation. -/
def PendingReturn (vs : List Value) (c : Config) : Prop :=
  ∃ es rest, c.todo = .stmt (.ret es) :: rest ∧ evalList c.frame c.state es = .ok vs

theorem with_pending_return
    (h : Triple p a pre body ⟨(fun _ => False), post, (fun _ => False), (fun _ => False)⟩) :
    Triple p a pre body ⟨(fun _ => False), (fun vs c => post vs c ∧ PendingReturn vs c),
      (fun _ => False), (fun _ => False)⟩ := by
  intro c hc
  obtain ⟨exit_,vs,t,n,seg,hpost,hs,hm⟩ := h c hc
  cases exit_ <;> simp only [Posts.at] at hpost
  case returned =>
    refine ⟨.returned,vs,t,n,seg,⟨hpost,?_⟩,hs,hm⟩
    cases seg with
    | returned path pending scope values => exact ⟨_,_,pending,values⟩

theorem step_pending_return (h : PendingReturn vs c)
    (ret : returnValues c vs = .ok (.next t)) : step p c = .next t := by
  obtain ⟨es,rest,htodo,heval⟩ := h
  have ret' : returnValues {c with todo := rest} vs = .ok (.next t) := by
    cases hc : c.callers with
    | nil =>
      simp only [returnValues,hc] at ret
      split at ret <;> simp_all [Pure.pure,Except.pure,Bind.bind,Except.bind]
    | cons caller rest' => simpa only [returnValues,hc] using ret
  simp only [step,perform,htodo,performStmt,heval,Bind.bind,Except.bind,ret']

/-- Read-only memory footprint allowing nested calls to allocate fresh cells. -/
structure AllocReadEffect (readonly : List Name) (f : Frame) (s t : State) : Prop where
  grows : s.nextCell ≤ t.nextCell
  memory : t.mem = s.mem
  initialized : t.initialized = s.initialized
  outside : ∀ cell, cell < s.nextCell → (∀ b ∈ f.bindings, b.cell ≠ cell) →
    t.cells cell = s.cells cell
  params : ∀ name ∈ readonly, f.read t name = f.read s name
  fresh : (∀ b ∈ f.bindings, b.cell < s.nextCell) →
    (∀ cell, s.nextCell ≤ cell → s.cells cell = none) →
    ∀ cell, t.nextCell ≤ cell → t.cells cell = none
  reads : ∃ delta, t.accesses = delta ++ s.accesses ∧ ∀ e ∈ delta, e.write = true → e.bytes = 0

namespace AllocReadEffect

theorem of_read (h : ReadEffect readonly f s t) : AllocReadEffect readonly f s t := by
  refine ⟨Nat.le_of_eq h.1.1.symm,h.1.2.1,h.1.2.2.1,
    (fun cell _ outside => h.1.2.2.2.2.1 cell outside),h.1.2.2.2.2.2,?_,?_⟩
  · intro bound fresh cell hc
    rw [h.1.1] at hc
    rw [h.1.2.2.2.2.1 cell (by intro b hb; have := bound b hb; omega)]
    exact fresh cell hc
  · obtain ⟨delta,hd,hr⟩ := h.2
    refine ⟨delta,hd,?_⟩
    intro e he hw
    have := hr e he
    simp_all

theorem localUpdate (h : LocalEffect f readonly s t) : AllocReadEffect readonly f s t :=
  of_read (ReadEffect.localUpdate h)

theorem refl (f : Frame) (readonly : List Name) (s : State) : AllocReadEffect readonly f s s :=
  localUpdate (LocalEffect.refl f readonly s)

theorem trans (h : AllocReadEffect readonly f s t) (k : AllocReadEffect readonly f t u) :
    AllocReadEffect readonly f s u := by
  refine ⟨Nat.le_trans h.grows k.grows,k.memory.trans h.memory,k.initialized.trans h.initialized,
    (fun cell hc ho => (k.outside cell (Nat.lt_of_lt_of_le hc h.grows) ho).trans (h.outside cell hc ho)),
    (fun name hn => (k.params name hn).trans (h.params name hn)),?_,?_⟩
  · intro bound fresh
    exact k.fresh (fun b hb => Nat.lt_of_lt_of_le (bound b hb) h.grows) (h.fresh bound fresh)
  · obtain ⟨ds,hs,hrs⟩ := h.reads
    obtain ⟨dt,ht,hrt⟩ := k.reads
    refine ⟨dt++ds,by simp [ht,hs,List.append_assoc],?_⟩
    intro e he
    exact (List.mem_append.mp he).elim (hrt e) (hrs e)

end AllocReadEffect

theorem allocReadEffectSystem (readonly : List Name) : Symbolic.EffectSystem readonly (AllocReadEffect readonly) :=
  ⟨AllocReadEffect.localUpdate,AllocReadEffect.trans⟩

#print axioms with_pending_return
#print axioms step_pending_return
end Validator.Showcase.FragmentV1.Hoare
