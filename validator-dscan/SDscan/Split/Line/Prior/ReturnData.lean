import SDscan.Split.Line.Prior.DeadData

/-! [inferred] A proposed LR-origin analysis carries call-site bit sets
through actual source BL, spill and reload words. Unreached old scalar call
sites cannot create a return origin by themselves.
-- @ref LLP 0002.003#34-producers — refine the contextual CFG without assuming a target execution.
-/
namespace SDscan.Split.Line.Prior.Returns
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Data where
  rows : Array (Array Nat)
  homes : Array Nat
  deriving Repr
deriving instance ToExpr for Data

def callBit (index : Nat) : Nat := 1 <<< (1+demandData.calls.idxOf index)
def slotIndex (offset : Nat) : Nat := SPromote.Context.links.idxOf offset
def post (homes : Array Nat) (before : Nat) (i : Nat) : Instr → Nat
  | .branch true _ => callBit i
  | .memory true .x 30 6 (.offset off) => homes[slotIndex off.toNat]?.getD 0
  | _ => before
def next (before i : Nat) (instruction : Instr) : List Nat := match instruction with
  | .branchReg .. => (if before.testBit 0 then [4423] else []) ++
      demandData.calls.filterMap (fun call => if before.testBit (1+demandData.calls.idxOf call) then some (call+1) else none)
  | _ => successors demandData.calls i instruction

syntax (name := returnData) "line_return_data%" : term
open Meta Elab Term in
@[term_elab returnData] unsafe def elabReturnData : TermElab := fun _ _ => do
  let codeExpr := Lean.mkConst ``codeAt
  let code ← evalExpr (Nat → Option Instr) (← inferType codeExpr) codeExpr
  let nextExpr := Lean.mkConst ``next
  let outgoing ← evalExpr (Nat → Nat → Instr → List Nat) (← inferType nextExpr) nextExpr
  let postExpr := Lean.mkConst ``post
  let transfer ← evalExpr (Array Nat → Nat → Nat → Instr → Nat) (← inferType postExpr) postExpr
  let instructions := (Array.range 4423).map code
  let mut rows : Array Nat := (Array.replicate 4424 0).set! 0 1
  let mut homes : Array Nat := Array.replicate SPromote.Context.links.length 0
  let mut changed := true
  let mut rounds : Nat := 0
  while changed && rounds < 10000 do
    rounds := rounds+1
    changed := false
    for i in [:4423] do
      if rows[i]! != 0 then
        if let some instruction := instructions[i]! then
          if let .memory false .x 30 6 (.offset off) := instruction then
            let slot := slotIndex off.toNat
            let value := homes[slot]! ||| rows[i]!
            if homes[slot]! != value then
              homes := homes.set! slot value
              changed := true
          let result := transfer homes rows[i]! i instruction
          for j in outgoing rows[i]! i instruction do
            let value := rows[j]! ||| result
            if rows[j]! != value then
              rows := rows.set! j value
              changed := true
  logInfo m!"Return proposal: {rounds} rounds; old inline continuation3407 mask={rows[3407]!}; old helper1866 mask={rows[1866]!}"
  return toExpr (Data.mk ((Array.range 70).map fun b => rows.extract (64*b) (min 4424 (64*(b+1)))) homes)

def data : Data := line_return_data%
def row (i : Nat) : Nat := (data.rows[i/64]?.getD #[])[i%64]?.getD 0
def home (offset : Nat) : Nat := data.homes[slotIndex offset]?.getD 0
def outgoing (i : Nat) (instruction : Instr) : List Nat := next (row i) i instruction
def check (i : Nat) : Bool := match codeAt i with
  | none => true
  | some instruction => if row i = 0 then true else
    let result := post data.homes (row i) i instruction
    (outgoing i instruction).all (fun j => decide (j ≤ 4423 ∧ result &&& row j = result)) &&
      (match instruction with
        | .memory false .x 30 6 (.offset off) => decide (row i &&& home off.toNat = row i)
        | _ => true)
def chunk (block : Nat) : Bool :=
  (List.range (min 64 (4423-64*block))).all fun offset => check (64*block+offset)

theorem initial_pin : row 0 = 1 := by decide +kernel
theorem static_calls_unique : demandData.calls.Nodup := by decide +kernel
end SDscan.Split.Line.Prior.Returns
