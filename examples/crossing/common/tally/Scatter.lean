-- @ref LLP 0049.017.014#counting-writes-across-two-schedules
import Tail

namespace Scatter
open Route Lap

-- A client supplies destinations from a snapshot. The observations
-- below do not mention either loop, its cursor register or its exits.
abbrev Targets := Nat → Word

def hits (targets : Targets) (a : Word) (i : Nat) : Nat → Nat
  | 0 => 0
  | n+1 => if targets i = a then hits targets a (i+1) n + 1 else hits targets a (i+1) n

def add (v : Word) (n : Nat) := if n = 0 then v else low (low v + BitVec.ofNat 64 n)

def Result (targets : Targets) (i n : Nat) (m out : Memory) :=
  ∀ a, out a = add (m a) (hits targets a i n)

theorem unique {targets i n m x y} (one : Result targets i n m x)
    (two : Result targets i n m y) : x = y := by
  funext a
  exact (one a).trans (two a).symm

theorem increment (x : Word) (n : Nat) :
    add (low (low x+1)) n = add x (n+1) := by
  cases n with
  | zero => rfl
  | succ n =>
    simp only [add,Nat.succ_ne_zero,ite_false,Calls.low_low]
    rw [show n+1+1=1+(n+1) by omega,BitVec.ofNat_add]
    simp [low,BitVec.setWidth_add,BitVec.add_assoc,BitVec.ofNat_add]

theorem prepend {targets : Targets} {i n : Nat} {m out : Memory}
    (rest : Result targets (i+1) n
      (put m (targets i) (low (low (m (targets i))+1))) out) :
    Result targets i (n+1) m out := by
  intro a
  rw [rest,hits]
  by_cases eq : targets i = a
  · rw [ite_eq_left eq,eq,read_back,increment]
  · rw [ite_eq_right eq,frame _ _ _ _ (Ne.symm eq)]

-- Relation of a live packet to the immutable destinations. Only
-- the checked prefix must correspond to the client's schedule.
def projectTargets (r : Regs) (m : Memory) : Targets :=
  fun i => r 2 + low (m (r 0 + BitVec.ofNat 64 i * 4))*4

def Snapshot (targets : Targets) (r : Regs) (m : Memory) :=
  ∀ i, i < (low (r 1)).toNat → projectTargets r m i = targets i

theorem unchanged {r m targets} (ok : Rights r m) (snap : Snapshot targets r m)
    (more : low (r 10) < low (r 1)) :
    Snapshot targets r (effect r m).mem := by
  intro i h
  rw [←snap i h]
  have small : i < 2^64 := Nat.lt_trans h (low (r 1)).isLt
  have read := offset (i:=BitVec.ofNat 64 i) ok.keys (by
    rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
    exact h)
  have write := (preserve ok more).2.1
  have away : r 0 + BitVec.ofNat 64 i * 4 ≠ r 2 + low (m (r 0 + low (r 10)*4))*4 := by
    have sep := ok.split
    unfold Within at read write
    intro eq
    rw [eq] at read
    omega
  simp only [projectTargets,effect,frame _ _ _ _ away]

theorem charge {targets r m n out} (snap : Snapshot targets r m)
    (more : low (r 10) < low (r 1))
    (rest : Result targets ((low (r 10)).toNat+1) n (effect r m).mem out) :
    Result targets (low (r 10)).toNat (n+1) m out := by
  apply prepend
  rw [←snap _ more]
  simpa only [projectTargets,BitVec.ofNat_toNat,BitVec.setWidth_eq,effect] using rest

end Scatter

namespace Scatter
open Route Lap

theorem scalar {step : Step} (rule : ∀ r m, step r m = some (law r m))
    {r m n out} (trace : Completed step r m n out)
    {targets : Targets} (ok : Rights r m) (snap : Snapshot targets r m) :
    Result targets (low (r 10)).toNat n m out := by
  induction trace with
  | done => exact fun _ => rfl
  | @next r m t n final e _ _ _ ih =>
    rw [rule,law] at e
    split at e
    case isFalse => cases e
    next more =>
      have same := unchanged ok snap more
      have rights := effect_rights ok more
      unfold update at e
      cases e
      have later := ih ⟨rights.keys,rights.bins,rights.split,rights.valid⟩ same
      apply charge snap more
      rw [←progress more]
      exact later

