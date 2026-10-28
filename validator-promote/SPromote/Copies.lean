import SPromote.Placement

/-!
[inferred] Sequential copies support caller-live spill/reload certificates.
Source/destination separation is checked, so these are ordinary sequential
copies, not an assumed simultaneous parallel assignment.
-- @ref LLP 0002.003#118-s4-the-route — save caller-live promoted values across actual clobbers.
-/
namespace SPromote.Copies
open Placement

def run [DecidableEq Location] : List (Location × Location) → Store Location Value → Store Location Value
  | [], state => state
  | (destination, source) :: tail, state => run tail (write state destination (state source))

def destinations (copies : List (Location × Location)) : List Location := copies.map Prod.fst
def sources (copies : List (Location × Location)) : List Location := copies.map Prod.snd

def Separated (copies : List (Location × Location)) : Prop :=
  ∀ destination ∈ destinations copies, ∀ source ∈ sources copies, destination ≠ source

theorem frame [DecidableEq Location] (copies : List (Location × Location))
    (state : Store Location Value) (q : Location) (outside : q ∉ destinations copies) :
    run copies state q = state q := by
  induction copies generalizing state with
  | nil => rfl
  | cons pair tail ih =>
    have hd : q ≠ pair.1 := by
      intro equal
      exact outside (by simp [destinations, equal])
    have ht : q ∉ destinations tail := by
      intro member
      exact outside (by simp [destinations] at member ⊢; exact Or.inr member)
    rw [run, ih _ ht, write_other _ _ _ _ hd]

theorem copied [DecidableEq Location] (copies : List (Location × Location))
    (state : Store Location Value) (unique : (destinations copies).Nodup)
    (separated : Separated copies) :
    ∀ pair ∈ copies, run copies state pair.1 = state pair.2 := by
  induction copies generalizing state with
  | nil => simp
  | cons pair tail ih =>
    have hu : pair.1 ∉ destinations tail ∧ (destinations tail).Nodup := by
      simpa [destinations] using unique
    have hs : Separated tail := by
      intro destination hd source hs
      exact separated destination (by simp [destinations] at hd ⊢; exact Or.inr hd)
        source (by simp [sources] at hs ⊢; exact Or.inr hs)
    intro queried member
    rcases List.mem_cons.mp member with equal | member
    · subst queried
      rw [run, frame tail _ pair.1 hu.1, write_same]
    · rw [run, ih _ hu.2 hs queried member]
      apply write_other
      exact (separated pair.1 (by simp [destinations]) queried.2
        (by simp only [sources, List.map_cons, List.mem_cons]; right; exact List.mem_map.mpr ⟨queried,member,rfl⟩)).symm

def check [DecidableEq Location] (copies : List (Location × Location)) : Bool :=
  decide (destinations copies |>.Nodup) &&
    (destinations copies).all (fun destination =>
      (sources copies).all (fun source => decide (destination ≠ source)))

theorem check_sound [DecidableEq Location] (copies : List (Location × Location))
    (checked : check copies = true) :
    (destinations copies).Nodup ∧ Separated copies := by
  simp only [check, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true] at checked
  exact checked

theorem copied_checked [DecidableEq Location] (copies : List (Location × Location))
    (state : Store Location Value) (checked : check copies = true) :
    ∀ pair ∈ copies, run copies state pair.1 = state pair.2 :=
  copied copies state (check_sound copies checked).1 (check_sound copies checked).2

/-- The intervening run may destroy every register. Its exact obligation is
preservation of the saved backing slots, which the concrete frame adapter owes. -/
theorem save_clobber_restore [DecidableEq Location]
    (saves restores : List (Location × Location)) (initial middle : Store Location Value)
    (saved : check saves = true) (restored : check restores = true)
    (calleePreserves : ∀ pair ∈ saves, middle pair.1 = run saves initial pair.1)
    (inverse : ∀ pair ∈ saves, (pair.2,pair.1) ∈ restores) :
    ∀ pair ∈ saves, run restores middle pair.2 = initial pair.2 := by
  intro pair member
  rw [copied_checked restores middle restored (pair.2,pair.1) (inverse pair member),
    calleePreserves pair member, copied_checked saves initial saved pair member]

#print axioms save_clobber_restore
end SPromote.Copies
