import SShape.Split.Values.SiteFacts
import SClean.RegisterPath

-- @ref LLP 0002.003#34-producers — validate the small operand and boundary facts used by the local adapter.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def boundary (index : Nat) : Bool :=
  !decide (76 < index ∧ index < 91) && Certificate.proposal.macros.toList.all
    (fun m => !decide (m.start < index ∧ index < m.stop))

def memoryPins (instruction : Instr) (uses : List Nat) : Bool :=
  match instruction with
  | .memory load _ rt rn mode =>
    decide (rt.toNat < 31 ∧ rn.toNat < 31) &&
    Checker.subset (SPromote.Static.register rn ++ SPromote.Static.addressInputs mode ++
      (if load then [] else SPromote.Static.register rt)) uses &&
    (match mode with | .reg index _ _ => decide (index.toNat < 31) | _ => true)
  | .branchCond .. => decide (32 ∈ uses)
  | .compareBranch _ _ r _ | .testBranch _ r _ _ => Checker.subset (SPromote.Static.register r) uses
  | _ => true

def fixedDefs (instruction : Instr) (defs : List Nat) : Bool :=
  match instruction with
  | .memory load _ rt _ _ => decide (defs = if load then SPromote.Static.register rt else [])
  | .branch true _ => decide (defs = [30])
  | .branch false _ | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => decide (defs = [])
  | .adr false rd _ => decide (defs = SPromote.Static.register rd)
  | _ => true

def branchAlignment (index : Nat) (instruction : Instr) : Bool :=
  match instruction with
  | .branch _ off | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off =>
    decide ((BitVec.ofNat 64 (4*index)+off).toNat%4 = 0)
  | _ => true

def smallShape (index : Nat) : Bool := memoryPins (Certificate.source index) (demand index).uses &&
  fixedDefs (Certificate.source index) (demand index).defs && branchAlignment index (Certificate.source index)

def smallCheck (index : Nat) : Bool :=
  (demand index).live.all (fun q => decide (q < 31 ∨ q = 32)) &&
  smallShape index &&
  (match Certificate.source index with
   | .adr false _ off => decide (17676 ≤ (BitVec.ofNat 64 (4*index)+off).toNat)
   | _ => true) &&
  (if boundary index && !special index then (demand index).next.all boundary else true) &&
  (if boundary index && special index then decide (index ∈ [76,3362,3390,1844,3934]) else true)

def smallChunk (chunk : Nat) : Bool :=
  (List.range (min 512 (4419-512*chunk))).all (fun j => smallCheck (512*chunk+j))

end SShape.Split.Values
