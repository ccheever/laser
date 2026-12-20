-- @ref LLP 0049.017.014#grouped-updates
import Rows

namespace Groups
open Route Lap Rows Scatter Envelope

def init (r : Regs) :=
  change (change (change r 8 (low (r 1) >>> 3)) 9 (r 0+16)) 10 8

def advance (r : Regs) :=
  change (change (change r 10 (low (r 10+8))) 9 (r 9+32)) 8 (low (r 8-1))

def jump (a : Image) (i : Nat) (r : Regs) (m : Memory) := Batch.exit (a.pc i) r m

structure Checked (a : Image) : Prop where
  rows : Rows.Checked a
  entry : ∀ r m, a.block 30 3 [33] r m = jump a 33 (init r) m
  guard : ∀ r m, a.block 33 2 [35,100] r m =
    if low (r 1) < low (r 10) then jump a 100 r m else jump a 35 r m
  back : ∀ r m, a.block 83 4 [33,87] r m =
    if low (r 8) = 1 then jump a 87 (advance r) m else jump a 33 (advance r) m

-- Every branch after a group is part of the observation, including
-- the final transfer to the scalar setup. Events of a single cell
-- consume the memory left by the preceding cell.
inductive Path (a : Image) : Nat → Regs → Memory → Regs → Memory → Prop
  | done {i r m t mid} :
    a.block 33 2 [35,100] r m = jump a 35 r m →
    Segment.Path (cells a) (i*8) 0 r m t mid →
    a.block 83 4 [33,87] t mid = jump a 87 (advance t) mid →
    Path a i r m (advance t) mid
  | next {i r m t mid out final} :
    a.block 33 2 [35,100] r m = jump a 35 r m →
    Segment.Path (cells a) (i*8) 0 r m t mid →
    a.block 83 4 [33,87] t mid = jump a 33 (advance t) mid →
    Path a (i+1) (advance t) mid out final →
    Path a i r m out final

def Keep (r t : Regs) := ∀ i, i < 8 ∨ 12 < i → t i = r i

structure Ready (k : Regs) (i : Nat) (r : Regs) : Prop where
  keep : Keep k r
  remaining : (low (r 8)).toNat = (low (k 1)).toNat / 8 - i
  pointer : r 9 = addr (r 0) (i*8) + 16
  stop : (low (r 10)).toNat = (i+1)*8

theorem initial (k : Regs) : Ready k 0 (init k) := by
  refine ⟨?_,?_,?_,rfl⟩
  · intro i h
    simp [init,change,show i ≠ 8 by omega,show i ≠ 9 by omega,show i ≠ 10 by omega]
  · change (low (low (k 1) >>> 3)).toNat = _
    rw [Batch.low_nat,BitVec.toNat_ushiftRight,Nat.shiftRight_eq_div_pow,Batch.low_nat]
    change _ % 4294967296 = _
    omega
  · change k 0+16 = addr (k 0) 0+16
    simp [addr]

theorem moved {k i r a t} (ok : Ready k i r) (frame : (cells a).frame r t) :
    Keep k (advance t) := by
  intro j h
  have eq := frame j (by omega) (by omega)
  simp [advance,change,show j ≠ 8 by omega,show j ≠ 9 by omega,show j ≠ 10 by omega,eq,ok.keep j h]

theorem again {k i r a t} (ok : Ready k i r) (frame : (cells a).frame r t)
    (next : i+1 < (low (k 1)).toNat/8) : Ready k (i+1) (advance t) := by
  have cap : (low (k 1)).toNat < 4294967296 := by rw [Batch.low_nat];omega
  refine ⟨moved ok frame,?_,?_,?_⟩
  · change (low (low (t 8-1))).toNat = _
    have count := ok.remaining
    rw [frame 8 (by decide) (by decide),Calls.low_low,Batch.low_nat,BitVec.toNat_sub]
    rw [Batch.low_nat] at count
    change (2^64-1+(r 8).toNat)%2^64%4294967296 = _
    omega
  · change t 9 + 32 = addr (t 0) ((i+1)*8) + 16
    rw [frame 9 (by decide) (by decide),frame 0 (by decide) (by decide),ok.pointer,
        show (i+1)*8=i*8+8 by omega,←plus]
    change (_ + 16) + 32 = (_ + 32) + 16
    rw [BitVec.add_assoc,BitVec.add_assoc]
    rfl
  · change (low (low (t 10+8))).toNat = _
    have count := ok.stop
    rw [frame 10 (by decide) (by decide),Calls.low_low,Batch.low_nat,BitVec.toNat_add]
    rw [Batch.low_nat] at count
    change ((r 10).toNat+8)%2^64%4294967296 = _
    omega

