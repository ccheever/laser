import SDscan.Split.Quote.Trim.Data

/-! [observed] Inspect the actual caller parameters and reload sites.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — locate the remaining numeric source invariants.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64
#eval show IO Unit from do
  for i in List.range 4359 do
    let instruction := Dead.code i
    let selected := (65 ≤ i && i < 130) || match instruction with
      | .memory _ _ _ base (.offset off) => base == 6 && off.toNat ∈ [0x4a00,0x4a70,0x4aa0,0x50,0x58,0x450]
      | _ => false
    if selected then IO.println s!"ARG {i}: {(reprStr instruction).replace "\n" " "}"
end SDscan.Split.Quote.Trim
