import SDscan.Split.Quote.Code

namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

#eval show IO Unit from do
  for j in (List.range 4359).filter (fun i =>
    match Arm64.decode (WordTransport.wordAt 2 i) with
    | some (.branch true _) => true
    | _ => false) do
    IO.println s!"call {j}: {repr (Arm64.decode (WordTransport.wordAt 2 j))}"
  for j in (List.range 65).map (·+738) do
    IO.println s!"{j}: {repr (Arm64.decode (WordTransport.wordAt 2 j))}"
end SDscan.Split.Quote
