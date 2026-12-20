-- @ref LLP 0049.017.014#carrying-a-vector-result
import Remainder

namespace Search
open Route Lanes Lap Envelope

-- An ordered rescan of a rejected block. The stop at the bottom is
-- explicitly modeled so that falling through by mistake is observable.
structure Plan where
  header : Nat
  bad : Nat
  missed : Nat
  init : Batch.Cut
  step : Batch.Cut

def read (r : Regs) (m : Memory) := low (m (r 15 + r 16*4))
def log (r : Regs) (m : Memory) : Log := ⟨m,[.read (r 15 + r 16*4)]⟩
def load (r : Regs) (m : Memory) := change r 17 (read r m)
def shift (r : Regs) (m : Memory) := change (load r m) 16 (r 16+1)
def edge (pc : Nat) (t : Regs) (l : Log) := some (Outcome.done t (BitVec.ofNat 64 pc) l)

structure Equations (p : Plan) : Prop where
  enter : ∀ r m, p.init r m = Batch.exit p.header (change r 16 0) m
  loop : ∀ r m, p.step r m =
    if low (read r m) < low (r 8) then
      if r 16+1 = 128 then edge p.missed (shift r m) (log r m)
      else edge p.header (shift r m) (log r m)
    else edge p.bad (load r m) (log r m)

inductive Hits (p : Plan) (m : Memory) (base width : Word) : Regs → Regs → Prop
  | last {r t} :
    Within base width (r 15+r 16*4) →
    p.step r m = edge p.bad t (log r m) → Hits p m base width r t
  | next {r t out} :
    Within base width (r 15+r 16*4) →
    p.step r m = edge p.header t (log r m) → Hits p m base width t out → Hits p m base width r out

theorem find {p : Plan} (rules : Equations p) (r : Regs) (m : Memory)
    (base limit width : Word) (off k : Nat)
    (fit : Fits base width) (len : k < width.toNat) (ptr : r 15 = addr base off)
    (bound : low (r 8) = limit) (toward : off+(r 16).toNat ≤ k)
    (small : k < off+128) (early : FitsBelow (data m base) 0 (off+(r 16).toNat) limit)
    (bad : ¬ data m base k < limit) :
    ∃ out, Hits p m base width r out ∧ out 14 = r 14 ∧ off+(out 16).toNat ≤ k ∧
       FitsBelow (data m base) 0 (off+(out 16).toNat) limit ∧
       ¬ data m base (off+(out 16).toNat) < limit := by
  have inside : Within base width (r 15 + r 16*4) := by
    have h := natural (i:=off+(r 16).toNat) fit (by omega)
    rw [←plus,←ptr] at h
    simpa [addr] using h
  have eq : read r m = data m base (off+(r 16).toNat) := by
    unfold read data
    rw [←plus,ptr]
    simp [addr]
  have raw := rules.loop r m
  rw [show low (read r m) = read r m from Calls.low_low _,bound] at raw
  by_cases ok : read r m < limit
  · have more : off+(r 16).toNat < k := by
      have ne : off+(r 16).toNat ≠ k := by
        intro h
        rw [eq,h] at ok
        exact bad ok
      omega
    have inc : (r 16+1).toNat = (r 16).toNat+1 := by
      rw [BitVec.toNat_add]
      change ((r 16).toNat+1)%2^64 = _
      omega
    have next : r 16+1 ≠ 128 := by
      intro h
      rw [h] at inc
      change 128 = _ at inc
      omega
    rw [ite_eq_left ok,ite_eq_right next] at raw
    have size : (shift r m 16).toNat = (r 16).toNat+1 := inc
    have all : FitsBelow (data m base) 0 (off+(shift r m 16).toNat) limit := by
      intro j hj
      by_cases lt : j < off+(r 16).toNat
      · exact early j lt
      · rw [Nat.zero_add,show j = off+(r 16).toNat by omega,←eq]
        exact ok
    obtain ⟨out,path,bias,rest⟩ := find rules (shift r m) m base limit width off k fit len ptr bound
      (by omega) small all bad
    exact ⟨out,.next inside raw path,bias,rest⟩
  · rw [ite_eq_right ok] at raw
    rw [eq] at ok
    exact ⟨_,.last inside raw,rfl,toward,early,ok⟩
termination_by k - (off+(r 16).toNat)
decreasing_by omega

end Search
