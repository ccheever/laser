import Tile.Q4
import Tile.Output

namespace Tile.Examples

open Binary Q4 Output

-- Expected rational values exercise both fp16 exponent branches and the sign bit.
example : value16 0x3c00 = 1 := by decide +kernel
example : value16 0xbc00 = -1 := by decide +kernel
example : value16 0x0001 = (1 : Rat) / 16777216 := by decide +kernel
example : value16 0x03ff = (1023 : Rat) / 16777216 := by decide +kernel
example : value16 0x0400 = (1 : Rat) / 16384 := by decide +kernel
example : value16 0x7bff = 65504 := by decide +kernel
example : value16 0xfbff = -65504 := by decide +kernel
example : value16 0x0000 = 0 ∧ value16 0x8000 = 0 := by decide +kernel
example : (halfSpec 0x8000).negative = true := by decide +kernel
example : ¬ Finite16 0x7c00 ∧ ¬ Finite16 0x7e00 := by
  unfold Finite16 exponent16
  decide +kernel

-- Nonexact rounding cases establish that this is an RNE computation, not identity.
example : roundShift 5 1 = 2 := by decide +kernel
example : roundShift 7 1 = 4 := by decide +kernel
example : roundShift 11 2 = 3 := by decide +kernel
example : round32 ⟨false, 16777217, 0⟩ = some ⟨false, 8388608, 1⟩ := by decide +kernel
example : round32 ⟨false, 16777219, 0⟩ = some ⟨false, 8388610, 1⟩ := by decide +kernel
example : round32 ⟨true, 1, -150⟩ = some ⟨true, 0, -149⟩ := by decide +kernel
example : round32 ⟨false, 3, -150⟩ = some ⟨false, 2, -149⟩ := by decide +kernel
example : round32 ⟨false, 33554431, 103⟩ = none := by decide +kernel

/-- One repeated packed byte makes the low/high ordering visible in examples. -/
def block (lo hi packed : Byte) : Block := fun p =>
  if p.val = 0 then lo else if p.val = 1 then hi else packed

example : nibbleImpl (block 0 60 0xa3) 0 = 3 ∧
    nibbleImpl (block 0 60 0xa3) 15 = 3 ∧
    nibbleImpl (block 0 60 0xa3) 16 = 10 ∧
    nibbleImpl (block 0 60 0xa3) 31 = 10 := by decide +kernel
example : (implementation (block 0 60 0xa3) 0).map value = some (-5) := by decide +kernel
example : (implementation (block 0 60 0xa3) 31).map value = some 2 := by decide +kernel
example : (implementation (block 0xff 0x7b 0) 0).map value = some (-524032) := by decide +kernel
example : (implementation (block 1 0 0) 0).map value = some ((-1 : Rat) / 2097152) := by decide +kernel
example : (implementation (block 0 0x80 0) 0).map Number.negative = some false := by decide +kernel
example : (implementation (block 0 0x80 0xf) 0).map Number.negative = some true := by decide +kernel

example : gridSize 0 4 = 0 ∧ gridSize 5 4 = 2 := by decide +kernel
example : owner 4 3 4 6 = ⟨1, 2, 0, 0⟩ := by decide +kernel
example : Valid 5 7 4 3 ⟨1, 2, 0, 0⟩ := by
  unfold Valid address gridSize
  decide +kernel
example : ¬ Valid 5 7 4 3 ⟨1, 2, 1, 0⟩ := by
  unfold Valid address gridSize
  decide +kernel

end Tile.Examples
