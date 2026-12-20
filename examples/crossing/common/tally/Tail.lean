-- @ref LLP 0049.017.014#frozen-counter-trial
import Scan
namespace Tail
open Route Lap

-- Quotient and remainder of the two masks at the residual loop entry.
theorem masks (w : Word) :
    (w &&& 0xfffffff8).toNat = (low w).toNat / 8 * 8 ∧
    (w &&& 7).toNat = (low w).toNat % 8 := by
  have hi := Nat.and_div_two_pow (a:=w.toNat) (b:=0xfffffff8) (n:=3)
  have lo := Nat.and_mod_two_pow (a:=w.toNat) (b:=0xfffffff8) (n:=3)
  change (w.toNat &&& 0xfffffff8) / 8 = w.toNat / 8 &&& (2^29 - 1) at hi
  change (w.toNat &&& 0xfffffff8) % 8 = w.toNat % 8 &&& 0 at lo
  rw [Nat.and_two_pow_sub_one_eq_mod] at hi
  rw [Nat.and_zero] at lo
  rw [BitVec.toNat_and,BitVec.toNat_and]
  change w.toNat &&& 0xfffffff8 = _ ∧ w.toNat &&& (2^3 - 1) = _
  rw [Nat.and_two_pow_sub_one_eq_mod]
  simp [low]
  omega

theorem advance {x n : Word} (h : x < low n) :
    (x+1).toNat = x.toNat + 1 ∧ low (x+1) = x+1 := by
  rw [BitVec.lt_def] at h
  simp [low] at h
  constructor
  · rw [BitVec.toNat_add]
    change (x.toNat + 1) % 2^64 = _
    omega
  · apply BitVec.eq_of_toNat_eq
    simp [low,BitVec.toNat_add]
    omega

def seed (r : Regs) := change (change r 8 (low (r 1))) 9 (r 1 &&& 0xfffffff8)

def start (pc : Nat) (r : Regs) (m : Memory) : Outcome :=
  if (r 1 &&& 7) = 0 then .done r (BitVec.ofNat 64 (pc+36)) ⟨m,[]⟩
  else .done (seed r) (BitVec.ofNat 64 pc) ⟨m,[]⟩

-- Stop before the result store. Each productive step accounts for
-- the exact transaction, the next cursor and its actual destination.
inductive Run (pc : Nat) (step : Step) : Regs → Memory → Nat → Memory → Prop
  | last {r m t} :
    Rights (project r) m → low (r 9) = r 9 → r 9 < low (r 1) →
    step r m = some (.done t (BitVec.ofNat 64 (pc+36)) (effect (project r) m)) →
    t 9 = r 9+1 → t 9 = low (r 1) →
    Run pc step r m 1 (effect (project r) m).mem
  | next {r m t n final} :
    Rights (project r) m → low (r 9) = r 9 → r 9 < low (r 1) →
    step r m = some (.done t (BitVec.ofNat 64 pc) (effect (project r) m)) →
    t 9 = r 9+1 → Run pc step t (effect (project r) m).mem n final →
    Run pc step r m (n+1) final

def Rule (step : Step) (pc : Nat) := ∀ r m, Rights (project r) m →
  low (r 9) = r 9 → r 9 < low (r 1) → step r m = some (tailResult pc r m)

theorem run {pc : Nat} {step : Step} (rule : Rule step pc)
    (r : Regs) (m : Memory) (ok : Rights (project r) m)
    (index : low (r 9) = r 9) (more : r 9 < low (r 1)) (bound : r 8 = low (r 1)) :
    ∃ final, Run pc step r m ((low (r 1)).toNat - (r 9).toNat) final := by
  let key := low (m (r 0 + r 9*4))
  let val := low (low (m (r 2 + key*4))+1)
  let t := change (change (change r 10 key) 11 val) 9 (r 9+1)
  have proof := rule r m ok index more
  unfold tailResult at proof
  dsimp only at proof
  rw [bound] at proof
  obtain ⟨inc,narrow⟩ := advance more
  by_cases next : r 9+1 < low (r 1)
  · rw [ite_eq_left next] at proof
    have decr : (low (t 1)).toNat - (t 9).toNat + 1 = (low (r 1)).toNat - (r 9).toNat := by
      change (low (r 1)).toNat - (r 9+1).toNat + 1 = _
      rw [BitVec.lt_def] at more
      omega
    have lt : low (project r 10) < low (project r 1) := by
      change low (r 9) < low (r 1)
      exact index.symm ▸ more
    have preserved := effect_rights ok lt
    have rights : Rights (project t) (effect (project r) m).mem :=
      ⟨preserved.keys,preserved.bins,preserved.split,preserved.valid⟩
    obtain ⟨endMem,path⟩ := run rule t _ rights narrow next bound
    rw [← decr]
    exact ⟨endMem,.next ok index more proof rfl path⟩
  · rw [ite_eq_right next] at proof
    rw [BitVec.lt_def] at next
    have lt := BitVec.lt_def.mp more
    rw [show (low (r 1)).toNat - (r 9).toNat = 1 by omega]
    exact ⟨_,.last ok index more proof rfl (BitVec.eq_of_toNat_eq (by
      change (r 9+1).toNat = (low (r 1)).toNat
      omega))⟩
termination_by (low (r 1)).toNat - (r 9).toNat
decreasing_by exact Nat.lt_of_succ_le (Nat.le_of_eq decr)

end Tail

namespace Tail
open Route Lap

-- The split can be supplied by any producer. No assumption on x8,
-- x9 or the upper half of x1 enters the composed theorem.
def Entire (pc : Nat) (setup step : Step) (r : Regs) (m : Memory) :=
  let n := (low (r 1)).toNat
  if n % 8 = 0 then setup r m = some (.done r (BitVec.ofNat 64 (pc+36)) ⟨m,[]⟩)
  else setup r m = some (.done (seed r) (BitVec.ofNat 64 pc) ⟨m,[]⟩) ∧
    ∃ final, Run pc step (seed r) m (n%8) final

theorem whole {pc : Nat} {setup step : Step} (init : ∀ r m, setup r m = some (start pc r m))
    (rule : Rule step pc) (r : Regs) (m : Memory) (ok : Rights r m) :
    Entire pc setup step r m := by
  obtain ⟨hi,lo⟩ := masks (r 1)
  unfold Entire
  dsimp only
  rw [init,start]
  have zero : (r 1 &&& 7 = 0) ↔ (low (r 1)).toNat % 8 = 0 := by
    rw [←lo]
    exact ⟨fun h => by rw [h]; rfl,fun h => BitVec.eq_of_toNat_eq h⟩
  simp only [zero]
  split
  · rfl
  · rename_i nz
    refine ⟨rfl,?_⟩
    have more : seed r 9 < low (seed r 1) := by
      change r 1 &&& 0xfffffff8 < low (r 1)
      rw [BitVec.lt_def,hi]
      omega
    have index : low (seed r 9) = seed r 9 := by
      apply BitVec.eq_of_toNat_eq
      have lt := BitVec.lt_def.mp more
      simp [low] at lt ⊢
      omega
    have rights : Rights (project (seed r)) m := ⟨ok.keys,ok.bins,ok.split,ok.valid⟩
    have path := run rule _ _ rights index more rfl
    have count : (low (seed r 1)).toNat - (seed r 9).toNat = (low (r 1)).toNat % 8 := by
      change (low (r 1)).toNat - (r 1 &&& 0xfffffff8).toNat = _
      omega
    rw [count] at path
    exact path
end Tail
