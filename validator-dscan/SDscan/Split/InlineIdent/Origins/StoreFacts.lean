import SDscan.Split.InlineIdent.Origins.Check
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
#eval do
  for number in List.range 4938 do
    let row := originRow number
    if let some facts := originState number then
      if let .memory false .x _ base mode := SShape.Certificate.target row.index then
        if base != 6 then
          match (originGP facts base).exact with
          | some (.frame _) => pure ()
          | _ => IO.println s!"Public word store {row.index}: {repr (originGP facts base)}; {repr mode}"
#eval do
  for offset in [0x18,0x450,0x4a40,0x47c8,0x47d0,0x20e8,0x20f0] do
    IO.println s!"Taken {offset}: {SPromote.Context.proposal.taken.contains offset}"
  for index in List.range' 48 12 do
    IO.println (String.intercalate " " ((s!"Store prefix {index}: {repr (SShape.Certificate.target index)}").splitOn "\n"))
end SDscan.Split.InlineIdent
