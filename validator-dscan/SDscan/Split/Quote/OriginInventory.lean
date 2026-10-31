import SDscan.Split.Quote.LinkChecks

/-! [observed] Read-only inventory of the remaining dynamic memory sites.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — identify the exact unresolved source provenance sites.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

#eval show IO Unit from do
  let mut reads := 0
  let mut writes := 0
  for i in [:4359] do
    match Dead.code i with
    | .memory load size rt base mode =>
      if base != 6 then
        if load then reads := reads+1 else writes := writes+1
        IO.println s!"{if load then "READ" else "STORE"} {i}: {(reprStr (Dead.code i)).replace "\n" " "}"
      match mode with
      | .offset off =>
        if base == 6 && !load && off.toNat ∈ [0x47c8,0x4ca0,0x4ca8,0x47d8,0x49f0] then
          IO.println s!"HOME {i}: {(reprStr (Dead.code i)).replace "\n" " "}"
      | _ => pure ()
    | _ => pure ()
  IO.println s!"INDIRECT TOTAL reads={reads} stores={writes}"

end SDscan.Split.Quote
