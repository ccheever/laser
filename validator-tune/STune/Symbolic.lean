import STune.Checker
import SClean.ScalarExecution

/-!
[inferred] Re-derive local expression equalities from typed instructions.
Fresh load names mark a memory-relation obligation, not an assumed equality
between unrelated memories. Calls/links likewise retain explicit origins.
-- @ref LLP 0002.003#34-producers — compute recipe facts inside Lean; machine soundness remains explicit.
-/
namespace STune.Symbolic
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

abbrev Values := Nat → Term
structure Pair where
  source : Values
  target : Values

private def atom (kind index q : Nat) : Term := .input ⟨kind,index,q⟩
private def update (values : Values) (q : Nat) (value : Term) : Values := fun r => if r = q then value else values r
def norm (operation : Operation) (a b c d : Term := zero) : Term :=
  (SClean.Expressions.apply operation a b c d).normalize

def scalar (instruction : Instr) (values : Values) : Option Values := do
  let action ← SClean.Scalar.compile instruction values
  return ({action with value := action.value.normalize,flags := action.flags.map Term.normalize} : SClean.Scalar.Action).run values

/-- This image uses scalar offset and X-register indexed modes only. -/
def address (base : Reg) (mode : Address) (values : Values) : Option Term :=
  let first := read values base true
  match mode with
  | .offset off => some (if off = 0 then first else norm (.add .x64 false false) first (.literal off))
  | .reg register .uxtx amount =>
    some (norm (.add .x64 false false) first (norm (.shift .x64 .lsl amount) (read values register)))
  | _ => none

inductive Guard where
  | literal (value : Bool)
  | flag (condition : BitVec 4) (value : Term)
  | compare (width : Arm64.Width) (nonzero : Bool) (value : Term)
  | bit (nonzero : Bool) (bit : Nat) (value : Term)
  deriving Repr, DecidableEq

/-- CSET is CSINC of zero registers under the inverse condition. Only literal
Boolean negation is folded; arbitrary nonzero integers are never Booleans. -/
def boolean (value : Term) : Option (BitVec 4 × Term × Bool) :=
  match value with
  | .apply (.select .x64 .csinc condition) (.literal 0) (.literal 0) _ flags => some (condition,flags,false)
  | .apply (.logic .x64 .eor false false) inner (.literal 1) _ _ => do
    let (condition,flags,inverted) ← boolean inner
    return (condition,flags,!inverted)
  | _ => none

def flagGuard (condition : BitVec 4) (value : Term) : Guard :=
  match value with
  | .literal bits => .literal (Arm64.condition (Arm64.flagsOfBits (bits.setWidth 4)) condition)
  | _ => .flag condition value

def guard (instruction : Instr) (values : Values) : Option Guard :=
  match instruction with
  | .branchCond condition _ => some (flagGuard condition (values 32))
  | .compareBranch width nonzero register _ =>
    let value := read values register
    match value with
    | .literal bits => some (.literal (((bits.setWidth width.bits) != 0) == nonzero))
    | _ => match boolean value with
      | some (condition,flags,inverted) =>
        some (flagGuard (if nonzero != inverted then condition ^^^ 1 else condition) flags)
      | none => some (.compare width nonzero value)
  | .testBranch nonzero register bit _ => some (.bit nonzero bit (read values register))
  | _ => none

