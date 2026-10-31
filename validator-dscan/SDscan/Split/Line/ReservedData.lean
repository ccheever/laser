import SDscan.Split.Line.DemandChecks
import SDscan.Split.Line.Reserved

-- @ref LLP 0002.003#34-producers — finite reserved-state checks of the exact source instructions.
namespace SDscan.Split.Line

def reservedChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset =>
    match codeAt (64*chunk+offset) with
    | none => true
    | some instruction => scanReserved instruction

end SDscan.Split.Line
