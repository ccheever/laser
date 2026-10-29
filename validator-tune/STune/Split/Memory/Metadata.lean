import STune.Split.Memory.ScalarMeaning
import STune.Split.Memory.Access

/-!
[inferred] These additional checks expose only constructor, operand, link-slot
and dependency facts needed by the byte-memory simulation. Data loaded from
JSON has no authority until the corresponding closed Boolean checks reduce.
-- @ref LLP 0002.003#34-producers — check the exact machine forms consumed by the memory proof.
-/
namespace STune.Split.Memory.Metadata
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

private def reg (r : Reg) : Bool := decide (r.toNat < 31 ∧ r.toNat ≠ 30)

private def address (rn : Reg) (mode : Address) : Bool :=
  reg rn && match mode with
  | .offset _ => true
  | .reg r .uxtx _ => reg r
  | _ => false

def scalar (instruction : Instr) : Bool :=
  match SPromote.Static.effects instruction with
  | none => false
  | some effect =>
    SPromote.PureSound.supported instruction &&
    effect.uses.all (fun q => decide (ScalarMeaning.Data q)) &&
    effect.definitions.all (fun q => decide (q ≠ 6 ∧ q ≠ 30 ∧ q ≠ 33))

def sourceForm (instruction : Instr) : Bool :=
  match instruction with
  | .memory _ size rt 6 (.offset off) =>
    decide (size = .x ∧ rt.toNat < 31 ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧
      (rt.toNat = 30 ↔ off.toNat ∈ SClean.Links.proposal.links))
  | .memory _ size rt rn (.offset _) =>
    decide (size ≠ .q) && reg rt && reg rn
  | .branch _ _ | .branchCond _ _ => true
  | .compareBranch .x64 _ rt _ => reg rt
  | .branchReg r returned => decide (r = 30 ∧ returned = true)
  | .adr false rd _ => reg rd && decide (rd.toNat ≠ 6)
  | _ => scalar instruction

def targetForm (instruction : Instr) : Bool :=
  match instruction with
  | .memory _ size rt rn mode => decide (size ≠ .q) && reg rt && address rn mode
  | .branch _ _ | .branchCond _ _ => true
  | .compareBranch .x64 _ rt _ => reg rt
  | .branchReg r returned => decide (r = 30 ∧ returned = true)
  | .adr false rd _ => reg rd && decide (rd.toNat ≠ 6)
  | _ => scalar instruction

def forms (index : Nat) : Bool :=
  let left := source index
  let right := selected index
  sourceForm left && match left with
  | .memory _ .x 30 6 (.offset _) => decide (right = some left)
  | .memory _ _ _ 6 (.offset off) =>
    match right with
    | some (.memory _ .x _ 6 (.offset other)) => decide (off = other) && targetForm (right.getD (.branch false 0))
    | _ => false
  | .memory .. => match right with | some word => targetForm word | none => false
  | .adr false _ _ => match right with | some (.adr false _ _) => right.toList.all targetForm | _ => false
  | _ => right.toList.all targetForm

def termStable (index : Nat) : Term → Bool
  | .literal _ => true
  | .input symbol => decide (symbol.kind ∈ [0,1,3,4] ∨ symbol.index < index)
  | .apply _ a b c d => termStable index a && termStable index b && termStable index c && termStable index d

def valuesStable (index : Nat) (values : Nat → Term) : Bool :=
  (Array.range 34).all (fun q => termStable index (values q))

def loadStable (index : Nat) (values : ScalarReplay.Pair) : Bool :=
  match source index with
  | .memory true _ rt _ _ => if rt = 30 then true else valuesStable index values.source && valuesStable index values.target
  | _ => true

def booleanForm (term : Term) : Bool :=
  match term with
  | .apply (.select .x64 .csinc condition) (.literal 0) (.literal 0) _ _ => decide (condition.toNat < 14)
  | _ => (Symbolic.boolean term).isNone

def guardForm (instruction : Instr) (values : Nat → Term) : Bool :=
  match instruction with
  | .compareBranch .x64 _ r _ => booleanForm (SClean.Expressions.read values r)
  | .compareBranch .. | .testBranch .. => false
  | _ => true

def step (index : Nat) (before : ScalarReplay.Snapshot) : Option ScalarReplay.Snapshot := do
  let values := ScalarReplay.interpret before
  if forms index && loadStable index values && guardForm (source index) values.source &&
      (selected index).toList.all (fun word => guardForm word values.target) then
    let result ← Symbolic.step index values
    pure (ScalarReplay.snapshot result)
  else none

def tracePrefix (block : Block) (count : Nat) : Option ScalarReplay.Snapshot :=
  (List.range count).foldlM (fun before offset => step (block.start+offset) before)
    (ScalarReplay.snapshot (ScalarReplay.initial block))

def check (block : Block) : Bool :=
  block.claims.all (fun claim => decide (claim.1 < 30 ∧ claim.2 < 14)) &&
  match tracePrefix block (block.stop-block.start) with
  | none => false
  | some result => ScalarReplay.output block (ScalarReplay.interpret result)

def chunk (number : Nat) : Bool :=
  (Array.range (min 4 (964-4*number))).all (fun offset =>
    check (proposal.blocks[4*number+offset]?.getD default))

end STune.Split.Memory.Metadata
