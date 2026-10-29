import STune.Split.Control.GraphCheck
import STune.Split.Control.LiveProposal
import STune.Split.Control.Shape
import STune.Split.Control.Address
import STune.Split.Control.PredicatesData

/-!
[inferred] These finite facts expose the actual call destinations and the
continuation's data demand. They assert no summary of a callee execution.
-- @ref LLP 0002.003#34-producers — keep real calls distinct from symbolic cuts.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

instance (base : Reg) (mode : Address) : Decidable (addressData base mode) := by
  unfold addressData readData
  cases mode <;> infer_instance

instance (instruction : Instr) : Decidable (predicateData instruction) := by
  cases instruction <;> unfold predicateData <;> infer_instance


def dataScalar (instruction : Instr) : Bool :=
  match SPromote.Static.effects instruction with
  | none => false
  | some effect => effect.uses.all (fun q => decide (dataLocation q)) && !effect.definitions.contains 30

def plainEntry (index : Nat) : Bool :=
  match proposal.blocks.find? (fun block => block.start == index) with
  | none => false
  | some block => block.claims.isEmpty && !block.flagsEqual

def callSite (index : Nat) : Bool :=
  match source index with
  | .branch true off => starts (destination index off) && plainEntry (destination index off) &&
      starts (index+1) && plainEntry (index+1) && controlLive.calls.contains index
  | _ => true

def semanticForm (instruction : Instr) (proposed : Option Instr) : Bool :=
  match instruction with
  | .memory _ _ rt rn mode => decide (addressData rn mode) &&
      proposed.toList.all (fun instruction => match instruction with
        | .memory _ _ dst base addr => decide (addressData base addr ∧ (rt = 30 ↔ dst = 30))
        | _ => false)
  | .adr false rd _ => decide (rd.toNat < 30) &&
      proposed.toList.all (fun instruction => match instruction with
        | .adr false dest _ => decide (dest.toNat < 30)
        | _ => false)
  | .branch .. | .branchReg .. => true
  | .branchCond .. | .compareBranch .. | .testBranch .. =>
      decide (predicateData instruction) && proposed.toList.all (fun i => decide (predicateData i))
  | _ => dataScalar instruction && proposed.toList.all dataScalar


def flowCheck (index : Nat) : Bool :=
  decide ((row index).sourceNext = (row index).targetNext) && callSite index &&
  (match source index with
  | .branchReg .. => true
  | _ => decide (index+1 < 6027)) &&
  semanticForm (source index) (selected index)

def flowChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (6027-64*chunk))).all (fun offset => flowCheck (64*chunk+offset))

#eval show IO Unit from do
  IO.println s!"Flow failures: {((List.range 6027).filter (fun i => !flowCheck i))}"

end STune.Split.Control
