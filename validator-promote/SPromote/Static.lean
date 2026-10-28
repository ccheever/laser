import SPromote.Liveness
import SInline.Compilation

/-!
[inferred] Typed instruction summaries and untrusted literal certificate data.
The original Python allocator remains the sole proposal mechanism. Every use
of its data in a semantic theorem must pass the checks defined here.
-- @ref LLP 0002.003#118-s4-the-route — check the actual source instructions, not the allocator's disassembly strings.
-/
namespace SPromote.Static
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Effects where
  uses : List Nat
  definitions : List Nat
  deriving Repr, DecidableEq, BEq

structure Row where
  index : Nat
  live : List Nat
  uses : List Nat
  definitions : List Nat
  successors : List Nat
  out : List Nat
  call : Bool
  deriving Repr, DecidableEq, BEq

deriving instance ToExpr for Row

structure Block where
  start : Nat
  code : Array Arm64.Instr
  rows : Array Row
  deriving Repr

deriving instance ToExpr for Block

private def certificate : IO Json := do
  let path : System.FilePath := "raw/promote/certificate.json"
  unless ← path.pathExists do
    throw (IO.userError "run python3 certificate.py after screen.py prepare before checking the instance")
  IO.ofExcept (Json.parse (← IO.FS.readFile path))

syntax (name := codeSnapshot) "promotion_source_code%" : term
open Meta Elab Term in
@[term_elab codeSnapshot] unsafe def elabCodeSnapshot : TermElab := fun _ _ => do
  let type := mkApp (mkConst ``List [0]) (mkConst ``Arm64.Instr)
  let value ← evalExpr (List Arm64.Instr) type
    (mkApp (mkConst ``Image.intentions) (mkConst ``SInline.inlineRecipeImage))
  return toExpr value.toArray

syntax (name := planSnapshot) "promotion_plan%" : term
open Meta Elab Term in
@[term_elab planSnapshot] unsafe def elabPlanSnapshot : TermElab := fun _ _ => do
  let data ← certificate
  let allocation ← IO.ofExcept ((← IO.ofExcept (data.getObjVal? "allocation")).getObj?)
  let mut packed : Nat := 0
  for (key,value) in allocation.toArray do
    let offset ← match key.toNat? with
      | some offset => pure offset
      | none => throwError "invalid proposed allocation offset"
    let color ← IO.ofExcept value.getNat?
    unless offset % 8 == 0 && color > 0 && color < 31 do throwError "invalid proposed allocation pair"
    packed := packed ||| (color <<< (5*(offset/8)))
  return toExpr packed

private def natField (row : Json) (field : String) : IO Nat :=
  IO.ofExcept (row.getObjValAs? Nat field)

private def listField (row : Json) (field : String) : IO (List Nat) :=
  IO.ofExcept (row.getObjValAs? (List Nat) field)

syntax (name := rowsSnapshot) "promotion_rows%" : term
private def proposedRows : IO (Array Row) := do
  let data ← certificate
  let nodes ← IO.ofExcept ((← IO.ofExcept (data.getObjVal? "nodes")).getArr?)
  let allocation ← IO.ofExcept ((← IO.ofExcept (data.getObjVal? "allocation")).getObj?)
  let moved := fun location : Nat => location < 100000 ||
    (allocation.toArray.any (fun entry => entry.1 == toString (location-100000)))
  let rows ← nodes.mapM fun row => do
    let pc ← natField row "pc"
    unless pc % 4 == 0 do throw (IO.userError "unaligned source position")
    let successors := (← listField row "successors").map (·/4)
    return Row.mk (pc/4) ((← listField row "live").filter moved) ((← listField row "uses").filter moved)
      ((← listField row "definitions").filter moved) successors ((← listField row "out").filter moved)
      (← IO.ofExcept (row.getObjValAs? Bool "call"))
  return rows

open Meta Elab Term in
@[term_elab rowsSnapshot] unsafe def elabRowsSnapshot : TermElab := fun _ _ => do
  return toExpr (← proposedRows)

syntax (name := blocksSnapshot) "promotion_blocks%" : term
open Meta Elab Term in
@[term_elab blocksSnapshot] unsafe def elabBlocksSnapshot : TermElab := fun _ _ => do
  let type := mkApp (mkConst ``List [0]) (mkConst ``Arm64.Instr)
  let code ← evalExpr (List Arm64.Instr) type
    (mkApp (mkConst ``Image.intentions) (mkConst ``SInline.inlineRecipeImage))
  let rows ← proposedRows
  let code := code.toArray
  let blocks := (Array.range ((code.size+63)/64)).map fun block =>
    Block.mk (64*block) (code.extract (64*block) (64*(block+1)))
      (rows.extract (64*block) (64*(block+1)))
  return toExpr blocks

def sourceCode : Array Arm64.Instr := promotion_source_code%
def packedAllocation : Nat := promotion_plan%
def rows : Array Row := promotion_rows%
def blocks : Array Block := promotion_blocks%

def color (offset : Nat) : Nat := (packedAllocation >>> (5*(offset/8))) % 32

def plan (location : Nat) : Nat :=
  if location < 100000 then location
  else
    let offset := location-100000
    if offset % 8 = 0 && color offset ≠ 0 then color offset else location

def addressTaken : List Nat := (List.range sourceCode.size).filterMap fun index =>
  match sourceCode[index]?, sourceCode[index+1]? with
  | some (Arm64.Instr.moveWide .x64 .movz rd immediate 0),
      some (Arm64.Instr.addSub .x64 false false destination base (.shifted rhs .lsl 0)) =>
    if rd == destination && rd == rhs && base.toNat == 6 then some immediate.toNat else none
  | _, _ => none

