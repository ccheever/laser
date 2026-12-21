-- @ref LLP 0049.017.014#chunk-contracts
import O2.Induction
import PathsISA

namespace FindRow
open O2.ISA Arm64
set_option maxHeartbeats 2000000
set_option maxRecDepth 8000

-- Source law for any first-match search. A positive result is a
-- one-based position. Zero excludes every candidate in the suffix.
def First (n : Nat) (test : Nat → Bool) (i v : Nat) : Prop :=
  (v = 0 ∧ ∀ k, i ≤ k → k < n → test k = false) ∨
  ∃ k, i ≤ k ∧ k < n ∧ v = k+1 ∧ test k ∧ ∀ j, i ≤ j → j < k → test j = false

def seek (n : Nat) (test : Nat → Bool) (i : Nat) : O2.Move Nat Nat :=
  if test i then .done (i+1) else if i+1 < n then .more (i+1) else .done 0

theorem first {n : Nat} (test : Nat → Bool) (i fuel : Nat) (inside : i < n)
    (enough : n-i ≤ fuel+1) (fallback : Nat) :
    First n test i (O2.drive (seek n test) (fuel+1) i fallback) := by
  induction fuel using Nat.strongRecOn generalizing i with
  | ind fuel ih =>
    rw [O2.drive,seek]
    by_cases found : test i
    · rw [ite_eq_left found]
      exact .inr ⟨i,Nat.le_refl _,inside,rfl,found,by intros; omega⟩
    rw [ite_eq_right found]
    have prior : test i = false := Bool.eq_false_iff.mpr found
    by_cases next : i+1 < n
    · rw [ite_eq_left next]
      have h := ih (fuel-1) (by omega) (i+1) next (by omega)
      rw [show fuel-1+1 = fuel by omega] at h
      rcases h with ⟨zero,none⟩ | ⟨k,lo,hi,code,hit,earlier⟩
      · left; refine ⟨zero,?_⟩
        intro j l u
        by_cases eq : j = i
        · exact eq.symm ▸ prior
        exact none j (by omega) u
      · right; refine ⟨k,by omega,hi,code,hit,?_⟩
        intro j l u
        by_cases eq : j = i
        · exact eq.symm ▸ prior
        exact earlier j (by omega) u
    rw [ite_eq_right next]
    exact .inl ⟨rfl,by intro k h g; rw [show k = i by omega]; exact prior⟩

-- The prefix examines both halves of the names, but only the low
-- word of the length. No memory permission is needed for a rejection.
structure Entry (w : List I) : Prop where
  clear : CorrectAt w 0 (.moveWide .W32 .MOVZ (.gpr 8) 0 0)
  missing : CorrectAt w 1 (.cbz .W64 false (.gpr 2) 48)
  same : CorrectAt w 2 (.addSubShift .W64 .SUBS .xzr (.gpr 2) (.gpr 3) .LSL 0)
  ne : CorrectAt w 3 (.bCond .NE 40)
  zero : CorrectAt w 4 (.cbz .W64 false (.gpr 4) 36)
  empty : CorrectAt w 5 (.cbz .W32 false (.gpr 1) 32)

def valid (s : K) := s.x 2 ≠ 0 ∧ s.x 2 = s.x 3 ∧ s.x 4 ≠ 0 ∧ s.w 1 ≠ 0
instance (s : K) : Decidable (valid s) := by unfold valid; infer_instance

variable {w : List I}

theorem entry (g : Entry w) (s : K) :
    ∃ f, Leg w 0 s (some (if valid s then 6 else 13)) {s.set 8 0 with flags := f} := by
  let a := s.set 8 0
  let b := ReaderISA.tags a
  have start : Leg w 0 s (some 1) a := along g.clear (fun _ _ => rfl)
  have guard := branch (s := a) (j:=13) _ (s.x 2 == 0) g.missing rfl (fun _ _ => rfl)
  by_cases z : s.x 2 = 0
  · rw [ite_eq_right (fun p => p.1 z)]
    rw [ite_eq_left (beq_iff_eq.mpr z)] at guard
    exact ⟨a.flags,start.next guard⟩
  rw [ite_eq_right (fun h => z (beq_iff_eq.mp h))] at guard
  have cmp : Leg w 2 a (some 3) b := by
    apply along g.same
    intro q pc
    change K.place {a with flags := (AddWithCarry64 (a.x 2) (~~~(a.x 3 <<< 0)) true).2}
      q (pc+4) = _
    rw [BitVec.shiftLeft_zero]; rfl
  have ne := branch (s := b) (j:=13) _ (!b.flags.z) g.ne rfl (fun _ _ => rfl)
  have same : b.flags.z = decide (s.x 2 = s.x 3) := ReaderISA.tagsZ a
  rw [same] at ne
  by_cases eq : s.x 2 = s.x 3
  · simp only [decide_eq_true eq,Bool.not_true,Bool.false_eq_true,ite_false] at ne
    have pre := start.next (guard.next (cmp.next ne))
    have id := branch (s := b) (j:=13) _ (s.x 4 == 0) g.zero rfl (fun _ _ => rfl)
    by_cases bad : s.x 4 = 0
    · rw [ite_eq_right (fun p => p.2.2.1 bad)]
      rw [ite_eq_left (beq_iff_eq.mpr bad)] at id
      exact ⟨b.flags,pre.next id⟩
    rw [ite_eq_right (fun h => bad (beq_iff_eq.mp h))] at id
    have len := branch (s := b) (j:=13) _ (narrow (s.x 1) == 0) g.empty rfl (fun _ _ => rfl)
    have h : (narrow (s.x 1) == 0) = decide (s.w 1 = 0) := by
      apply Bool.eq_iff_iff.mpr
      rw [beq_iff_eq,decide_eq_true_iff,←BitVec.toNat_inj,←BitVec.toNat_inj (x:=s.w 1)]
      rfl
    rw [h] at len
    by_cases empty : s.w 1 = 0
    · rw [ite_eq_left (decide_eq_true empty)] at len
      rw [ite_eq_right (fun p => p.2.2.2 empty)]
      exact ⟨b.flags,pre.next (id.next len)⟩
    rw [ite_eq_right (fun p => empty (of_decide_eq_true p))] at len
    rw [ite_eq_left ⟨z,eq,bad,empty⟩]
    exact ⟨b.flags,pre.next (id.next len)⟩
  rw [ite_eq_right (fun p => eq p.2.1)]
  simp only [decide_eq_false eq,Bool.not_false,ite_true] at ne
  exact ⟨b.flags,start.next (guard.next (cmp.next ne))⟩

#print axioms first
#print axioms entry
end FindRow
