import SPromote.Target
import SPromote.Abstract
import SPromote.Copies

/-!
[inferred] Check the proposed ordinary-promotion image instruction by
instruction. Source and target lookups use bounded literal blocks; no layout
pass or machine-inlining transformation is admitted by this checker.
-- @ref LLP 0002.003#118-s4-the-route — validate exact private-home rewrites, spills and relocation on the fixed image.
-/
namespace SPromote.TargetCheck
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static Target
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def bytePoint (oldByte : Nat) : Nat :=
  if oldByte < 4*8967 then 4*point (oldByte/4)+oldByte%4 else oldByte+72

def relocatedOffset (index newIndex : Nat) (offset : Addr) : Addr :=
  BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat) - BitVec.ofNat 64 (4*newIndex)

def relocated (index newIndex : Nat) : Arm64.Instr → Arm64.Instr
  | .branch link offset => .branch link (relocatedOffset index newIndex offset)
  | .branchCond condition offset => .branchCond condition (relocatedOffset index newIndex offset)
  | .compareBranch width nonzero register offset => .compareBranch width nonzero register (relocatedOffset index newIndex offset)
  | .testBranch nonzero register bit offset => .testBranch nonzero register bit (relocatedOffset index newIndex offset)
  | .adr false destination offset => .adr false destination (relocatedOffset index newIndex offset)
  | instruction => instruction

def expected : Arm64.Instr → Arm64.Instr
  | .memory load .x rt 6 (.offset offset) =>
    let location := 100000+offset.toNat
    if plan location ≠ location then
      let allocated := BitVec.ofNat 5 (plan location)
      if load then Transform.move rt allocated else Transform.move allocated rt
    else .memory load .x rt 6 (.offset offset)
  | instruction => instruction

def expectedSpill (load : Bool) (location : Nat) : Arm64.Instr :=
  .memory load .x (BitVec.ofNat 5 (plan location)) 6 (.offset (BitVec.ofNat 64 (location-100000)))

def crossingCheck (row : Row) : Bool :=
  let saved := callAt row.index
  if row.call then
    decide (saved = row.out.filter (fun location => Abstract.assigned location && row.live.contains location)) &&
      Copies.check (saved.map (fun location => (location,plan location))) &&
      Copies.check (saved.map (fun location => (plan location,location)))
  else decide (saved = [])

def spillCheck (row : Row) : Bool :=
  let saved := callAt row.index
  saved.zipIdx.all (fun pair =>
    decide (instructionAt (point row.index+pair.2) = expectedSpill false pair.1) &&
    decide (instructionAt (point row.index+saved.length+1+pair.2) = expectedSpill true pair.1))

def mainCheck (row : Row) (instruction : Arm64.Instr) : Bool :=
  let index := point row.index+(callAt row.index).length
  decide (instructionAt index = relocated row.index index (expected instruction))

def rowCheck (row : Row) (instruction : Arm64.Instr) : Bool :=
  crossingCheck row && spillCheck row && mainCheck row instruction &&
    decide (point (row.index+1) = point row.index+1+2*(callAt row.index).length)

def blockCheck (index : Nat) : Bool :=
  match blocks[index]? with
  | none => false
  | some block => block.rows.zipIdx.all (fun pair =>
    match block.code[pair.2]? with
    | none => false
    | some instruction => rowCheck pair.1 instruction)

def callsWellFormed : Bool :=
  decide ((calls.map (·.index)).Nodup) && calls.all (fun site => decide (site.index < 8967))

def colorsAllowed : Bool := (List.range 3238).all (fun slot =>
  let register := color (8*slot)
  register == 0 || [3,4,5,7,8,9,10,11,12,13,14,15,19,20,21,22,23,24,25,26,27,28].contains register)

def resumes : Bool := blocks.all (fun block => block.rows.all (fun row =>
  if row.call then
    match (blocks[(row.index+1)/64]?.getD ⟨0,#[],#[]⟩).rows[(row.index+1)%64]? with
    | none => false
    | some next => (next.live.filter (fun location => location < 100000)) == [6]
  else true))

#eval show IO Unit from do
  let bad := (Array.range blocks.size).filter (fun index => !blockCheck index)
  IO.println s!"Exact promotion proposal: {blocks.size} source blocks; rewrite failures {bad.toList}; calls {callsWellFormed}; colors {colorsAllowed}; resumes {resumes}"
  for index in bad.take 3 do
    let block := blocks[index]?.getD ⟨0,#[],#[]⟩
    for pair in block.rows.zipIdx do
      let instruction := block.code[pair.2]?.getD (.branch false 0)
      unless rowCheck pair.1 instruction do
        IO.println s!"rewrite mismatch at {pair.1.index}; crossing {crossingCheck pair.1}; spills {spillCheck pair.1}; main {mainCheck pair.1 instruction}"
  unless bad.isEmpty && callsWellFormed && colorsAllowed && resumes do
    throw (IO.userError "exact promotion certificate mismatch")

end SPromote.TargetCheck
