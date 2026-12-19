-- @ref LLP 0049.019.007#revised-experiment
import Calls
import Open
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable Visit
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

def area (c : Case) : Area := fun p => p%4 = 0 ∧
  ((4096 ≤ p ∧ p < 4288) ∨ (8192 ≤ p ∧ p < 8192+4*(data c).cap) ∨
    (10000 ≤ p ∧ p < 10016))

-- Extend the partial leaf memory with an arbitrary initialized canary.
-- A competing write would win, so agreement at the end is substantive.
def marked (mark : Nat) (m : Memory) : Memory := fun p =>
  (m p).or (if p = 10012 then some (W mark) else none)

theorem commute (mark : Nat) (m : Memory) (w : Writes) :
    applyWrites (marked mark m) w = marked mark (applyWrites m w) := by
  induction w generalizing m with
  | nil => rfl
  | cons p w ih =>
    obtain ⟨p,x⟩ := p
    have eq : update (marked mark m) p x = marked mark (update m p x) := by
      funext q
      by_cases h : q = p <;> simp [update,marked,h]
    rw [applyWrites,eq,ih,applyWrites]

def original (c : Case) (mark : Nat) := marked mark (data c).memory
def view (c : Case) (q : Fin 4294967296) :=
  nextInput (batch c) 10000 (logFor c) (value c) q

theorem initialArea {c : Case} {p x} (a : (data c).memory p = some x) : area c p := by
  unfold Sample.memory at a
  unfold area
  split at a
  · contradiction
  · split at a
    · exact ⟨by omega,.inl (by assumption)⟩
    · split at a
      · exact ⟨by omega,.inr (.inl (by assumption))⟩
      · split at a
        · omega
        · split at a
          · omega
          · contradiction

theorem fullArea (c : Case) (mark p x : Nat) (a : original c mark p = some x) : area c p := by
  unfold original marked at a
  cases eq : (data c).memory p with
  | some v => exact initialArea eq
  | none =>
    by_cases h : p = 10012
    · unfold area; omega
    · simp [eq,h] at a

theorem edits (c : Case) : ∀ p v, (p,v) ∈ logFor c → area c p := by
  have fits : Wide.inside 8192 (data c).cap (logFor c) = true := by cases c <;> decide +kernel
  intro p v inside
  have h := of_decide_eq_true (List.all_eq_true.mp fits (p,v) inside)
  change 8192 ≤ p ∧ p%4 = 0 ∧ p+4 ≤ 8192+4*(data c).cap at h
  exact ⟨h.2.1,.inr (.inl (by omega))⟩

-- @ref LLP 0050.001.008#one-contract-across-store-schedules
theorem separateResult (c : Case) : ArmBlock.Edit.SlotFor 8 (start (input c) 10000) (logFor c) := by
  have fits : Wide.inside 8192 (data c).cap (logFor c) = true := by cases c <;> decide +kernel
  have cap : 8192 + 4*(data c).cap ≤ 10000 := by cases c <;> decide +kernel
  refine ⟨show 10000%8 = 0 by decide,show 10000+8 ≤ 18446744073709551616 by decide,?_⟩
  intro p x inside
  have h := of_decide_eq_true (List.all_eq_true.mp fits (p,x) inside)
  change 8192 ≤ p ∧ p%4 = 0 ∧ p+4 ≤ 8192+4*(data c).cap at h
  exact .inl (Nat.le_trans h.2.2 cap)

theorem searchArea {c q p x} (h : (restrict (view c q)).read p = some x) :
    area c p ∧ (view c q).env.read p = some x := by
  obtain ⟨ok,j,lt,eq,read⟩ := reads h
  have cap : j < (data c).cap := Nat.lt_of_lt_of_le lt ok.2
  change p = 8192+4*j at eq
  exact ⟨⟨by omega,.inr (.inl (by omega))⟩,read⟩

def delivered (c : Case) (q : Fin 4294967296) (mark : Nat) :=
  update (marked mark (view c q).env.read) 10008 (view c q).spec

theorem cells (c : Case) (q : Fin 4294967296) (mark : Nat) :
    let mem := delivered c q mark
    mem 10000 = some (word (value c)) ∧ mem 10004 = some (view c q).n ∧
    mem 10008 = some (view c q).spec ∧ mem 10012 = some (W mark) := by
  have h := (free (c:=c) (s:=(data c).args) ⟨args c,rfl,rfl⟩).searches q
  have lo : (view c q).env.read 10000 = _ := h.1
  have hi : (view c q).env.read 10004 = some (view c q).n := h.2.1
  have last : (view c q).env.read 10012 = none := by
    change (Wide.publish (edited (input c) 10000 (logFor c)) (value c)).read 10012 = none
    rw [Wide.untouched _ _ _ (by right; exact (by decide : 10000+8 ≤ 10012))]
    change applyWrites (data c).memory (logFor c) 10012 = none
    cases c <;> decide +kernel
  simp [delivered,update,marked,lo,hi,last]
end Line.Edit.Joint
