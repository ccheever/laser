import Diag1k.LiteralMacro
import SDscan.Split.Line.RootData
import Layout.Dscan.SliceG.Searched

-- @ref LLP 0010.002#2-choices — stage table reads without assuming their equality.
namespace Diag1k.Gather
open Validator Arm64 Layout Layout.Dscan.SliceG
open SDscan.Split
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def rootInputs (chunk : Nat) : List (Line.RootRow × Instr × List (Nat × Line.RootRow)) :=
  (List.range (min 64 (4423-64*chunk))).filterMap fun k =>
    let i := 64*chunk+k
    (Line.codeAt i).map fun instruction =>
      (Line.rootRow i, instruction, (Line.successors Line.demandData.calls i instruction).map
        (fun next => (next,Line.rootRow next)))

def rootCheckInputs (inputs : List (Line.RootRow × Instr × List (Nat × Line.RootRow))) : Bool :=
  inputs.all fun (row,instruction,nexts) => decide (row.size = 33) &&
    nexts.all fun (next,nextRow) => decide (next ≤ 4423) && decide (nextRow.size = 33) &&
      (List.range 33).all fun slot =>
        decide (Line.rootAt nextRow slot &&& Line.rootAt (Line.rootTransfer instruction row) slot = Line.rootAt nextRow slot)

def root47Literal : List (Line.RootRow × Instr × List (Nat × Line.RootRow)) := literal% rootInputs 47

def demandInputs (chunk : Nat) : List (Nat × Instr × List Nat × List (Nat × List Nat)) :=
  (List.range (min 64 (4423-64*chunk))).filterMap fun k =>
    let i := 64*chunk+k
    (Line.codeAt i).map fun instruction =>
      (i,instruction,Line.live i,(Line.successors Line.demandData.calls i instruction).map
        (fun next => (next,Line.live next)))

def demandCheckInputs (inputs : List (Nat × Instr × List Nat × List (Nat × List Nat))) : Bool :=
  inputs.all fun (i,instruction,row,nexts) =>
    (Line.effects instruction).1.all row.contains &&
    nexts.all (fun (next,nextRow) => decide (next ≤ 4423) &&
      (nextRow.filter (fun key => key ∉ (Line.effects instruction).2)).all row.contains) &&
    (match instruction with | .branch true _ => Line.demandData.calls.contains i | _ => true)

def demand52Literal : List (Nat × Instr × List Nat × List (Nat × List Nat)) := literal% demandInputs 52

-- [observed] This pins actual word and decoded-instruction data. The bridge
-- checks all fields, whereas isSome alone does not force the contained value.
def blockDecoded (b : Block) : List (Option (BitVec 32) × Option Instr × Option (BitVec 32) × Option Instr) :=
  (List.range b.words).map fun k =>
    let a := pinnedRead (b.oldStart+k)
    let z := newRead (b.newStart+k)
    (a,a.bind decode,z,z.bind decode)

def b43Literal := literal% blockDecoded ⟨281,74,2424,.unchanged⟩
def b906Literal := literal% blockDecoded ⟨4254,1,297,.unchanged⟩

end Diag1k.Gather

namespace Diag1k.Gather
open Validator Arm64

def masks : List (BitVec 32 × BitVec 32) := forms.map fun f => (f.mask,f.bits)
def masksLiteral : List (BitVec 32 × BitVec 32) := literal% masks

def matchingMask (ms : List (BitVec 32 × BitVec 32)) (word : BitVec 32) : Option Nat :=
  (ms.zipIdx.find? fun (f,_) => word &&& f.1 == f.2).map Prod.snd

end Diag1k.Gather

namespace Diag1k.Gather
open Validator Arm64
open SDscan.Split

def rowBelow : List (BitVec 4) → List (BitVec 4) → Bool
  | [], [] => true
  | a::as, b::bs => decide (a &&& b = a) && rowBelow as bs
  | _, _ => false

def rootLinear (inputs : List (Line.RootRow × Instr × List (Nat × Line.RootRow))) : Bool :=
  inputs.all fun (row,instruction,nexts) => decide (row.size = 33) &&
    nexts.all fun (next,nextRow) => decide (next ≤ 4423) && decide (nextRow.size = 33) &&
      rowBelow nextRow.toList (Line.rootTransfer instruction row).toList

end Diag1k.Gather
