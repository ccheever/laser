-- @ref LLP 0049.017.014#chunk-contracts
import Passage

namespace Bridge
open Locate ScanLaw Prefix

-- The VM supplies the remaining delimiter search when the first
-- non-ordinary byte is high. This is a spec for that search.
def finish (xs : List UInt8) (i : Nat) (suffix : List UInt8 → Nat) : Prefix.Answer :=
  if xs[i]?.any (fun b => !(b < 128)) then
    ⟨i+1+suffix (xs.drop (i+1)),false⟩
  else ⟨i,true⟩

theorem lowStop : ∀ b, stop b → b < 128 := by
  unfold stop
  decide +kernel

theorem resume (xs : List UInt8) (suffix : List UInt8 → Nat)
    (contract : ∀ ys, suffix ys = (scan ys).count) :
    finish xs (seek xs) suffix = scan xs := by
  induction xs with
  | nil => rfl
  | cons b bs ih =>
    change finish _ (List.findIdx bad (b::bs)) _ = _
    rw [List.findIdx_cons,scan]
    by_cases hit : stop b
    · have mark : bad b = true := by simp [bad,Digits.trigger,hit]
      simp [mark,finish,lowStop b hit,show b < 32 ∨ b = 34 ∨ b = 92 from hit]
    by_cases low : b < 128
    · have good : bad b = false := by simp [bad,Digits.trigger,hit,low]
      rw [ite_eq_right (show ¬(b < 32 ∨ b = 34 ∨ b = 92) from hit),←ih]
      simp [good,finish,seek,cat,low,Nat.add_comm 1,Nat.add_assoc]
      split <;> simp [Nat.add_comm,Nat.add_left_comm] <;> omega
    · have mark : bad b = true := by simp [bad,Digits.trigger,low]
      rw [ite_eq_right (show ¬(b < 32 ∨ b = 34 ∨ b = 92) from hit)]
      simp [mark,finish,cat,low,contract]

-- This continuation uses the actual branch successor and the retained
-- result. The suffix search itself is still a mathematical contract.
def consume (c : Passage.Site) (xs : List UInt8)
    (suffix : List UInt8 → Nat) (answer : Passage.Answer) : Option Prefix.Answer := do
  let (ret,pc,_) ← answer
  let i := ret.toNat
  if i == xs.length then
    guard (pc == c.full)
    return ⟨i,true⟩
  guard (i < xs.length)
  if pc == c.high then return ⟨i+1+suffix (xs.drop (i+1)),false⟩
  guard (pc == c.ascii)
  return ⟨i,true⟩

def Correct (c : Passage.Site) (p : ByteLeaf.Text) (runner : Passage.Client) : Prop :=
  ∀ (m : Journal.Memory) (q : Nat → Wide.Q) (s : Route.State) (xs : List UInt8)
    (suffix : List UInt8 → Nat), (∀ ys, suffix ys = (scan ys).count) →
    s.r c.cursor ≤ s.r 21 → (s.r 27).toNat + (s.r 21).toNat < 2^64 →
    (s.r 21).toNat - (s.r c.cursor).toNat = xs.length →
    ByteLeaf.View (ByteView.read m) (s.r 27+s.r c.cursor) xs →
    ∀ spare, consume c xs suffix (runner m (Passage.deliver p m q) c.start (spare+14) s none) = some (scan xs)

theorem complete {c p runner} (path : Passage.Meets c p runner) : Correct c p runner := by
  intro m q s xs suffix contract valid fit len view
  obtain ⟨different,l,room,eq,_⟩ := path m q s xs valid fit len view
  intro spare
  rw [eq,←resume xs suffix contract]
  have k : seek xs ≤ xs.length := List.findIdx_le_length
  have ret : (idx (seek xs)).toNat = seek xs := small (by omega)
  by_cases full : seek xs = xs.length
  · simp [Passage.observation,consume,finish,small (show xs.length < 2^64 by omega),full,guard]
  · have lt : seek xs < xs.length := by omega
    by_cases low : xs[seek xs] < 128 <;>
      simp [Passage.observation,consume,finish,ret,full,lt,low,guard,different]

end Bridge
