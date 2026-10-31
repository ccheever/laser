import SDscan.Split.Quote.MemoryPremises.Theorem

/-! [observed] Inventory the exact remaining non-frame public read/store
sites. Native inventory output is diagnostic, not a provenance proof.
-- @ref LLP 0002.003#34-producers — identify source obligations without silently assuming them.
-/
namespace SDscan.Split.Quote.MemoryPremises
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

#eval show IO Unit from do
  let mut loads := []
  let mut stores := []
  for i in [:4359] do
    if !SourceN.active i then continue
    let instruction := Dead.code i
    match instruction with
    | .memory load _ _ base mode =>
      if base == 6 || FramePointer.callback i then continue
      let origin := do
        let row ← ConstModel.row i
        row[base.toNat]?.join
      IO.println s!"PUBLIC {if load then "READ" else "STORE"} {i}: {(reprStr instruction).replace "\n" " "}; base {repr origin}"
      if load then loads := loads++[i] else stores := stores++[i]
    | .literal .. =>
      loads := loads++[i]
      IO.println s!"PUBLIC LITERAL {i}: {repr instruction}"
    | _ => pure ()
  IO.println s!"PUBLIC READ COUNT {loads.length}: {loads}"
  IO.println s!"PUBLIC STORE COUNT {stores.length}: {stores}"

end SDscan.Split.Quote.MemoryPremises
