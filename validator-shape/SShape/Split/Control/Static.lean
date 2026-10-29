import SShape.Split.Control.Data
import STune.Split.Control.ShapeChecks
import STune.Split.Control.FlowChecks

/-! [inferred] Check the proposed live relation at actual control edges,
including mapped continuations. The five changed regions are whole steps.
-- @ref LLP 0002.003#34-producers — validate every use of the local invariant.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def ordinary (index : Nat) : Bool := !(decide (76 ≤ index ∧ index < 91)) && (macroAt index).isNone

def boundary (index : Nat) : Bool := ordinary index || decide (index = 76 ∨ index = 80 ∨ index = 88) || (macroEntry index).isSome

def plainAddress : Address → Bool
  | .offset _ | .reg .. => true
  | _ => false

def destinationShape (index : Nat) (off : Addr) : Bool :=
  decide ((BitVec.ofNat 64 (4*index)+off).toNat%4 = 0 ∧
    (BitVec.ofNat 64 (4*index)+off).toNat < 17676)

def instructionForm (index : Nat) : Bool :=
  let instruction := Certificate.source index
  match instruction with
  | .memory _ _ _ rn mode => STune.Split.Control.memoryForm instruction && plainAddress mode &&
      decide (STune.Split.Control.addressData rn mode)
  | .branch _ off | .branchCond _ off => destinationShape index off
  | .compareBranch _ _ rt off | .testBranch _ rt _ off =>
      destinationShape index off && decide (rt.toNat < 30)
  | .branchReg rt ret => decide (rt = 30 ∧ ret = true)
  | .adr false rd off => decide (rd.toNat < 30 ∧ (BitVec.ofNat 64 (4*index)+off).toNat = 24108)
  | _ => SPromote.PureSound.supported instruction && match SPromote.Static.effects instruction with
      | none => false
      | some effect => effect.uses.all (fun q => dataKey q) && !effect.definitions.contains 30

def staticCheck (index : Nat) : Bool :=
  (live index).all dataKey &&
  ((actualEffects index).1.filter dataKey).all (live index).contains &&
  (realNext liveData.calls index).all (fun next => decide (next < 4419) &&
    ((live next).filter (fun q => q ∉ (actualEffects index).2)).all (live index).contains) &&
  (if ordinary index then instructionForm index && (match Certificate.source index with | .branchReg .. => true | _ => decide (index+1 < 4419)) else true) &&
  (if boundary index then (realNext liveData.calls index).all boundary else true) &&
  (match Certificate.source index with
   | .branch true _ => liveData.calls.contains index
   | _ => true)

def staticChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4419-64*chunk))).all (fun offset => staticCheck (64*chunk+offset))

#eval show IO Unit from do
  let failures := (List.range 4419).filter (fun index => !staticCheck index)
  IO.println s!"Control demand checks: {failures}"

end SShape.Split.Control
