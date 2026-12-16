-- @ref LLP 0046.013#revision — offline model of four straight-line samples.
-- The driver matches these constants to executable words. It separately
-- compares portable K to Rust. No result certifies K lowering or the ABI.
import Std

namespace Laser.FixedFields

abbrev Word := BitVec 64
structure State where
  x : Nat → Option Word
  flags : Option (Bool × Bool) := none

def write (s : State) (d : Nat) (v : Word) : State :=
  {s with x := fun r => if r == d then some v else s.x r}

def testFlag (cc : Nat) (z c : Bool) : Option Bool :=
  match cc with
  | 0 => some z
  | 1 => some (!z)
  | 2 => some c
  | 3 => some (!c)
  | 8 => some (c && !z)
  | 9 => some (!c || z)
  | _ => none

-- Only for these samples, after K has checked register initialization.
-- UBFM rotates the low (imms + 1) source bits by immr. EXTR here
-- requires the same source twice. Other encodings fail closed.
def step (s : State) (w : Nat) : Option State := do
  let d := w % 32
  let n := (w >>> 5) % 32
  let m := (w >>> 16) % 32
  if d >= 16 then return ← none
  let a ← s.x n
  let r := (w >>> 16) % 64
  let k := (w >>> 10) % 64
  if w &&& 0xffc00000 == 0xd3400000 then
    let mask : Word := (1 <<< (k + 1)) - 1
    return write s d ((a &&& mask).rotateRight r &&&
      ((1 <<< (((k + 64 - r) % 64) + 1)) - 1))
  if w &&& 0xffe00000 == 0x93c00000 && n == m then
    return write s d (a.rotateRight k)
  let b ← s.x m
  let op := w &&& 0xffe0fc00
  if op == 0xab000000 || op == 0xeb000000 then
    let sum := if op == 0xab000000 then a.zeroExtend 65 + b.zeroExtend 65
               else a.zeroExtend 65 + (~~~b).zeroExtend 65 + 1
    let value := sum.truncate 64
    return {write s d value with flags := some (value == 0, sum.getLsbD 64)}
  if w &&& 0xffe00c00 == 0x9a800000 then
    let (z, c) ← s.flags
    let take ← testFlag ((w >>> 12) % 16) z c
    return write s d (if take then a else b)
  none

def run (ws : List Nat) (a : Word) (b : Option Word) : Option Word := do
  let init : State := ⟨fun i => if i == 0 then some a else if i == 1 then b else none, none⟩
  let s ← ws.foldlM step init
  s.x 0

def shape : List Nat := [0xd3441c00]
def rotate_mask : List Nat := [0x93c04407, 0xd379e0e3, 0xd347fc60]
def minimum : List Nat := [0xeb010007, 0x9a813000]
def add_if_fits : List Nat := [0xab010002, 0x9a822000]

theorem field (x : Word) : run shape x none = some ((x >>> 4) &&& 15) := by
  change some (((x &&& 255).rotateRight 4) &&& 15) = _
  congr 1
  change ((x &&& (BitVec.allOnes 8).setWidth 64).rotateRight 4 &&& (BitVec.allOnes 4).setWidth 64) =
    ((x >>> 4) &&& (BitVec.allOnes 4).setWidth 64)
  ext i hi
  simp only [BitVec.getElem_and, BitVec.getElem_rotateRight,
    BitVec.getElem_setWidth, BitVec.getLsbD_allOnes, BitVec.getElem_ushiftRight]
  by_cases h : i < 4
  · have hi' : 4 + i < 64 := by omega
    simp [h, show i < 60 by omega, hi', show 4 + i < 8 by omega, BitVec.getLsbD_eq_getElem]
  · simp [h]

theorem rotation (x : Word) :
    run rotate_mask x none = some (((x >>> 17) ||| (x <<< 47)) &&& 0x01ffffffffffffff) := by
  change some ((((((x.rotateRight 17) &&& 0x01ffffffffffffff).rotateRight 57) &&&
      0xffffffffffffffff) &&& 0xffffffffffffffff).rotateRight 7 &&& 0x01ffffffffffffff) = _
  congr 1
  change (((((x.rotateRight 17) &&& (BitVec.allOnes 57).setWidth 64).rotateRight 57) &&&
    BitVec.allOnes 64) &&& BitVec.allOnes 64).rotateRight 7 &&& (BitVec.allOnes 57).setWidth 64 =
    x.rotateRight 17 &&& (BitVec.allOnes 57).setWidth 64
  generalize (x.rotateRight 17) = y
  ext i hi
  simp only [BitVec.getElem_and, BitVec.getElem_rotateRight,
    BitVec.getElem_setWidth, BitVec.getElem_allOnes, BitVec.getLsbD_allOnes]
  by_cases h : i < 57
  · simp [h, show ¬ 7 + i < 7 by omega]
  · simp [h]

theorem smaller (a b : Word) : run minimum a (some b) = some (if a < b then a else b) := by
  change some (if !(a.zeroExtend 65 + (~~~b).zeroExtend 65 + 1).getLsbD 64
    then a else b) = _
  congr 1
  simp only [BitVec.getLsbD_succ_last, BitVec.lt_def, BitVec.toNat_add,
    BitVec.toNat_not, BitVec.toNat_setWidth]
  split <;> split <;> first | rfl | (simp_all <;> omega)

theorem fits (a b : Word) :
    run add_if_fits a (some b) = some (if a + b < a then a else a + b) := by
  change some (if (a.zeroExtend 65 + b.zeroExtend 65).getLsbD 64
    then a else (a.zeroExtend 65 + b.zeroExtend 65).truncate 64) = _
  congr 1
  simp only [BitVec.getLsbD_succ_last, BitVec.lt_def, BitVec.toNat_add, BitVec.toNat_setWidth]
  split <;> split <;> first | rfl | (apply BitVec.eq_of_toNat_eq; simp_all <;> omega)

end Laser.FixedFields
