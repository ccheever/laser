-- @ref LLP 0050.001.008#review-of-the-placement-rule
import WalkSource
import ByteAccess
open ArmBlock Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine
set_option maxHeartbeats 800000

-- Capacities count elements. The affine step counts words. A layout
-- also supplies a change of coordinates for the entire backing heap.
structure Field where
  stride : Nat
  positive : 0 < stride
  column : Nat
  inside : column < stride
  place : View → Nat → Nat
  index : View → Nat → Nat
  left : ∀ d i, index d (place d i) = i
  right : ∀ d i, place d (index d i) = i
  fixed : ∀ d i, i < d.base ∨ d.base+stride*d.len ≤ i → place d i = i
  lane : ∀ d n, n < d.len → place d (d.base+n) = d.base+stride*n+column

namespace Field

def dense : Field where
  stride := 1
  positive := by decide
  column := 0
  inside := by decide
  place _ i := i
  index _ i := i
  left _ _ := rfl
  right _ _ := rfl
  fixed _ _ _ := rfl
  lane _ _ _ := by simp

-- @ref LLP 0050.001.008#bind-a-parameter-to-its-physical-field
-- Convert a row-major matrix of a rows by b columns to its transpose.
-- Logical PCs occupy the first row. Padding-free physical records are
-- the columns. This is a change of coordinates, not an executed copy.
def transpose (base a b i : Nat) :=
  if i < base ∨ base+a*b ≤ i then i
  else base + ((i-base)/b + a*((i-base)%b))

theorem invert (base a b i : Nat) :
    transpose base b a (transpose base a b i) = i := by
  conv => lhs; arg 4; unfold transpose
  by_cases out : i < base ∨ base+a*b ≤ i
  · rw [ite_eq_left out, transpose, Nat.mul_comm b a, ite_eq_left out]
  have pos : 0 < a*b := by omega
  have pa : 0 < a := by cases a <;> simp_all
  have pb : 0 < b := by cases b <;> simp_all
  have col := Nat.mod_lt (i-base) pb
  have row : (i-base)/b < a :=
    Nat.div_lt_of_lt_mul (by rw [Nat.mul_comm b a]; omega)
  have small : (i-base)/b + a*((i-base)%b) < b*a := by
    rw [Nat.mul_comm b a]
    have bound := Nat.mul_le_mul_left a (Nat.succ_le_of_lt col)
    rw [Nat.mul_succ] at bound
    omega
  rw [ite_eq_right out, transpose,
      ite_eq_right (not_or_intro (Nat.not_lt_of_ge (Nat.le_add_right _ _))
        (Nat.not_le_of_lt (Nat.add_lt_add_left small base))), Nat.add_sub_cancel_left,
      Nat.add_mul_div_left _ _ pa, Nat.add_mul_mod_self_left,
      Nat.div_eq_of_lt row, Nat.mod_eq_of_lt row, Nat.zero_add, Nat.mod_add_div]
  omega

-- @ref LLP 0050.001.008#a-field-inside-a-record
-- Exchange two rows before transposition. The first logical row
-- then occupies the selected physical column in every record.
def exchange (base len col i : Nat) :=
  if base ≤ i ∧ i < base+len then i+col*len
  else if base+col*len ≤ i ∧ i < base+col*len+len then i-col*len
  else i

theorem exchange_twice (base len col i : Nat) :
    exchange base len col (exchange base len col i) = i := by
  by_cases zero : col = 0
  · simp [zero,exchange]
  have := Nat.le_mul_of_pos_left len (Nat.pos_of_ne_zero zero)
  conv => lhs; arg 4; unfold exchange
  by_cases a : base ≤ i ∧ i < base+len
  · rw [ite_eq_left a,exchange,ite_eq_right (by omega),ite_eq_left (by omega)]
    omega
  rw [ite_eq_right a]
  split
  · rw [exchange,ite_eq_left (by omega)]; omega
  · rw [exchange,ite_eq_right a,ite_eq_right (by assumption)]

