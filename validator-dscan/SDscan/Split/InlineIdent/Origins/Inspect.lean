import SDscan.Split.InlineIdent.Origins.Proposal
namespace SDscan.Split.InlineIdent
open Validator
#eval do
  for number in List.range 4936 do
    let row := originRow number
    if [76,737,3200,3358,3360,1064,1065,1069,1071,1073,1095,1096,1106,1107,1130,1140,1200,1230,1250,1255,1260].contains row.index then
      if let some state := originState number then
        IO.println s!"At {row.index} context {row.context}"
        for r in ([0,3,4,5,7,9,11,13,15,19] : List Nat) do
          IO.println s!" x{r}: {repr (state.gp[r]?.getD {})}"
        IO.println s!" homes: {repr (state.homes.filter (fun (pair : Nat × OriginFact) => [0x58,0x450,0x4a40,0x4a70,0x4a90,0x43c0,0x47d0].contains pair.1))}"
        IO.println s!" aliases {state.aliases}; compare {repr state.compare}"
    if let some state := originState number then
      if let .memory false size source base mode := SShape.Certificate.target row.index then
        if base != 6 then
          match (originGP state base).exact with
          | some (.frame offset) =>
            if offset == 0x4a40 then IO.println s!"Cursor write {row.index}, {repr (originGP state source)}, {repr mode}"
          | _ => IO.println s!"Unknown store {row.index}: x{base.toNat}, {repr size}, {repr mode}"
#eval do
  for number in List.range 4936 do
    let row := originRow number
    if row.context == [113] then
      if let some state := originState number then
        let instruction := SShape.Certificate.target row.index
        if ((SShape.Split.Values.hardwareEffects instruction).getD ([],[])).2.contains 11 then
          IO.println s!"Trim result definition {row.index}: {repr instruction}; after {repr (originGP (originTransfer row.index instruction state) 11)}"
        match SShape.Certificate.target row.index with
        | .addSub .x64 true false destination source (.imm amount) =>
            if !(amount.toNat ≤ (originGP state source).lower) then
              IO.println s!"Unjustified subtraction {row.index}: x{destination.toNat} = x{source.toNat} - {amount.toNat}; {repr (originGP state source)}; aliases {state.aliases}; comparison {repr state.compare}"
        | .addSub .x64 true false destination source (.shifted operand .lsl 0) =>
            IO.println s!"Register subtraction {row.index}: x{destination.toNat} = x{source.toNat} - x{operand.toNat}; source {repr (originGP state source)} rhs {repr (originGP state operand)}"
        | _ => pure ()
end SDscan.Split.InlineIdent
