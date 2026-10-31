import SDscan.DecodeCheck
import Validator.Lower.Instructions

/-! [observed] Literal decoded data for the two exact quote regions.
-- @ref LLP 0002.003#34-producers — evaluation proposes instructions; the kernel checks their words.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := quoteRegions) "quote_regions%" : term
open Meta Elab Term in
@[term_elab quoteRegions] unsafe def elabQuoteRegions : TermElab := fun _ _ => do
  let source := (List.range 51).map fun j =>
    (Arm64.decode (WordTransport.wordAt 2 (3669+j))).getD (.branch false 0)
  let target := (List.range 31).map fun j =>
    (Arm64.decode (WordTransport.wordAt 3 (4392+j))).getD (.branch false 0)
  return toExpr (source.toArray,target.toArray)

def regions : Array Arm64.Instr × Array Arm64.Instr := quote_regions%
def scalar (i : Nat) : Arm64.Instr := regions.1[i-3669]?.getD (.branch false 0)
def vector (i : Nat) : Arm64.Instr := regions.2[i-4392]?.getD (.branch false 0)

theorem scalar_pin : (List.range 51).all (fun j =>
    decide (Arm64.decode (WordTransport.wordAt 2 (3669+j)) = some (scalar (3669+j)))) = true := by decide +kernel

theorem vector_pin : (List.range 31).all (fun j =>
    decide (Arm64.decode (WordTransport.wordAt 3 (4392+j)) = some (vector (4392+j)))) = true := by decide +kernel

def scalarPath (indices : List Nat) : List Arm64.Instr := indices.map scalar
def vectorPath (indices : List Nat) : List Arm64.Instr := indices.map vector

def setup : List Arm64.Instr := vectorPath [4394,4395,4396,4397]
def classify : List Arm64.Instr := vectorPath [4398,4399,4400,4401,4402,4403,4404,4405,4406]
def hit : List Arm64.Instr := vectorPath [4412,4413,4414,4415,4416,4417,4418,4419,4420,4421,4422]
def advance : List Arm64.Instr := vectorPath [4407,4408,4409,4410]
def one : List Arm64.Instr := scalarPath [3669,3670,3671,3672,3673,3674,3675,3676]
def ordinaryTail : List Arm64.Instr := scalarPath [3677,3681,3682,3718]

theorem setup_eq : setup = [
    .memory true .x 1 6 (.offset 0x47c8),
    .vecMovi 1 34 false, .vecMovi 2 92 false, .vecMovi 3 10 false] := rfl

theorem classify_eq : classify = [
    .addSub .x64 false false 8 1 (.shifted 11 .lsl 0),
    .memory true .q 0 8 (.offset 0),
    .vecCompare .eq 4 0 (some 1), .vecCompare .eq 5 0 (some 2),
    .vecCompare .eq 0 0 (some 3),
    .vecLogical .orr 0 0 4, .vecLogical .orr 0 0 5,
    .vecShrn 0 0 4, .vecToGP .x64 64 0 0 0] := rfl

#print axioms scalar_pin
#print axioms vector_pin
end SDscan.Split.Quote