def ofLane (s col : Nat) (valid : col < s) : Field where
  stride := s
  positive := by omega
  column := col
  inside := valid
  place d i := transpose d.base s d.len (exchange d.base d.len col i)
  index d i := exchange d.base d.len col (transpose d.base d.len s i)
  left d i := by rw [invert,exchange_twice]
  right d i := by rw [exchange_twice,invert]
  fixed d i h := by
    have endRow := Nat.mul_le_mul_right d.len valid
    rw [Nat.succ_mul] at endRow
    rw [show exchange d.base d.len col i = i by rw [exchange,ite_eq_right (by omega),ite_eq_right (by omega)]]
    exact ite_eq_left h
  lane d n h := by
    have endRow := Nat.mul_le_mul_right d.len valid
    rw [Nat.succ_mul] at endRow
    rw [exchange,ite_eq_left (by omega),transpose,ite_eq_right (by omega),
        Nat.add_assoc, Nat.add_sub_cancel_left, Nat.add_mul_div_right _ _ (by omega),
        Nat.add_mul_mod_self_right, Nat.div_eq_of_lt h, Nat.mod_eq_of_lt h]
    omega

def ofStride (s : Nat) (positive : 0 < s) := ofLane s 0 positive

def tagged := ofStride 2 (by decide)

variable (f : Field) (d : View)
def region : View := ⟨d.base,f.stride*d.len⟩
def addr (n : Nat) := 4*(d.base+f.stride*n+f.column)

theorem live {n} (inside : n < d.len) :
    4*d.base ≤ f.addr d n ∧ f.addr d n+4 ≤ 4*(d.base+(f.region d).len) := by
  have h := Nat.mul_le_mul_left f.stride inside
  rw [Nat.mul_succ] at h
  have := f.inside
  unfold addr region
  dsimp
  omega

theorem advance {n} : f.addr d n + 4*f.stride = f.addr d (n+1) := by
  simp only [addr, Nat.mul_succ]
  omega

theorem inject {i j} (eq : f.place d i = f.place d j) : i = j :=
  (f.left d i).symm.trans ((congrArg (f.index d) eq).trans (f.left d j))

def models (e : Env) (h : Heap) :=
  ∀ i, e.read (4*f.place d i) = some (h i).toNat

def event (pair : Nat × Nat) : Event :=
  .wrote (f.index d (pair.1/4)) (Laser.Edit.word pair.2)

theorem storeEvent {n p} (inside : n < d.len) :
    f.event d (f.addr d n,p) = .wrote (d.base+n) (Laser.Edit.word p) := by
  simp [event,addr,← f.lane d n inside, f.left]

theorem disjoint {v : View} (apart : separate v (f.region d)) {i}
    (bound : i < v.len) : f.place d ((v.base+i)/4) = (v.base+i)/4 := by
  apply f.fixed
  simp only [separate,region] at apart
  have := Nat.le_mul_of_pos_left d.len f.positive
  omega

theorem cell {e h n p} (m : f.models d e h) (inside : n < d.len) (small : p < limit) :
    f.models d (ArmBlock.Edit.replay e [(f.addr d n,p)])
      (write h (d.base+n) (Laser.Edit.word p)) := by
  intro i
  have eq : f.addr d n = 4*f.place d (d.base+n) := by rw [f.lane _ _ inside]; rfl
  by_cases hit : i = d.base+n
  · simp [ArmBlock.Edit.replay,Laser.Portable.applyWrites,Laser.Portable.update,write,
      eq,hit,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show p < 2^32 from small)]
  · have ne := mt (f.inject d (i := i) (j := d.base+n)) hit
    simp [ArmBlock.Edit.replay,Laser.Portable.applyWrites,Laser.Portable.update,write,
      eq,show 4*f.place d i ≠ 4*f.place d (d.base+n) by omega,hit,m i]

end Field
end PCs.Machine
