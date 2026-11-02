import CheckCost.Lz4.Table

/-! [observed] Compiled-evaluation diagnostic only; this constructs no theorem.
-- @ref LLP 0010.002#3-stages — native floor inside the decode-once experiment.
-/
namespace CheckCost.Lz4
open Validator

@[noinline] def checkDecoded (ws : List (BitVec 32)) : Bool :=
  decide (ws.map Arm64.decode = table.toList.map some)

end CheckCost.Lz4

-- [inferred] Reading the input through IO prevents hoisting a whole pass out of the loop.
#eval show IO Unit from do
  let input ← IO.mkRef Lz4W.Image.words
  for trial in List.range 3 do
    let start ← IO.monoNanosNow
    let mut passed := 0
    for _ in List.range 1000 do
      if CheckCost.Lz4.checkDecoded (← input.get) then
        passed := passed + 1
    let stop ← IO.monoNanosNow
    IO.println s!"trial={trial + 1} passes={passed} total_ns={stop - start} ns_per_pass={(stop - start) / 1000}"
