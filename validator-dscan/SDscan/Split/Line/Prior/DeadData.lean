import SDscan.Split.Line.Prior.FirstExit

/-! [inferred] A proposed memory-demand certificate for the private words
written by the scalar identifier loops and byte-at callee. Its checker pins
the words and all common-step memory demand separately.
-- @ref LLP 0002.003#34-producers — test the exact private-state repair needed by the remaining prefix bridge.
-/
namespace SDscan.Split.Line.Prior.Dead
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def scalarRegions : List (Nat × Nat) := [(1832,57),(3360,86),(1267,15)]
def scalarIndices : List Nat := scalarRegions.flatMap fun (start,count) => (List.range count).map (start+·)

structure Data where
  slots : List Nat
  rows : Array Nat
  deriving Repr
deriving instance ToExpr for Data

def bit (slots : List Nat) (offset : Nat) : Nat := if offset ∈ slots then 1 <<< slots.idxOf offset else 0
def uses (slots : List Nat) : Instr → Nat
  | .memory true .x _ 6 (.offset off) => bit slots off.toNat
  | _ => 0
def definitions (slots : List Nat) : Instr → Nat
  | .memory false .x _ 6 (.offset off) => bit slots off.toNat
  | _ => 0

syntax (name := deadMemoryData) "line_dead_memory_data%" : term
open Meta Elab Term in
@[term_elab deadMemoryData] unsafe def elabDeadMemoryData : TermElab := fun _ _ => do
  let targetExpr := Lean.mkConst ``SShape.Certificate.target
  let old ← evalExpr (Nat → Instr) (← inferType targetExpr) targetExpr
  let codeExpr := Lean.mkConst ``codeAt
  let code ← evalExpr (Nat → Option Instr) (← inferType codeExpr) codeExpr
  let callsExpr := mkApp (Lean.mkConst ``DemandData.calls) (Lean.mkConst ``demandData)
  let calls ← evalExpr (List Nat) (← inferType callsExpr) callsExpr
  let mut slots : List Nat := []
  for (start,count) in scalarRegions do
    for offset in [:count] do
      if let .memory false .x _ 6 (.offset address) := old (start+offset) then
        if address.toNat ∉ slots then slots := slots++[address.toNat]
  let full := 2^slots.length-1
  let instructions := (Array.range 4423).map code
  let next := (Array.range 4423).map fun i => (instructions[i]!).map (successors calls i) |>.getD []
  let mut rows := Array.replicate 4424 0
  let mut changed := true
  let mut rounds := 0
  while changed && rounds < 10000 do
    changed := false
    rounds := rounds+1
    for k in [:4423] do
      let i := 4422-k
      if let some instruction := instructions[i]! then
        let out := (next[i]!).foldl (fun mask j => mask ||| rows[j]!) 0
        let expected := uses slots instruction ||| (out &&& (full ^^^ definitions slots instruction))
        let proposed := rows[i]! ||| expected
        if rows[i]! != proposed then
          rows := rows.set! i proposed
          changed := true
  logInfo m!"Private memory demand: {slots.length} cells, {rounds} rounds; joins {[1889,3446,3677,3719].map (fun i => (i,rows[i]!))}"
  logInfo m!"Private cells {slots}"
  return toExpr (Data.mk slots rows)

def data : Data := line_dead_memory_data%
def row (i : Nat) : Nat := data.rows[i]?.getD 0
def full : Nat := 2^data.slots.length-1
def check (i : Nat) : Bool := match codeAt i with
  | none => true
  | some instruction =>
      let out := (successors demandData.calls i instruction).foldl (fun mask j => mask ||| row j) 0
      let expected := uses data.slots instruction ||| (out &&& (full ^^^ definitions data.slots instruction))
      decide (expected &&& row i = expected)
def chunk (block : Nat) : Bool :=
  (List.range (min 64 (4423-64*block))).all fun offset => check (64*block+offset)

def scalarStoreCheck (i : Nat) : Bool := match SShape.Certificate.target i with
  | .memory false .x _ 6 (.offset off) => decide (off.toNat ∈ data.slots)
  | .memory false .. => false
  | _ => true
theorem scalar_stores_checked : scalarIndices.all scalarStoreCheck = true := by decide +kernel
theorem slots_metadata : data.slots.Nodup ∧ data.slots.length < 64 ∧
    ∀ offset ∈ data.slots, offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ∉ SPromote.Context.proposal.taken := by
  have checked : decide data.slots.Nodup && decide (data.slots.length < 64) &&
      data.slots.all (fun offset => decide (offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ∉ SPromote.Context.proposal.taken)) = true := by decide +kernel
  simp only [Bool.and_eq_true,decide_eq_true_eq,List.all_eq_true] at checked
  exact ⟨checked.1.1,checked.1.2,checked.2⟩

end SDscan.Split.Line.Prior.Dead
