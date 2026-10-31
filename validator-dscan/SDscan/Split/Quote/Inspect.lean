import SDscan.Split.ExampleRun
import SDscan.DecodeCheck

namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

#eval show IO Unit from do
  for i in List.range 125 do
    let j := 3610+i
    IO.println s!"{j}: {repr (Arm64.decode (WordTransport.wordAt 2 j))}"
  for i in List.range 31 do
    let j := 4392+i
    IO.println s!"{j}: {repr (Arm64.decode (WordTransport.wordAt 3 j))}"

end SDscan.Split.Quote
