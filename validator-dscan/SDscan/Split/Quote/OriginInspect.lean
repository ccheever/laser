import SDscan.Split.Quote.SourceImage

/-! [observed] Read-only instruction inventory for investigating source
pointer, end and return origins; no execution theorem is asserted here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — inspect the exact pinned predecessor.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

#eval show IO Unit from do
  for (stage,start,count) in [(0,1820,85),(2,1820,85),(0,3345,110),(2,3345,110),
      (2,700,40),(2,3260,60),(2,3610,125)] do
    IO.println s!"Stage {stage} at {start}"
    for j in List.range count do
      let i := start+j
      IO.println s!"{i}: {repr (Arm64.decode (WordTransport.wordAt ⟨stage%5,Nat.mod_lt _ (by decide)⟩ i))}"

end SDscan.Split.Quote
