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
  place : View → Nat → Nat
  index : View → Nat → Nat
  left : ∀ d i, index d (place d i) = i
  right : ∀ d i, place d (index d i) = i
  fixed : ∀ d i, i < d.base ∨ d.base+stride*d.len ≤ i → place d i = i
  lane : ∀ d n, n < d.len → place d (d.base+n) = d.base+stride*n

namespace Field

def dense : Field where
  stride := 1
  positive := by decide
  place _ i := i
  index _ i := i
  left _ _ := rfl
  right _ _ := rfl
  fixed _ _ _ := rfl
  lane _ _ _ := by simp

-- One logical plane of PCs followed by one plane of protected tags.
-- No shuffle is executed at runtime.
def interleave (d : View) (i : Nat) :=
  if i < d.base ∨ d.base+2*d.len ≤ i then i
  else if i < d.base+d.len then d.base+2*(i-d.base)
  else d.base+2*(i-(d.base+d.len))+1

def planes (d : View) (i : Nat) :=
  if i < d.base ∨ d.base+2*d.len ≤ i then i
  else d.base+(i-d.base)/2 + (if (i-d.base)%2 = 0 then 0 else d.len)

def tagged : Field where
  stride := 2
  positive := by decide
  place := interleave
  index := planes
  left d i := by unfold planes interleave; repeat' first | omega | split
  right d i := by unfold planes interleave; repeat' first | omega | split
  fixed d i h := ite_eq_left h
  lane d n h := by unfold interleave; repeat' first | omega | split

variable (f : Field) (d : View)
def region : View := ⟨d.base,f.stride*d.len⟩
def addr (n : Nat) := 4*(d.base+f.stride*n)

theorem live {n} (inside : n < d.len) :
    4*d.base ≤ f.addr d n ∧ f.addr d n+4 ≤ 4*(d.base+(f.region d).len) := by
  have h := Nat.mul_lt_mul_of_pos_left inside f.positive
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