end Groups

namespace Groups
open Route Lap Rows Scatter Envelope

theorem loop {a : Image} (check : Checked a) {k m i r current} (ok : Rights k m)
    (ready : Ready k i r) (more : i < (low (k 1)).toNat/8)
    (past : Result (projectTargets k m) 0 (i*8) m current) :
    ∃ out mid, Path a i r current out mid ∧ Keep k out ∧
      Result (projectTargets k m) 0 ((low (k 1)).toNat/8*8) m mid := by
  have same : Segment.Live k r := fun d h => ready.keep d (by omega)
  have size := same 1 (by decide)
  have guard := check.guard r current
  have safe : ¬ low (r 1) < low (r 10) := by
    rw [BitVec.lt_def,size,ready.stop]
    omega
  rw [ite_eq_right safe] at guard
  obtain ⟨fresh,known,_⟩ := retain ok past (by omega)
  have snap : Snapshot (projectTargets k m) r current := by
    unfold Snapshot
    rw [Segment.targets same,size]
    exact known
  have space : i*8+(cells a).width ≤ (low (r 1)).toNat := by
    rw [size]
    change i*8+8 ≤ _
    omega
  obtain ⟨t,next,row,frame,_,result⟩ := Segment.run (Rows.rules check.rows) (off:=i*8)
    ready.pointer (Segment.live same fresh) snap space (Nat.zero_le _)
  have ext : Result (projectTargets k m) 0 ((i+1)*8) m next := by
    rw [show (i+1)*8=i*8+8 by omega]
    apply join past
    rw [Nat.zero_add]
    exact result
  have last : low (t 8) = 1 ↔ i+1 = (low (k 1)).toNat/8 := by
    rw [frame 8 (by decide) (by decide),←BitVec.toNat_inj,ready.remaining]
    change _ = 1 ↔ _
    omega
  have back := check.back t next
  by_cases done : i+1 = (low (k 1)).toNat/8
  · rw [ite_eq_left (last.mpr done)] at back
    rw [done] at ext
    exact ⟨_,_,.done guard row back,moved ready frame,ext⟩
  · rw [ite_eq_right (mt last.mp done)] at back
    have cont : i+1 < (low (k 1)).toNat/8 := by omega
    obtain ⟨out,mid,path,keep,full⟩ := loop check ok (again ready frame cont) cont ext
    exact ⟨_,_,.next guard row back path,keep,full⟩
termination_by (low (k 1)).toNat/8-i
decreasing_by omega

def Through (a : Image) (k : Regs) (m : Memory) (out : Regs) (mid : Memory) :=
  a.block 30 3 [33] k m = jump a 33 (init k) m ∧ Path a 0 (init k) m out mid

theorem through {a : Image} (check : Checked a) {k m} (ok : Rights k m)
    (many : 8 ≤ (low (k 1)).toNat) :
    ∃ out mid, Through a k m out mid ∧ Keep k out ∧
      Result (projectTargets k m) 0 ((low (k 1)).toNat/8*8) m mid := by
  obtain ⟨out,mid,path,keep,full⟩ := loop check ok (initial k) (by omega) (fun _ => rfl)
  exact ⟨_,_,⟨check.entry k m,path⟩,keep,full⟩

theorem agrees {a : Image} (check : Checked a) {setup step other}
    (initK : ∀ r m, setup r m = some (Tail.start (a.pc 91) r m))
    (body : Tail.Rule step (a.pc 91)) (second : ∀ r m, other r m = some (Lap.law r m))
    {k o m} (args : Arguments k o) (ok : Rights k m) (many : 8 ≤ (low (k 1)).toNat) :
    ∃ out mid, Through a k m out mid ∧ Keep k out ∧
      Agrees (a.pc 91) setup step other out o m mid := by
  obtain ⟨out,mid,path,keep,full⟩ := through check ok many
  have live : Segment.Live k out := fun d h => keep d (by omega)
  have matchArgs : Arguments out o := by
    constructor <;> simp only [live 0 (by decide),live 1 (by decide),live 2 (by decide),live 3 (by decide)] <;>
      first | exact args.base | exact args.size | exact args.dest | exact args.limit
  refine ⟨out,mid,path,keep,Scatter.through initK body second matchArgs (Segment.live live ok) ?_⟩
  rw [Segment.targets live,live 1 (by decide)]
  exact full

end Groups
