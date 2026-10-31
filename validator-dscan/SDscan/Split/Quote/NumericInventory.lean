import SDscan.Split.Quote.SourceHomeChecks

/-! [observed] Read-only inventory for investigating the trimmed-end bound.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — inspect actual limit definitions and caller homes.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

#eval show IO Unit from do
  for i in [:4359] do
    let instruction := Dead.code i
    let mut selected := i < 105 || (1063 ≤ i && i < 1267) || (3200 ≤ i && i < 3220)
    match instruction with
    | .memory false _ _ base (.offset off) =>
      if base == 6 && off.toNat ∈ [0x43c0,0x43c8,0x4cb0,0x450,0x4a40,0x4a70,0x4aa0] then selected := true
    | .branch true off => IO.println s!"CALL {i} -> {(BitVec.ofNat 64 (4*i)+off).toNat/4}"
    | _ =>
      if (i ≥ 3200 && ((SPromote.Static.effects instruction).map (fun e => e.definitions.contains 9)).getD false) ||
          (i < 1056 && ((SPromote.Static.effects instruction).map (fun e => e.definitions.contains 13 || e.definitions.contains 15)).getD false) then selected := true
    if selected then IO.println s!"NUM {i}: {(reprStr instruction).replace "\n" " "}"

end SDscan.Split.Quote
