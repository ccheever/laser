import SDscan.Split.Line.Prior.Domain

-- @ref LLP 0002.003#34-producers — check operand bounds on each actual source instruction.
namespace SDscan.Split.Line.Prior
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def keyCheck (i : Nat) : Bool := match codeAt i with
  | none => true
  | some instruction => (effects instruction).1.all (fun key => decide (key < 96))
def keyChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset => keyCheck (64*chunk+offset)
end SDscan.Split.Line.Prior
