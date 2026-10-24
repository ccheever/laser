import Validator.Arm64.ALU

namespace Validator.Arm64.Tests

-- @ref LLP 0002.003#4-sequence-gates-and-cost — [inferred] exhaustive immediate masks supplement the assembler's finite fixture set.
/-- [inferred] Independent bit-by-bit oracle: rotated run of ones in each element.
This does not use DecodeBitMasks' concatenation, rotation, or replication algorithm. -/
private def expectedMask (w : Width) (esize ones rot : Nat) : BitVec 64 :=
  (List.range w.bits).foldl (fun acc i =>
    if (i+rot) % esize < ones then acc ||| (1#64 <<< i) else acc) 0

def maskCases : List (String × Bool) := Id.run do
  let mut cases := []
  for w in [Width.w32, .x64] do
    for esize in [2, 4, 8, 16, 32, 64] do
      if esize <= w.bits then
        for ones in List.range (esize-1) do
          for rot in List.range 64 do
            let imms := (64-2*esize) + ones
            let got := decodeBitMasks w (esize == 64) imms rot true
            let want := expectedMask w esize (ones+1) rot
            cases := (s!"mask {repr w} element={esize} ones={ones+1} rot={rot}",
              got.any (fun masks => masks.1 == want)) :: cases
    for rot in List.range 64 do
      for imms in [31, 47, 55, 59, 61, 62, 63] do
        cases := (s!"reserved mask {repr w} N=0 S={imms} R={rot}",
          (decodeBitMasks w false imms rot true).isNone) :: cases
      cases := (s!"all-one 64-bit immediate R={rot}",
        (decodeBitMasks w true 63 rot true).isNone) :: cases
  for imms in List.range 64 do
    for immr in List.range 64 do
      cases := (s!"32-bit N=1 mask S={imms} R={immr}",
        (decodeBitMasks .w32 true imms immr true).isNone) :: cases
  return cases

end Validator.Arm64.Tests
