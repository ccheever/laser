-- @ref LLP 0046.044.003#pass-experiment — one bit in a reverse sweep.
-- The relation contains exactly the dependencies passing this bit's
-- normal kill or exception mask. The row list can overapproximate them.
import Std

namespace PassLimit

structure Sweep (n : Nat) where
  input : Nat → Fin n → Prop
  uses : Fin n → Prop
  reads : Fin n → Fin n → Prop
  empty : ∀ i, ¬input 0 i
  step : ∀ t i, input (t+1) i ↔ uses i ∨
    ∃ j, reads i j ∧ input (if i < j then t+1 else t) j
  delayed : List (Fin n)
  covers : ∀ i j, reads i j → j ≤ i → i ∈ delayed

variable {n : Nat} (s : Sweep n)

def after (t : Nat) (i : Fin n) :=
  ∃ j, s.reads i j ∧ s.input (if i < j then t+1 else t) j

theorem persist (t : Nat) (i : Fin n) (h : s.input t i) : s.input (t+1) i := by
  cases t with
  | zero => exact False.elim (s.empty i h)
  | succ u =>
    rw [s.step]
    rcases (s.step u i).mp h with use | ⟨j,edge,bit⟩
    · exact Or.inl use
    refine Or.inr ⟨j,edge,?_⟩
    by_cases f : i < j
    · simp only [f, ite_true] at bit ⊢
      exact persist (u+1) j bit
    · simp only [f, ite_false] at bit ⊢
      exact persist u j bit
termination_by (t, n-i.val)
decreasing_by all_goals simp_wf; all_goals first | omega | left; omega | right; omega

theorem stays {t u : Nat} {i : Fin n} (le : t ≤ u) (h : s.input t i) : s.input u i := by
  induction le with
  | refl => exact h
  | step _ ih => exact persist s _ i ih

def fresh (t : Nat) (i : Fin n) := s.input (t+1) i ∧ ¬s.input t i

-- A first appearance in pass t+1 needs t different sources that
-- read a previous-pass value. In particular, count self-edges.
theorem causes (t : Nat) (i : Fin n) (h : fresh s t i) :
    ∃ xs : List (Fin n), xs.Nodup ∧ xs.length = t ∧
      ∀ x ∈ xs, x ∈ s.delayed ∧ ∃ u, 0 < u ∧ u ≤ t ∧ fresh s u x := by
  cases t with
  | zero => exact ⟨[],by simp⟩
  | succ u =>
    rcases (s.step (u+1) i).mp h.1 with use | ⟨j,edge,bit⟩
    · exact False.elim (h.2 ((s.step u i).mpr (.inl use)))
    have prev : ¬s.input (if i < j then u+1 else u) j :=
      fun old => h.2 ((s.step u i).mpr (.inr ⟨j,edge,old⟩))
    by_cases f : i < j
    · simp only [f, ite_true] at bit prev
      exact causes (u+1) j ⟨bit,prev⟩
    · simp only [f, ite_false] at bit prev
      obtain ⟨xs,distinct,len,all⟩ := causes u j ⟨bit,prev⟩
      have unseen : i ∉ xs := by
        intro mem
        obtain ⟨k,_,le,earlier⟩ := (all i mem).2
        exact h.2 (stays s (by omega : k+1 ≤ u+1) earlier.1)
      refine ⟨i::xs,List.nodup_cons.mpr ⟨unseen,distinct⟩,by simp [len],?_⟩
      intro x mem
      rcases List.mem_cons.mp mem with eq | old
      · subst x
        exact ⟨s.covers i j edge (by omega),u+1,by omega,Nat.le_refl _,h⟩
      obtain ⟨ok,k,pos,le,prior⟩ := all x old
      exact ⟨ok,k,pos,by omega,prior⟩
termination_by (t, n-i.val)
decreasing_by all_goals simp_wf; all_goals first | omega | left; omega | right; omega

private theorem fits {xs ys : List (Fin n)} (nd : xs.Nodup)
    (sub : ∀ x ∈ xs, x ∈ ys) : xs.length ≤ ys.length := by
  induction xs generalizing ys with
  | nil => simp
  | cons i xs ih =>
    obtain ⟨apart,tail⟩ := List.nodup_cons.mp nd
    have inY := sub i (by simp)
    have bound := ih (ys:=ys.erase i) tail (by
      intro j mem
      have ne : j ≠ i := by intro eq; exact apart (eq ▸ mem)
      exact (List.mem_erase_of_ne ne).mpr (sub j (by simp [mem])))
    rw [List.length_erase_of_mem inY] at bound
    have pos : 0 < ys.length := List.length_pos_of_mem inY
    simp only [List.length_cons]
    omega

theorem stable {t : Nat} (late : s.delayed.length < t) (i : Fin n) :
    s.input (t+1) i ↔ s.input t i := by
  refine ⟨fun bit => ?_, persist s t i⟩
  apply Classical.byContradiction
  intro old
  obtain ⟨xs,distinct,len,all⟩ := causes s t i ⟨bit,old⟩
  have := fits (ys:=s.delayed) distinct (fun x mem => (all x mem).1)
  omega

theorem remains {t u : Nat} {i : Fin n} (le : t ≤ u) (h : after s t i) :
    after s u i := by
  obtain ⟨j,edge,bit⟩ := h
  refine ⟨j,edge,stays s ?_ bit⟩
  split <;> omega

-- An after-only change also needs a distinct delayed source.
-- If that row was in the causal chain, its incoming bit first
-- appeared after pass one, so the row already had the after bit.
theorem settled {t : Nat} (late : s.delayed.length ≤ t) (i : Fin n) :
    (after s (t+1) i ↔ after s t i) ∧ (s.input (t+2) i ↔ s.input (t+1) i) := by
  refine ⟨⟨?_, remains s (by omega)⟩,stable s (by omega) i⟩
  rintro ⟨j,edge,bit⟩
  by_cases f : i < j
  · simp only [f,ite_true] at bit
    refine ⟨j,edge,?_⟩
    simp only [f,ite_true]
    exact (stable s (by omega) j).mp bit
  simp only [f,ite_false] at bit
  apply Classical.byContradiction
  intro old
  have absent : ¬s.input t j := by
    intro earlier
    exact old ⟨j,edge,by simpa [f] using earlier⟩
  obtain ⟨xs,distinct,len,all⟩ := causes s t j ⟨bit,absent⟩
  have unseen : i ∉ xs := by
    intro mem
    obtain ⟨u,pos,le,between⟩ := (all i mem).2
    rcases (s.step u i).mp between.1 with use | input
    · cases u with
      | zero => contradiction
      | succ v => exact between.2 ((s.step v i).mpr (.inl use))
    · exact old (remains s le input)
  have h := fits (xs:=i::xs) (ys:=s.delayed) (List.nodup_cons.mpr ⟨unseen,distinct⟩) (by
    intro x mem
    rcases List.mem_cons.mp mem with eq | rest
    · subst x
      exact s.covers i j edge (by omega)
    · exact (all x rest).1)
  simp only [List.length_cons,len] at h
  omega

#print axioms settled

end PassLimit
