/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeData
import SClean.RegisterPath

/-! [inferred] A small source-state checker for constant descriptor homes and
saved return sets. Successful checking is not yet the semantic invariant.
-- @ref LLP 0002.003#34-producers — rederive every dataflow transfer from actual instructions.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def destination (r : Row) (rd : Reg) (tag register : Nat) : Nat :=
  if register = rd.toNat then tag else regType r register

def branchPoint (index : Nat) (offset : Addr) : Nat := (BitVec.ofNat 64 (4*index)+offset).toNat/4
def callType (index : Nat) (offset : Addr) : Nat := 100+proposal.entries.findIdx (· == branchPoint index offset)

def definitions (i : Instr) : List Nat := ((SPromote.Static.effects i).map (·.definitions)).getD []

def afterType (index : Nat) (i : Instr) (r : Row) (register : Nat) : Nat :=
  match i with
  | .branch true offset => destination r 30 (callType index offset) register
  | .logical .x64 .orr false rd 31 (.shifted rn .lsl 0) => destination r rd (regType r rn.toNat) register
  | .addSub .x64 false false rd rn (.imm 64) => destination r rd (if regType r rn.toNat = 2 then 3 else 0) register
  | .memory true .x rt 6 (.offset offset) => destination r rt (slotType offset.toNat) register
  | _ => if register ∈ definitions i then 0 else regType r register

def validTag (tag : Nat) : Bool := decide (tag ∈ [1,2,3,100] ∨ (101 ≤ tag ∧ tag < 100+proposal.returns.size))

def memoryForm : Instr → Bool
  | .memory _ size _ 6 (.offset offset) => decide (size = .x ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904)
  | .memory _ _ _ 6 _ | .memory _ _ _ _ (.pre _) | .memory _ _ _ _ (.post _) | .pair .. | .literal .. => false
  | _ => true

def storeCheck (i : Instr) (r : Row) : Bool := match i with
  | .memory false .x rt 6 (.offset offset) => slotType offset.toNat == 0 || regType r rt.toNat == slotType offset.toNat
  | _ => true

def next (index : Nat) (i : Instr) (r : Row) : List Nat :=
  match i with
  | .branch _ offset => [branchPoint index offset]
  | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset => [index+1,branchPoint index offset]
  | .branchReg .. => if regType r 30 = 100 then [] else returnSites (regType r 30)
  | _ => [index+1]

def controlCheck (index : Nat) (i : Instr) (r : Row) : Bool :=
  match i with
  | .branch true offset => decide (101 ≤ callType index offset ∧ callType index offset < 100+proposal.returns.size) &&
      (returnSites (callType index offset)).contains (index+1) &&
      decide (BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*branchPoint index offset))
  | .branch false offset | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset =>
      decide (BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*branchPoint index offset))
  | .branchReg rn ret => decide (rn = 30 ∧ ret = true ∧ 100 ≤ regType r 30 ∧ regType r 30 < 100+proposal.returns.size)
  | _ => true

def check (index : Nat) : Bool :=
  let r := row index
  let i := instruction index
  !r.reachable ||
    (SPromote.Static.effects i).isSome && memoryForm i && SClean.RegisterPath.noWriteback i &&
    r.regs.all (fun pair => decide (pair.1 < 31) && validTag pair.2) && storeCheck i r && controlCheck index i r &&
    (next index i r).all r.next.contains && r.next.all (fun point => decide (point < 4359) && (row point).reachable &&
      (row point).regs.all (fun pair => afterType index i r pair.1 == pair.2))

def chunkCheck (chunk : Nat) : Bool := (List.range (min 64 (4359-64*chunk))).all (fun j => check (64*chunk+j))

def metadataCheck : Bool :=
  decide (proposal.entries.size = proposal.returns.size ∧ proposal.entries.size = 18) &&
  proposal.slots.all (fun cell => decide (cell.1%8 = 0 ∧ cell.1+8 ≤ 25904 ∧ cell.1 ∉ SPromote.Context.proposal.taken) && validTag cell.2) &&
  decide ((proposal.slots.map (·.1)).Nodup) && (row 0).reachable &&
  (row 0).regs.all (fun pair => decide (pair = (0,1) ∨ pair = (1,2) ∨ pair = (30,100)))

#eval IO.println s!"Helper descriptor typing failures: {((List.range 4359).filter (fun i => !check i))}"
#eval IO.println s!"Helper descriptor metadata: {metadataCheck}"

end SDscan.Split.Line.ScalarTyping.Typing