def directCandidates : List Nat :=
  (SInline.Stage.allocation.frames.flatMap fun frame =>
    (frame.homes.filter (fun home => !home.indirect && home.register.isNone)).map
      (fun home => frame.offset+home.offset) ++ frame.temporaries.map (frame.offset+·)).filter
    (fun offset => offset ∉ addressTaken)

def register (r : Arm64.Reg) : List Nat := if r.toNat < 31 then [r.toNat] else []

def operand : Arm64.Operand → List Nat
  | .imm _ => []
  | .shifted r .. | .extended r .. => register r

def destination (r : Arm64.Reg) (flags : Bool := false) : List Nat :=
  register r ++ if flags then [32] else []

def addressInputs : Arm64.Address → List Nat
  | .reg r .. => register r
  | _ => []

def insert (value : Nat) : List Nat → List Nat
  | [] => [value]
  | head :: tail =>
    if value = head then head :: tail
    else if value < head then value :: head :: tail
    else head :: insert value tail

def ordered : List Nat → List Nat
  | [] => []
  | head :: tail => insert head (ordered tail)

def normalize (effects : Effects) : Effects :=
  ⟨ordered effects.uses, ordered effects.definitions⟩

/-- Candidate private scalar words augment the physical-register read/write
sets. This is a syntactic summary; unknown memory accesses still need framing. -/
def effects (i : Arm64.Instr) : Option Effects := do
  let result ← match i with
  | .addSub _ _ flags rd rn rhs => pure ⟨register rn ++ operand rhs, destination rd flags⟩
  | .logical _ operation _ rd rn rhs => pure ⟨register rn ++ operand rhs, destination rd (operation == .ands)⟩
  | .moveWide _ operation rd .. => pure ⟨if operation == .movk then register rd else [], destination rd⟩
  | .bitfield _ _ rd rn .. | .bit _ _ rd rn => pure ⟨register rn, destination rd⟩
  | .shiftVar _ _ rd rn rm => pure ⟨register rn ++ register rm, destination rd⟩
  | .multiply _ _ rd rn rm ra => pure ⟨register rn ++ register rm ++ register ra, destination rd⟩
  | .adr _ rd _ => pure ⟨[], destination rd⟩
  | .branch false _ => pure ⟨[], []⟩
  | .branch true _ => pure ⟨[6], ((List.range 31).filter (fun r => r != 6 && r != 18)) ++ [32]⟩
  | .branchCond .. => pure ⟨[32], []⟩
  | .compareBranch _ _ rt _ | .testBranch _ rt .. => pure ⟨register rt, []⟩
  | .branchReg rn _ => pure ⟨register rn, []⟩
  | .select _ _ rd rn rm _ => pure ⟨register rn ++ register rm ++ [32], destination rd⟩
  | .memory load size rt rn address => do
    let physicalUses := register rn ++ addressInputs address ++ if load then [] else register rt
    let physicalDefs := if load then destination rt else []
    let slot := match size, rn.toNat, address with
      | .x, 6, .offset off =>
        if plan (100000+off.toNat) ≠ 100000+off.toNat then [100000+off.toNat] else []
      | _, _, _ => []
    pure ⟨physicalUses ++ if load then slot else [], physicalDefs ++ if load then [] else slot⟩
  | _ => none
  return normalize result

def isCall : Arm64.Instr → Bool | .branch true _ => true | _ => false

def successorIndices (index : Nat) (i : Arm64.Instr) : List Nat :=
  let target := fun off : BitVec 64 => (BitVec.ofNat 64 (4*index)+off).toNat/4
  match i with
  | .branch false off => [target off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [index+1,target off]
  | .branchReg .. => []
  | _ => if index+1 < sourceCode.size then [index+1] else []

def rowShape (row : Row) : Bool :=
  match sourceCode[row.index]?, effects (sourceCode[row.index]?.getD (.branch false 0)) with
  | some instruction, some summary =>
    row.uses == summary.uses && row.definitions == summary.definitions &&
    row.call == isCall instruction && row.successors == successorIndices row.index instruction
  | _, _ => false

def rowLive (row : Row) : Bool :=
  row.uses.all row.live.contains &&
  row.out.all (fun q => row.definitions.contains q || row.live.contains q) &&
  row.definitions.all (fun d => row.out.all (fun q =>
    decide (q = d) || decide (plan q ≠ plan d) || (row.call && decide (100000 ≤ q))))

def rowCheck (row : Row) : Bool := rowShape row && rowLive row

def rowShapeIn (block : Block) (row : Row) : Bool :=
  match block.code[row.index-block.start]?,
      effects (block.code[row.index-block.start]?.getD (.branch false 0)) with
  | some instruction, some summary =>
    row.uses == summary.uses && row.definitions == summary.definitions &&
    row.call == isCall instruction && row.successors == successorIndices row.index instruction
  | _, _ => false

def blockCheck (block : Block) : Bool :=
  block.code.size == block.rows.size &&
    block.rows.zipIdx.all (fun pair => pair.1.index == block.start+pair.2 &&
      rowShapeIn block pair.1 && rowLive pair.1)

theorem row_live_noncall (row : Row) (checked : rowCheck row = true) (noncall : row.call = false) :
    Liveness.Valid plan ⟨row.live,row.uses,row.definitions,row.successors⟩ row.out := by
  apply Liveness.check_sound
  have h : rowLive row = true := by
    simp only [rowCheck, Bool.and_eq_true] at checked
    exact checked.2
  simpa only [rowLive, Liveness.check, Liveness.inputs, Liveness.carried,
    Liveness.interference, noncall, Bool.false_and, Bool.or_false] using h

end SPromote.Static
