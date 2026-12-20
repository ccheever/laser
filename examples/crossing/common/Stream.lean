-- @ref LLP 0049.017.014#chunk-contracts
import Sweep
import Locate

namespace Stream
open Route Wide ByteLeaf Locate ScanLaw Sweep

-- Darwin caller snapshot. Keep the whole of Q8..Q15, which implies
-- the required low halves. Include platform register, SP and link.
def saved (s : State) (b : Bank) :=
  ([s.r 18,s.r 19,s.r 20,s.r 21,s.r 22,s.r 23,s.r 24,s.r 25,
    s.r 26,s.r 27,s.r 28,s.r 29,s.r 30,s.r 31],
   [b.q 8,b.q 9,b.q 10,b.q 11,b.q 12,b.q 13,b.q 14,b.q 15])

structure Job where
  data : Input
  m : Journal.Memory
  entry : State
  qb : Nat → Q
  view : View (ByteView.read m) data.a data.xs
  test : data.test = bad
  base : entry.r 0 = data.a
  length : entry.r 1 = idx data.count

namespace Job
def start (j : Job) : Bank := ⟨j.qb,[],within j.data.a j.data.count⟩

structure Base (j : Job) (i : Nat) (s : State) (b : Bank) : Prop where
  regs : saved s b = saved j.entry j.start
  link : s.r 30 = j.entry.r 30
  original : s.r 2 = idx j.data.count
  remaining : s.r 1 = idx (j.data.count-i)

structure Live (j : Job) (i : Nat) (s : State) (b : Bank) : Prop extends Base j i s b where
  ptr : s.r 0 = j.data.atByte i
  permit : b.permits = within j.data.a j.data.count
  constants : b.q 16 = Masks.fill 32 ∧ b.q 17 = Masks.fill 34 ∧ b.q 18 = Masks.fill 92

def Returns (j : Job) (post : Log → Prop) (result : Option Cut) :=
  ∃ y, result = some y ∧ y.pc = (j.entry.r 30).toNat ∧
    saved y.s y.b = saved j.entry j.start ∧ y.s.r 0 = idx j.data.first ∧ post y.b.log

def Cell := State × Bank

def point (j : Job) (p : Text) (pc extra n : Nat) (x : Cell) (post : Log → Prop) :=
  j.Returns post (Reach.run p j.m pc (n+extra) x.1 x.2)

def Block (j : Job) (p : Text) (width fromPc toPc steps : Nat) :=
  Probe j.data width (fun i x => j.Live i x.1 x.2) (fun x => x.2.log)
    (j.point p fromPc 80) (j.point p toPc (80-steps))

def Finished (j : Job) := j.Returns (Footprint j.data 64 15)

theorem room (j : Job) : j.data.count < 2^64 := by
  have h := j.data.range
  exact Nat.lt_of_le_of_lt (Nat.le_add_left _ _) h

theorem grant (j : Job) {i : Nat} (space : i+16 ≤ j.data.count) :
    within j.data.a j.data.count (j.data.atByte i) 16 = true := by
  have h : j.data.a.toNat + j.data.count < 2^64 := j.data.range
  have addr : (j.data.atByte i).toNat = j.data.a.toNat+i := by
    rw [Input.atByte,BitVec.toNat_add,small (by omega),Nat.mod_eq_of_lt (by omega)]
  simp only [within,addr,Bool.and_eq_true,decide_eq_true_eq];omega

theorem offset (j : Job) (i w : Nat) : j.data.atByte i + idx w = j.data.atByte (i+w) :=
  Window.shift ..

def vec (j : Job) (i : Nat) := Wide.load j.m (j.data.atByte i)

theorem block (j : Job) {i : Nat} (space : i+16 ≤ j.data.count) :
    List.ofFn (j.vec i) = j.data.block i 16 := by
  apply Window.window (Window.suffixView j.view i)
  unfold Input.count at space
  rw [List.length_drop];omega

theorem mask (j : Job) {i} (space : i+16 ≤ j.data.count) (ok : i ≤ j.data.first) :
    code (j.vec i) = 0 ↔ i+16 ≤ j.data.first := by
  rw [skip,seek,block j space,←j.test,Input.localIndex ok];omega

theorem taken (j : Job) {i} (space : i+16 ≤ j.data.count) (ok : i ≤ j.data.first)
    (nz : code (j.vec i) ≠ 0) :
    i + ((code (j.vec i)).reverse.clz >>> 2).toNat = j.data.first := by
  have lt := mt (j.mask space ok).mpr nz
  rw [scanned _ nz,seek,block j space,←j.test,Input.localIndex ok,small (by omega)];omega

theorem read (j : Job) {i} (space : i+16 ≤ j.data.count) (b : Bank) (d : Nat) :
    (fetchQ j.m b d (j.data.atByte i)).log = j.data.emit i 16 b.log := by
  change visits _ (List.ofFn (j.vec i)) _ = _
  rw [j.block space];rfl

end Job

theorem minus {n i : Nat} (le : i ≤ n) : idx n - idx i = idx (n-i) := by
  have e : idx n = idx (n-i) + idx i := by rw [idx,idx,idx,←BitVec.ofNat_add,Nat.sub_add_cancel le]
  rw [e,BitVec.add_sub_cancel]

theorem passed {n i : Nat} (le : i ≤ n) :
    idx n - idx (n-i) = idx i := by rw [minus (by omega),Nat.sub_sub_self le]

end Stream