theorem residual {pc step} (rule : Tail.Rule step pc)
    {r m n out} (trace : Tail.Run pc step r m n out)
    {targets : Targets} (snap : Snapshot targets r m) :
    Result targets (r 9).toNat n m out := by
  induction trace with
  | @last r m t ok narrow more _ _ _ =>
    have h : low (project r 10) < low (project r 1) := by
      change low (r 9) < low (r 1)
      rwa [narrow]
    have first : Snapshot targets (project r) m := snap
    have stepOK := charge (n:=0) (out:=(effect (project r) m).mem) first h (fun _ => rfl)
    change Result targets (low (r 9)).toNat 1 m _ at stepOK
    rwa [narrow] at stepOK
  | @next r m t n out ok narrow more e inc _ ih =>
    have h : low (project r 10) < low (project r 1) := by
      change low (r 9) < low (r 1)
      rwa [narrow]
    have first : Snapshot targets (project r) m := snap
    have same := unchanged ok first h
    have kept : Snapshot targets t (effect (project r) m).mem := by
      rw [rule r m ok narrow more] at e
      unfold tailResult at e
      rw [←(Outcome.done.inj (Option.some.inj e)).1]
      exact same
    have rest := ih kept
    rw [inc,(Tail.advance more).1] at rest
    have stepOK := charge (n:=n) first h (out:=out)
    change Result targets ((low (r 9)).toNat+1) n _ _ →
      Result targets (low (r 9)).toNat (n+1) m _ at stepOK
    rw [narrow] at stepOK
    exact stepOK rest

end Scatter

namespace Scatter
open Route Lap

-- The second client may choose all scratch registers and the high
-- halves of both lengths. The cursor is supplied at its internal cut.
structure Arguments (k o : Regs) : Prop where
  base : o 0 = k 0
  size : low (o 1) = low (k 1)
  dest : o 2 = k 2
  limit : low (o 3) = low (k 3)

def cursor (k o : Regs) := change o 10 (k 1 &&& 0xfffffff8)

theorem Arguments.preserve {k o m} (args : Arguments k o) (ok : Rights k m) :
    Rights o m := by
  constructor
  · rw [args.base,args.size]; exact ok.keys
  · rw [args.dest,args.limit]; exact ok.bins
  · rw [args.base,args.size,args.dest]; exact ok.split
  · rw [args.base,args.size,args.limit]; exact ok.valid

theorem right {k o m} (args : Arguments k o) (ok : Rights k m) :
    Rights (cursor k o) m :=
  stable (args.preserve ok) 10 _ (by decide)

def AtExit (pc : Nat) (setup step : Step) (k : Regs) (m finish : Memory) :=
  let n := (low (k 1)).toNat
  if n%8 = 0 then
    setup k m = some (.done k (BitVec.ofNat 64 (pc+36)) ⟨m,[]⟩) ∧ finish = m
  else
    setup k m = some (.done (Tail.seed k) (BitVec.ofNat 64 pc) ⟨m,[]⟩) ∧
    Tail.Run pc step (Tail.seed k) m (n%8) finish

def Both (targets : Targets) (pc : Nat) (setup step other : Step) (k o : Regs) (m : Memory) :=
  let n := (low (k 1)).toNat
  ∃ final, AtExit pc setup step k m final ∧
    Completed other (cursor k o) m (n%8) final ∧
    Result targets (n/8*8) (n%8) m final

theorem together {pc setup step other}
    (init : ∀ r m, setup r m = some (Tail.start pc r m))
    (body : Tail.Rule step pc) (second : ∀ r m, other r m = some (law r m))
    {k o m targets} (args : Arguments k o) (ok : Rights k m) (known : Snapshot targets k m) :
    Both targets pc setup step other k o m := by
  let n := (low (k 1)).toNat
  have offset : (low (cursor k o 10)).toNat = n/8*8 := by
    change (low (k 1 &&& 0xfffffff8)).toNat = _
    have count := (Tail.masks (k 1)).1
    change (k 1 &&& 0xfffffff8).toNat = n/8*8 at count
    have small : n < 2^32 := by simp [n,low]; omega
    simp only [low,BitVec.toNat_setWidth,count]
    omega
  have count : (low (cursor k o 1)).toNat = n := congrArg BitVec.toNat args.size
  have ready := right args ok
  have run := Lap.finish second _ _ ready
  rw [count,offset,show n-n/8*8=n%8 by omega] at run
  obtain ⟨final,path⟩ := run
  have snap : Snapshot targets (cursor k o) m := by
    intro i lt
    rw [count] at lt
    change projectTargets o m i = _
    rw [←known i lt,projectTargets,projectTargets,args.base,args.dest]
  have result := scalar second path ready snap
  rw [offset] at result
  refine ⟨final,?_,path,result⟩
  have tail := Tail.whole init body k m ok
  unfold AtExit Tail.Entire at *
  dsimp only at tail ⊢
  split
  next empty =>
    rw [ite_eq_left empty] at tail
    change n%8 = 0 at empty
    rw [empty] at result
    exact ⟨tail,unique result (fun _ => rfl)⟩
  next nonzero =>
    rw [ite_eq_right nonzero] at tail
    obtain ⟨start,last,run⟩ := tail
    have seen : Snapshot targets (Tail.seed k) m := known
    have same := residual body run seen
    change Result _ (k 1 &&& 0xfffffff8).toNat _ _ _ at same
    rw [(Tail.masks (k 1)).1] at same
    rw [unique result same]
    exact ⟨start,run⟩

end Scatter
