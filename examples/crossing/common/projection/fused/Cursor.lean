-- @ref LLP 0049.017.014#register-returns
import FusedSites
namespace Fused
open O2.ISA Arm64 FindRow
set_option maxHeartbeats 2400000
set_option maxRecDepth 12000

-- The same continuation works for every array length and every
-- iteration count. It permits no writes or hidden scratch slots.
def cursor (s : K) (i x : U) (f : PState) := { (s.set 9 x).set 8 i with flags := f }

variable {s : K} {i x : U} {f : PState} {pc : Nat}

theorem put8 (v : U) : (cursor s i x f).set 8 v = cursor s v x f := by
  simp only [cursor,K.set,RegFile.write,K.mk.injEq,RegFile.mk.injEq,and_true]
  funext r
  by_cases h : r = 8 <;> simp only [h,ite_true,ite_false]

theorem put9 (v : U) : (cursor s i x f).set 9 v = cursor s i v f := by
  simp only [cursor,K.set,RegFile.write,K.mk.injEq,RegFile.mk.injEq,and_true]
  funext r
  by_cases h : r = 8 <;> by_cases j : r = 9 <;> simp only [h,j,ite_true,ite_false] <;> rfl

def Returns (s t : K) (v : U) := ∃ i x f, t = (cursor s i x f).set 0 v
def Finishes (s : K) (pc : Nat) (a : K) (v : U) :=
  ∃ t, Leg reader pc a none t ∧ Returns s t v

theorem follow {a b : K} {j : Nat} {v : U}
    (pre : Leg reader pc a (some j) b) (tail : Finishes s j b v)
    (same : b.mem = a.mem := by rfl) : Finishes s pc a v := by
  obtain ⟨t,go,done⟩ := tail
  exact ⟨t,pre.next go same,done⟩

def denied := uv (2^32)

local macro "word" : tactic => `(tactic| exact ⟨by decide,rfl,by intro h; cases h⟩)

theorem refuse : Finishes s 32 (cursor s i x f) denied := by
  refine ⟨_,Leg.next (j:=33) (t:=(cursor s i x f).set 0 denied) ?_ ?_,i,x,f,rfl⟩
  · exact along (show CorrectAt reader 32 (.moveWide .W64 .MOVZ (.gpr 0) 1 32) by word)
      (fun _ _ => rfl)
  · exact returning (show CorrectAt reader 33 (.ret (.gpr 30)) by word) (fun _ _ => rfl)

-- A branch can fail early or establish a fact for the rest of
-- the code. Keep the destination and machine state in that fact.
theorem guard {a : K} {j : Nat} {p : Prop} [Decidable p] {v : U}
    (pre : Leg reader pc a (some (if p then 32 else j)) (cursor s i x f))
    (bad : p → v = denied)
    (good : ¬p → Finishes s j (cursor s i x f) v)
    (same : s.mem = a.mem := by rfl) : Finishes s pc a v := by
  by_cases h : p
  · rw [ite_eq_left h] at pre
    rw [bad h]
    exact follow pre refuse same
  · rw [ite_eq_right h] at pre
    exact follow pre (good h) same

theorem carryBranch {w : List I} {j : Nat} {a : K} {l r : I}
    (cmp : Leg w j a (some (j+1)) (a.compare l r))
    (jump : CorrectAt w (j+1) (.bCond .CS (ReaderISA.distance (j+1) pc))) :
    Leg w j a (some (if r.toNat ≤ l.toNat then pc else j+2)) (a.compare l r) := by
  have br := branch (s := a.compare l r) _ (diff l r).c jump
    (ReaderISA.distance_eq _ _) (fun _ _ => rfl)
  rw [diffC] at br
  simp only [decide_eq_true_eq] at br
  exact cmp.next br

theorem subOne (k : R) (nz : (k == 31) = false) (h : CorrectAt reader pc (.addSubImm .W32 .SUB (.gpr 8) (.gpr k) 1 false)) :
    Leg reader pc (cursor s i x f) (some (pc+1))
      (cursor s (widen ((cursor s i x f).w k - 1)) x f) := by
  rw [←put8 (i:=i) (widen _)]
  apply along h
  let a := cursor s i x f
  refine result (narrow (widen (AddWithCarry32 (low (narrow (if k == 31 then 0 else a.x k))) (~~~1) true).1))
    (fun _ _ => rfl) ?_
  simp only [nz,Bool.false_eq_true,ite_false,narrow,lowWiden,sub32]
  rfl

end Fused
