import SDscan.Split.Quote.FramePointer.Trace

/-! [inferred] A small independent certificate selects actual x9 values
loaded from the root logical-length home. No constant-origin proposal is assumed.
-- @ref LLP 0002.003#34-producers — validate only the register facts needed for the root line search.
-/
namespace SDscan.Split.Quote.SourceN
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := quoteN9) "quote_n9%" : term
open Meta Elab Term in
@[term_elab quoteN9] unsafe def elabQuoteN9 : TermElab := fun _ _ => do
  let cells := (Array.range 4359).map fun i => match ConstModel.row i with
    | none => (false,false)
    | some registers => (true,registers[9]?.join == some (ConstModel.Tag.length 0))
  return toExpr ((Array.range 69).map fun chunk => cells.extract (64*chunk) (64*(chunk+1)))

def model : Array (Array (Bool × Bool)) := quote_n9%
def active (i : Nat) : Bool := ((model[i/64]?.getD #[])[i%64]?.getD (false,false)).1
def known9 (i : Nat) : Bool := ((model[i/64]?.getD #[])[i%64]?.getD (false,false)).2
def entryRegion (i : Nat) : Bool := decide (i ≤ 1)
def edge (i j : Nat) : Bool :=
  (!entryRegion j || decide (i = 0 ∧ j = 1)) &&
  (!known9 j || decide (Dead.code i = .memory true .x 9 6 (.offset 0x4a00)) || (known9 i && preserves9 (Dead.code i)))
def storeCheck (i : Nat) : Bool := match Dead.code i with
  | .memory false size rt base (.offset off) => if base == 6 then
      decide (size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904) &&
      (off != 0x4a00 || decide (i = 1 ∧ rt = 1) || (rt == 9 && known9 i))
    else true
  | _ => true

def pointCheck (i : Nat) : Bool := !active i || ((Dead.next i).all (fun j => active j && edge i j) && storeCheck i)
def checkChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all (fun k => pointCheck (64*chunk+k))

#eval show IO Unit from do
  IO.println s!"Logical-length failed points: {(List.range 4359).filter (fun i => !pointCheck i)}"
  IO.println s!"Root logical length at 70/76/77: {[70,76,77].map known9}"

end SDscan.Split.Quote.SourceN
