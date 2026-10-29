import STune.Split.Values.Demand
import STune.ValueSound
import STune.Lookup
import SClean.PureDemand
import SPromote.ProtectedMemory

/-!
[inferred] Additional finite obligations for an actual-machine interpreter.
Calls enter their real callee; returns demand the public exit registers.
LR payloads remain separate from ordinary scalar values.
-- @ref LLP 0002.003#34-producers — check the local value invariant against literal instructions.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def dataLocation (q : Nat) : Bool := decide (q < 34 ∧ q ≠ 30)

def common (index : Nat) : List Nat :=
  (sourceLive index).filter (fun q => q ∈ targetLive index ∧ q ≠ 30)

def actualNext (index : Nat) : List Nat := nexts index

def initial (block : Block) : Symbolic.Pair :=
  let atom := fun kind q => Term.input ⟨kind,0,q⟩
  let shared := fun q => q = 33 ∨ q = 30 ∨ q ∈ common block.start
  let targetFlags := if block.flagsEqual || decide (shared 32) then atom 0 32 else atom 1 32
  let value := fun q => match block.claims.find? (fun claim => claim.1 == q) with
    | none => atom 0 q
    | some claim => Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero targetFlags
  ⟨fun q => if q = 32 ∧ block.flagsEqual then targetFlags else value q,
   fun q => if q = 32 then targetFlags else if shared q then value q else atom 1 q⟩

def execute (block : Block) : Option Symbolic.Pair :=
  (List.range (block.stop-block.start)).foldlM (fun values offset => Symbolic.step (block.start+offset) values) (initial block)

def booleanTerm : Term → Bool
  | .literal bits => decide (bits = 0 ∨ bits = 1)
  | .apply (.select .x64 .csinc _) (.literal 0) (.literal 0) _ _ => true
  | .apply (.logic .x64 .eor false false) inner (.literal 1) _ _ => booleanTerm inner
  | _ => false

def booleanClaims (block : Block) (values : Symbolic.Pair) : Bool :=
  block.claims.all (fun claim => booleanTerm (values.source claim.1))

def boundaryCheck (block : Block) (values : Symbolic.Pair) : Bool :=
  let last := block.stop-1
  let successors := actualNext last
  let needed := if successors.isEmpty then (if last < 1251 then Checker.exitLive.filter (· != 30) else [])
    else successors.flatMap common
  needed.all (fun q => decide (values.source q = values.target q)) &&
    successors.all (fun index => match proposal.blocks.find? (fun b => b.start == index) with
      | none => false
      | some next => Symbolic.incomingCheck next values && booleanClaims next values)

def extraBlock (number : Nat) : Bool :=
  let block := proposal.blocks[number]?.getD default
  match execute block with
  | none => false
  | some values => boundaryCheck block values

def scalarForm (instruction : Instr) : Bool :=
  match SPromote.Static.effects instruction with
  | none => false
  | some effects => effects.uses.all dataLocation && effects.definitions.all (fun q => decide (q ≠ 6 ∧ q ≠ 30 ∧ q ≠ 33))

def instructionForm (instruction : Instr) : Bool :=
  match instruction with
  | .memory _ size rt rn mode =>
    if rt = 30 then match mode with
      | .offset off => decide (size = .x ∧ rn = 6 ∧ off.toNat ∈ SPromote.Context.links)
      | _ => false
    else decide (size ≠ .q ∧ rn.toNat ≠ 30) && match mode with
      | .offset _ => true
      | .reg index .uxtx _ => decide (index.toNat ≠ 30)
      | _ => false
  | .branch .. => true
  | .branchCond .. => true
  | .compareBranch _ _ r _ | .testBranch _ r _ _ => decide (r.toNat ≠ 30)
  | .branchReg r ret => decide (r = 30 ∧ ret = true)
  | .adr false r _ => decide (r.toNat < 31 ∧ r.toNat ≠ 6 ∧ r.toNat ≠ 30)
  | _ => scalarForm instruction

def extraSite (index : Nat) : Bool :=
  instructionForm (source index) && (selected index).toList.all instructionForm &&
  (match source index with
   | .memory load .x 30 6 (.offset off) => decide (selected index = some (.memory load .x 30 6 (.offset off)))
   | _ => true)

#eval show IO Unit from do
  let blocks := (Array.range 964).filter (fun n => !extraBlock n)
  let sites := (Array.range 6027).filter (fun n => !extraSite n)
  IO.println s!"Values extra blocks: {blocks.toList}; sites: {sites.toList}"
  for n in blocks do
    let b := proposal.blocks[n]!
    let vs := (execute b).getD (initial b)
    let next := actualNext (b.stop-1)
    let need := if next.isEmpty then (if b.stop-1 < 1251 then Checker.exitLive.filter (· != 30) else []) else next.flatMap common
    IO.println s!"block {n} {b.start}..{b.stop}; last {repr (source (b.stop-1))}; next {next}; mismatches {need.filter (fun q => vs.source q != vs.target q)}"

end STune.Split.Values
