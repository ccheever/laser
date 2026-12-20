-- @ref LLP 0049.017.014#counting-writes-across-two-schedules
import Scatter

namespace Scatter
open Route Lap

theorem add_parts (x : Word) (n k : Nat) :
    add (add x n) k = add x (n+k) := by
  cases n with
  | zero => simp [add]
  | succ n =>
    cases k with
    | zero => simp [add]
    | succ k =>
      simp only [add,Nat.succ_ne_zero,ite_false,Calls.low_low]
      rw [ite_eq_right (by omega : n+1+(k+1) ≠ 0)]
      simp [low,BitVec.setWidth_add,BitVec.add_assoc,BitVec.ofNat_add]

theorem parts (t : Targets) (a : Word) (i n k : Nat) :
    hits t a i (n+k) = hits t a i n + hits t a (i+n) k := by
  induction n generalizing i with
  | zero => simp [hits]
  | succ n ih =>
    rw [Nat.succ_add,hits,ih,hits,show i+n.succ=i+1+n by omega]
    split <;> omega

theorem join {t i n k m mid out} (before : Result t i n m mid)
    (after : Result t (i+n) k mid out) : Result t i (n+k) m out := by
  intro a
  rw [after,before,parts,add_parts]

theorem untouched {t i n m out} (writes : Result t i n m out) (a : Word)
    (outside : ∀ j, i ≤ j → j < i+n → t j ≠ a) : out a = m a := by
  have noHits : hits t a i n = 0 := by
    clear writes
    induction n generalizing i with
    | zero => rfl
    | succ n ih =>
      rw [hits,ite_eq_right (outside _ (Nat.le_refl _) (by omega))]
      apply ih
      intro j left right
      exact outside j (by omega) (by omega)
  rw [writes,noHits]
  rfl

-- A prefix may be processed by a different schedule. A correct memory
-- result and disjoint storage imply stability of *every* key, including
-- those yet to be consumed.
theorem retain {r m n mid} (ok : Rights r m)
    (prefixOK : Result (projectTargets r m) 0 n m mid) (within : n ≤ (low (r 1)).toNat) :
    Rights r mid ∧ Snapshot (projectTargets r m) r mid ∧ Scan.SameKeys r m mid := by
  have stays (i : Word) (lt : i < low (r 1)) : mid (r 0+i*4) = m (r 0+i*4) := by
    apply untouched prefixOK
    intro j _ hj
    have bounded : j < (low (r 1)).toNat := by omega
    have jsmall : j < 2^64 := Nat.lt_trans bounded (low (r 1)).isLt
    have idx : BitVec.ofNat 64 j < low (r 1) := by
      rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt jsmall]
      exact bounded
    have write : Within (r 2) (low (r 3)) (projectTargets r m j) :=
      offset ok.bins (ok.valid _ idx)
    have read := offset ok.keys lt
    have sep := ok.split
    unfold Within at write read
    intro eq
    rw [eq] at write
    omega
  refine ⟨⟨ok.keys,ok.bins,ok.split,?_⟩,?_,?_⟩
  · intro i lt
    rw [stays i lt]
    exact ok.valid i lt
  · intro i lt
    have small := Nat.lt_trans lt (low (r 1)).isLt
    have idx : BitVec.ofNat 64 i < low (r 1) := by
      rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
      exact lt
    unfold projectTargets
    rw [stays _ idx]
  · intro i lt
    unfold Scan.key
    rw [stays i lt]

end Scatter

namespace Scatter
open Route Lap

-- Two complete observations. The O2 body starts at zero in the
-- original memory. The K setup consumes a prefix result whose author
-- chooses how to realize it. The alternate O2 start is a model cut.
def Agrees (pc : Nat) (setup step other : Step) (k o : Regs) (m mid : Memory) :=
  let n := (low (k 1)).toNat
  let start := change o 10 0
  Scan.SameKeys k m mid ∧ ∃ final t,
    Completed other start m n final ∧ Returns other start m final t ∧ Preserves start t ∧
    Completed other (cursor k o) mid (n%8) final ∧ AtExit pc setup step k mid final ∧
    Result (projectTargets k m) 0 n m final ∧ Scan.SameKeys k m final

theorem through {pc setup step other}
    (init : ∀ r m, setup r m = some (Tail.start pc r m))
    (body : Tail.Rule step pc) (second : ∀ r m, other r m = some (law r m))
    {k o m mid} (args : Arguments k o) (ok : Rights k m)
    (part : Result (projectTargets k m) 0 ((low (k 1)).toNat/8*8) m mid) :
    Agrees pc setup step other k o m mid := by
  let n := (low (k 1)).toNat
  obtain ⟨fresh,known,stableKeys⟩ := retain ok part (by omega)
  obtain ⟨final,exit,alt,suffix⟩ := together init body second args fresh known
  have full : Result (projectTargets k m) 0 n m final := by
    have later : Result (projectTargets k m) (0+n/8*8) (n%8) mid final := by
      rw [Nat.zero_add]
      exact suffix
    have answer := join part later
    change Result _ 0 (n/8*8+n%8) _ _ at answer
    rwa [show n/8*8+n%8=n by omega] at answer
  have orig := right args ok
  let start := change o 10 0
  have initial : Rights start m := ⟨orig.keys,orig.bins,orig.split,orig.valid⟩
  have count : (low (start 1)).toNat - (low (start 10)).toNat = n := by
    change (low (o 1)).toNat - 0 = _
    rw [args.size,Nat.sub_zero]
  have snap : Snapshot (projectTargets k m) start m := by
    intro i _
    change projectTargets o m i = _
    rw [projectTargets,projectTargets,args.base,args.dest]
  obtain ⟨out,path⟩ := Lap.finish second start m initial
  rw [count] at path
  have same : out = final := unique (scalar second path initial snap) full
  subst out
  obtain ⟨t,ret,preserve⟩ := Lap.returns second path
  exact ⟨stableKeys,final,t,path,ret,preserve,alt,exit,full,(retain ok full (Nat.le_refl _)).2.2⟩

theorem ungrouped {pc setup step other}
    (init : ∀ r m, setup r m = some (Tail.start pc r m))
    (body : Tail.Rule step pc) (second : ∀ r m, other r m = some (law r m))
    {k o m} (args : Arguments k o) (ok : Rights k m) (small : (low (k 1)).toNat < 8) :
    Agrees pc setup step other k o m m := by
  apply through init body second args ok
  rw [Nat.div_eq_of_lt small]
  intro a
  rfl

end Scatter

namespace Scatter
open Route Lap

-- Reordering is a rule for the final memory only. It says nothing
-- about valid accesses, observable event order or intermediate states.
def window (t : Targets) (i n : Nat) := (List.range' i n).map t

theorem multiplicity (t : Targets) (a : Word) (i n : Nat) :
    hits t a i n = (window t i n).count a := by
  unfold window
  induction n generalizing i with
  | zero => rfl
  | succ n ih =>
    rw [hits,List.range'_succ,List.map_cons,List.count_cons,ih]
    simp only [beq_iff_eq]
    split <;> rfl

theorem reorder {s t i j n m out} (same : (window s i n).Perm (window t j n))
    (actual : Result s i n m out) : Result t j n m out := by
  intro a
  rw [actual,multiplicity,multiplicity,same.count_eq]

-- Neither the boundary nor the implementations need to agree on
-- physical order. Each provider owes its own access proof.
theorem assemble {s t i j n k m mid out}
    (same : (window s j n).Perm (window t i n))
    (first : Result s j n m mid) (rest : Result t (i+n) k mid out) :
    Result t i (n+k) m out :=
  join (reorder same first) rest

end Scatter