/-- Each retained load receives a fresh shared *syntactic* name after its
address and width checks. Proving its two interpretations agree is MemoryRow
or SafetyRow work, not a side effect of this calculation. -/
def step (index : Nat) (values : Pair) : Option Pair :=
  let old := source index
  let proposed := selected index
  match old,proposed with
  | .memory load size rt rn mode,some (.memory other width dst base addr) => do
    if load != other || size != width then none else do
      let left ← address rn mode values.source
      let right ← address base addr values.target
      if left != right then none else
        if load then
          let value := atom 2 index 0
          some ⟨update values.source rt.toNat value,update values.target dst.toNat value⟩
        else if read values.source rt = read values.target dst then some values else none
  | .memory true _ rt _ _,none => some ⟨update values.source rt.toNat (atom 2 index 0),values.target⟩
  | .adr false rd off,some (.adr false dest _) =>
    let oldByte := (BitVec.ofNat 64 (4*index)+off).toNat
    let value := norm (.add .x64 false false) (atom 3 0 0) (.literal (BitVec.ofNat 64 oldByte))
    if oldByte < 24108 then none else some ⟨update values.source rd.toNat value,update values.target dest.toNat value⟩
  | .adr false rd _,none => some ⟨update values.source rd.toNat (atom 4 index 0),values.target⟩
  | .branch true _,some (.branch true _) =>
    let link := atom 8 index 30
    some ⟨update values.source 30 link,update values.target 30 link⟩
  | .branch false _,some (.branch false _) | .branchReg 30 true,some (.branchReg 30 true) => some values
  | .branchCond ..,_ | .compareBranch ..,_ | .testBranch ..,_ => do
    let instruction ← proposed
    let first ← guard old values.source
    let second ← guard instruction values.target
    if first = second then some values else none
  | _,_ => do
    let left ← scalar old values.source
    let right ← match proposed with | none => some values.target | some instruction => scalar instruction values.target
    return ⟨left,right⟩

def initial (block : Block) : Pair :=
  let first := row block.start
  let common := fun q => q = 33 ∨ (q ∈ first.sourceLive ∧ q ∈ first.targetLive)
  let targetFlags := if block.flagsEqual || decide (common 32) then atom 0 0 32 else atom 1 0 32
  let value := fun q => match block.claims.find? (fun claim => claim.1 == q) with
    | none => atom 0 0 q
    | some claim => norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero targetFlags
  ⟨fun q => if q = 32 ∧ block.flagsEqual then targetFlags else value q,
   fun q => if q = 32 then targetFlags else if common q then value q else atom 1 0 q⟩

def execute (block : Block) : Option Pair :=
  (List.range (block.stop-block.start)).foldlM (fun values offset => step (block.start+offset) values) (initial block)

def incomingCheck (block : Block) (values : Pair) : Bool :=
  (!block.flagsEqual || decide (values.source 32 = values.target 32)) &&
  block.claims.all (fun claim => decide
    (guard (.compareBranch .x64 false (BitVec.ofNat 5 claim.1) 0) values.source =
      some (flagGuard (BitVec.ofNat 4 claim.2) (values.target 32))))

/-- Calls are an explicit summary cut: output GP equality is not asserted for
Word.exec BL, which only changes PC/link. The replay rows must establish the
callee and return relation. No Boolean claim is propagated across this cut. -/
def output (block : Block) (values : Pair) : Bool :=
  let last := row (block.stop-1)
  if SPromote.Static.isCall (source (block.stop-1)) then
    last.sourceNext.all (fun index => match proposal.blocks.find? (fun b => b.start == index) with
      | some next => next.claims.isEmpty && !next.flagsEqual
      | none => false)
  else
    let sourceOut := if last.sourceNext.isEmpty then Checker.exitLive else
      last.sourceNext.flatMap (fun index => (row index).sourceLive)
    let targetOut := if last.targetNext.isEmpty then Checker.exitLive else
      last.targetNext.flatMap (fun index => (row index).targetLive)
    (sourceOut.filter (fun q => q ∈ targetOut)).all (fun q => decide (values.source q = values.target q)) &&
      last.sourceNext.all (fun index => match proposal.blocks.find? (fun b => b.start == index) with
        | some next => incomingCheck next values
        | none => false)

def check (block : Block) : Bool :=
  block.claims.all (fun claim => decide (claim.1 < 31 ∧ claim.2 < 14)) &&
    (if block.start = 0 then block.claims.isEmpty && block.flagsEqual else true) &&
    match execute block with | none => false | some values => output block values

def chunk (index : Nat) : Bool :=
  (Array.range (min 16 (964-16*index))).all (fun offset =>
    let number := 16*index+offset
    Checker.block number && check (proposal.blocks[number]?.getD default))

#eval show IO Unit from do
  let failures := (Array.range proposal.blocks.size).filter (fun index => !check proposal.blocks[index]!)
  IO.println s!"Local symbolic recipes: {proposal.blocks.size} blocks; failures {failures.toList}"
  IO.FS.writeFile "raw/tune/symbolic-result.json" (Lean.Json.mkObj
    [("blocks",Lean.toJson proposal.blocks.size),("failed",Lean.toJson failures.toList)]).pretty

end STune.Symbolic
