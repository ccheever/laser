-- @ref LLP 0049.013.000#revision — state lane order directly in terms
-- of the input word. Test instruction words without the K parser.
import Bounds

namespace Laser.Machine

def bitsAt (k : Nat) (x : Word) (i : Nat) :=
  (x.toNat >>> (8*k*i)) % 2^(8*k)

theorem bitsAt_eq (k : Nat) (x : Word) (i : Nat) :
    bitsAt k x i = fieldNat k x i := by
  simp [bitsAt, fieldNat, Nat.mul_assoc]

theorem adjacent (k : Nat) (size : k = 1 ∨ k = 2 ∨ k = 4)
    (w : Nat → Word) (j i : Nat) (inside : i < 8/(2*k)) :
    bitsAt (2*k) (pack ((Lanes.pairs k (.word j)).read w)) i =
      bitsAt k (w j) (2*i) + bitsAt k (w j) (2*i+1) := by
  rw [pack_pairs k size, pack_word, bitsAt_eq, bitsAt_eq, bitsAt_eq]
  refine (readField (fun t => fieldNat k (w j) (2*t) + fieldNat k (w j) (2*t+1))
    (2*k) i (by rcases size with rfl|rfl|rfl <;> decide) inside).trans ?_
  apply Nat.mod_eq_of_lt
  have small (t : Nat) : fieldNat k (w j) t < 2^(8*k) := BitVec.isLt _
  have a := small (2*i)
  have b := small (2*i+1)
  rcases size with rfl|rfl|rfl <;> omega

theorem sumAt (k : Nat) (size : k = 2 ∨ k = 4 ∨ k = 8)
    (w : Nat → Word) (x y : Lanes) (i : Nat) (inside : i < 8/k) :
    bitsAt k (pack ((Lanes.wide k x y).read w)) i =
      (bitsAt k (pack (x.read w)) i + bitsAt k (pack (y.read w)) i) % 2^(8*k) := by
  rw [pack_wide k size, bitsAt_eq, bitsAt_eq, bitsAt_eq]
  exact readField (fun t => fieldNat k (pack (x.read w)) t + fieldNat k (pack (y.read w)) t)
    k i (by rcases size with rfl|rfl|rfl <;> decide) inside

private def init : File :=
  (({} : File).putV 0 (.full (.word 0) (.word 1))).putV 1 (.full (.word 2) (.word 3))
private def out (op : Nat) : Option Word := do
  let .full lo _ ← (← step init op).v 0 | none
  return pack (lo.read (fun j => if j == 0 then 5 else 0x0102030405060708))

#guard out 0x6e206820 == some 0x00030007000b0014
#guard out 0x6e202820 == some 0x00030007000b000f
#guard out 0x6e606820 == some 0x0000040600000c13
#guard out 0x6ea06820 == some 0x06080a11
#guard (step init 0x2e206820).isNone -- partial vector
#guard (step init 0x4e206820).isNone -- signed
#guard (step init 0x6ee06820).isNone -- reserved size
#guard (step init 0x6e206822).isNone -- undefined destination
#guard (step init 0x6e206840).isNone -- undefined source
#guard (step init 0x6e202822).isSome -- no old destination needed
#guard ((step init 0x6eb03800).bind (step · 0x4e183c01)).isNone
#guard ((step init 0x6eb03800).bind (step · 0x4e083c01)).isSome
#guard ((step init 0x6e703800).bind (step · 0x4e083c01)).isNone
#guard ((step init 0x6e703800).bind (step · 0x0e043c01)).isSome
#guard ((step init 0x6e703800).bind (step · 0x6e206820)).isNone

end Laser.Machine
