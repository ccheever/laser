import Validator.Lower.FragmentV1.Interface

/-!
[inferred] Lane B1 API, 2026-10-25. Byte offsets are relative to the image start;
labels consume no space and every instruction consumes exactly four bytes.
-- @ref LLP 0002.003#34-producers — a checked encoder and fixed-size layout for the scalar producer.
-/
namespace Validator.Lower.FragmentV1.Encode
open Arm64 Showcase.FragmentV1

abbrev EncodeError := CompileError
abbrev Label := String

inductive Item where
  | label (name : Label)
  | instruction (instruction : Instr)
  | branch (link : Bool) (target : Label)
  | branchCond (condition : BitVec 4) (target : Label)
  | compareBranch (width : Arm64.Width) (nonzero : Bool) (reg : Reg) (target : Label)
  | adr (reg : Reg) (target : Label)
  deriving Repr, DecidableEq

/-- Pool labels are the program constant names (including `$threshold`). -/
structure LayoutRequest where
  program : Program
  allocation : AllocationCandidate
  items : List Item
  entry : Label
  nodes : List NodeBoundary := []
  calls : List CallBoundary := []

/-- Concrete implementations are `Encoder.checkedEncode` and `Layout.layout`,
re-exported in namespace `Encode` by those modules. No execution theorem is
claimed by this executable API. -/
structure Operations where
  checkedEncode : Instr → Except EncodeError (BitVec 32)
  layout : LayoutRequest → Except CompileError Image

end Validator.Lower.FragmentV1.Encode
