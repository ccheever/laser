import SDscan.Split.Line.RootSound

/-! [inferred] A small exact-value certificate for the two indirect startup
stores. Bits denote scratch, scratch+8 and zero; no loop trace is evaluated.
-- @ref LLP 0002.003#34-producers — derive initial root provenance from the actual startup instructions.
-/
namespace SDscan.Split.Line.Startup
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def sourceMask (row : RootRow) (ref : Nat) : BitVec 4 := if ref = 34 then 4 else rootSourceMask row ref

def action (row : RootRow) (instruction : Instr) : Option (Nat × Nat) :=
  let dst := fun rd ref => if rd.toNat < 31 then some (rd.toNat,ref) else none
  let zero := fun r => (rootRead row r).getLsbD 3
  match instruction with
  | .memory load .x rt 6 (.offset off) =>
    if off = 19664 then if load then dst rt 31 else some (31,rootRegisterRef rt)
    else if off = 19720 then if load then dst rt 32 else some (32,rootRegisterRef rt)
    else none
  | .logical .x64 .orr false rd 31 (.shifted rn .lsl 0) => dst rd (rootRegisterRef rn)
  | .moveWide _ .movz rd 0 _ => dst rd 33
  | .bitfield .x64 false rd rn 60 59 => if zero rn then dst rd 33 else none
  | .addSub .x64 false false rd rn (.shifted rm .lsl 0) =>
    if zero rm then dst rd (rootRegisterRef rn) else if zero rn then dst rd (rootRegisterRef rm) else none
  | .addSub .x64 false false rd rn (.imm 8) =>
    if (rootRead row rn).getLsbD 1 then dst rd 34 else none
  | _ => none

def transfer (row : RootRow) (instruction : Instr) : RootRow :=
  let erased := rootErase row (effects instruction).2
  match action row instruction with
  | none => erased
  | some (slot,ref) => erased.set! slot (sourceMask row ref)

def initial : RootRow := (Array.replicate 33 0).set! 5 2

def next (i : Nat) (instruction : Instr) : List Nat :=
  (successors demandData.calls i instruction).filter (· ≤ 76)

structure Data where
  rows : Array RootRow
  deriving Repr
deriving instance ToExpr for Data

syntax (name := startupRows) "startup_rows%" : term
open Meta Elab Term in
@[term_elab startupRows] unsafe def elabStartupRows : TermElab := fun _ _ => do
  let expr  := Lean.mkConst ``transfer
  let step ← evalExpr (RootRow → Instr → RootRow) (← inferType expr) expr
  let codeExpr  := Lean.mkConst ``codeAt
  let code ← evalExpr (Nat → Option Instr) (← inferType codeExpr) codeExpr
  let nextExpr  := Lean.mkConst ``next
  let outgoing ← evalExpr (Nat → Instr → List Nat) (← inferType nextExpr) nextExpr
  let initialExpr  := Lean.mkConst ``initial
  let start ← evalExpr RootRow (← inferType initialExpr) initialExpr
  let mut rows := Array.replicate 77 (Array.replicate 33 (15 : BitVec 4))
  rows := rows.set! 0 start
  for _ in [:100] do
    let before := rows
    for i in [:76] do
      if let some instruction := code i then
        let after := step rows[i]! instruction
        for j in outgoing i instruction do
          rows := rows.set! j ((Array.range 33).map fun slot => rows[j]![slot]! &&& after[slot]!)
    if before == rows then break
  logInfo m!"Startup rows: before58 x1={rows[58]![1]!}; before66 x1={rows[66]![1]!}"
  return toExpr (Data.mk rows)

def data : Data := startup_rows%
def row (index : Nat) : RootRow := data.rows[index]?.getD #[]
def check (index : Nat) : Bool :=
  decide ((row index).size = 33) && match codeAt index with
  | none => false
  | some instruction => (next index instruction).all fun j =>
    decide ((row j).size = 33) && (List.range 33).all fun slot =>
      decide (rootAt (row j) slot &&& rootAt (transfer (row index) instruction) slot = rootAt (row j) slot)

theorem checked : (List.range 76).all check = true := by decide +kernel
theorem initial_pin : row 0 = initial := by decide +kernel
theorem pointer_masks : rootAt (row 58) 1 = 2 ∧ rootAt (row 66) 1 = 4 := by decide +kernel

#print axioms checked
end SDscan.Split.Line.Startup
