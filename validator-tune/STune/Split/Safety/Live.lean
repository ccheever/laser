import STune.Split.Safety.Facts

/-! [inferred] An additional literal check exposes exactly the semantic
operand/carry premises used by replay. It recomputes them from instructions;
it does not infer machine behavior from the demand generator.
-- @ref LLP 0002.003#34-producers — expose direct scalar and memory support obligations.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

namespace Live

def subset (left right : List Nat) : Bool := left.all (fun q => decide (q ∈ right))
def carry (out live : List Nat) (defined : Nat) : Bool := out.all (fun q => decide (q ≠ defined → q ∈ live))

def addressInputs (base : Reg) (mode : Address) := SPromote.Static.register base ++ SPromote.Static.addressInputs mode

def payloadNeeded (instruction : Instr) (memoryOut : List Nat) : Bool :=
  match instruction with
  | .memory false size _ base mode =>
    if size = .x ∧ base = 6 then match mode with
      | .offset offset => decide (offset.toNat ∈ memoryOut)
      | _ => true
    else true
  | _ => false

def loadMemory (size : Size) (destination base : Reg) (mode : Address) (out memoryLive : List Nat) : Bool :=
  if destination.toNat ∈ out then
    if size = .x then
      if base = 6 then match mode with
        | .offset offset => decide (offset.toNat ∈ memoryLive)
        | _ => subset SClean.Demand.proposal.taken memoryLive
      else subset SClean.Demand.proposal.taken memoryLive
    else true
  else true

def scalar (live out : List Nat) (instruction : Instr) : Bool :=
  let row := Forms.scalarRow live out instruction
  decide (SClean.Demand.effects row instruction = some ⟨row.uses,row.definitions⟩) &&
    subset row.uses row.live && row.out.all (fun q => decide (q ∈ row.definitions ∨ q ∈ row.live))

def side (instruction : Option Instr) (live out memoryLive memoryOut : List Nat) : Bool :=
  match instruction with
  | none => subset out live
  | some value => match value with
    | .memory load size rt rn mode =>
      subset (addressInputs rn mode) live &&
        (if load then carry out live rt.toNat && loadMemory size rt rn mode out memoryLive
         else subset out live && (!payloadNeeded value memoryOut || subset (SPromote.Static.register rt) live))
    | .adr false rd _ => carry out live rd.toNat
    | .branch true _ | .branchReg 30 true => subset out live
    | .branch false _ => subset out live
    | .branchCond .. | .compareBranch .. | .testBranch .. =>
      subset out live && match SPromote.Static.effects value with | none => false | some effects => subset effects.uses live
    | _ => scalar live out value

def memory (instruction : Option Instr) (before after : List Nat) : Bool :=
  match instruction with
  | some (.memory false size _ base mode) =>
    if size = .x ∧ base = 6 then match mode with
      | .offset offset => after.all (fun cell => decide (cell ≠ offset.toNat → cell ∈ before))
      | _ => subset after before
    else subset after before
  | _ => subset after before

def row (node : SClean.Demand.Row) : Bool :=
  let demand := Local.rowAt node.context node.index
  side (Local.sourceOption node.index) demand.sourceLive demand.sourceOut demand.memoryLive demand.memoryOut &&
    side (Local.targetOption node.index) demand.targetLive demand.targetOut demand.memoryLive demand.memoryOut &&
    memory (Local.sourceOption node.index) demand.memoryLive demand.memoryOut

def chunk (number : Nat) : Bool := (SClean.Demand.proposal.rows[number]?.getD #[]).all row

#eval show IO Unit from do
  let failed := (Array.range 135).filter (fun number => !chunk number)
  IO.println s!"Direct safety operand/carry chunks failing: {failed.toList}"

end Live
end STune.Split.Safety
