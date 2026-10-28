import SPromote.TargetCheck
import SPromote.SummarySound

/-!
[inferred] Finite CFG-boundary and source-shape obligations supplement local
write checks. In particular, an out set must cover every actual successor's
live set; an unconnected local liveness annotation would be insufficient.
-- @ref LLP 0002.003#118-s4-the-route — certify joins, frame-base use, returns and address-taken exclusion.
-/
namespace SPromote.SourceShape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def sourceRow (index : Nat) : Option Row :=
  (blocks[index/64]?.getD ⟨0,#[],#[]⟩).rows[index%64]?

def owner (index : Nat) : Nat :=
  Abstract.entries.foldl (fun current entry => if entry ≤ index then max current entry else current) 0

def edges (row : Row) : Bool := row.successors.all (fun next =>
  match sourceRow next with
  | none => false
  | some successor => successor.live.all row.out.contains)

def returnShape (row : Row) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .branchReg register returned =>
    decide (register.toNat = 30) && returned &&
      if owner row.index = 0 then
        [0,1,2,6,19,20,21,22,23,24,25,26,27,28,30].all row.out.contains
      else [6,30].all row.out.contains
  | _ => true

def scalarAddressing : Arm64.Instr → Bool
  | .memory _ .q .. => false
  | .memory _ _ _ _ (.offset _) => true
  | .memory .. => false
  | .adr true .. => false
  | _ => true

def frameUse (row : Row) (instruction : Arm64.Instr) : Bool :=
  if !row.uses.contains 6 then true
  else match instruction with
    | .memory _ _ _ 6 (.offset _) => true
    | .branch true _ => true
    | .addSub .x64 false false _ 6 (.shifted input .lsl 0) =>
      if !(Abstract.atIndex row.index).reachable then true else
      match Abstract.constant (Abstract.atIndex row.index) input with
      | some offset => decide (offset.toNat % 8 = 0) && decide (color offset.toNat = 0)
      | none => false
    | _ => false

def linkUse (row : Row) (instruction : Arm64.Instr) : Bool :=
  if !row.uses.contains 30 && !row.definitions.contains 30 then true
  else match instruction with
    | .memory _ .x 30 6 (.offset _) => true
    | .branch true _ => true
    | .branchReg 30 true => true
    | _ => false

def rowCheck (row : Row) (instruction : Arm64.Instr) : Bool :=
  edges row && returnShape row instruction && scalarAddressing instruction &&
    frameUse row instruction && linkUse row instruction &&
    !row.definitions.contains 6 && !row.definitions.contains 18 &&
    (row.call || !row.definitions.contains 29)

def blockCheck (index : Nat) : Bool :=
  match blocks[index]? with
  | none => false
  | some block => block.rows.zipIdx.all (fun pair =>
    match block.code[pair.2]? with
    | none => false
    | some instruction => rowCheck pair.1 instruction)

def entryShape : Bool := Abstract.entries.all (fun entry =>
  let position := if entry = 0 then 7 else entry
  match (blocks[position/64]?.getD ⟨0,#[],#[]⟩).code[position%64]? with
  | some (.memory false .x 30 6 (.offset offset)) =>
    decide (offset.toNat % 8 = 0) && decide (offset.toNat+8 ≤ 25904) &&
      decide (color offset.toNat = 0)
  | _ => false)

#eval show IO Unit from do
  let bad := (Array.range blocks.size).filter (fun index => !blockCheck index)
  IO.println s!"Source shape proposal: failing blocks {bad.toList}; callee entries {entryShape}"
  for index in bad.take 4 do
    let block := blocks[index]?.getD ⟨0,#[],#[]⟩
    for pair in block.rows.zipIdx do
      let instruction := block.code[pair.2]?.getD (.branch false 0)
      unless rowCheck pair.1 instruction do
        IO.println s!"source shape mismatch at {pair.1.index}; edges {edges pair.1}; return {returnShape pair.1 instruction}; frame {frameUse pair.1 instruction}; link {linkUse pair.1 instruction}; instruction {repr instruction}"
  unless bad.isEmpty && entryShape do throw (IO.userError "source shape certificate mismatch")

end SPromote.SourceShape
