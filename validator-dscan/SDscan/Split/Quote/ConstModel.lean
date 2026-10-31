import SDscan.Split.Quote.SourceImage

/-! [inferred] An untrusted constant-origin proposal for the actual stage-2
source. This inventory is not an invariant theorem; its tables require a
separate checker and semantic interpretation before use in the row.
-- @ref LLP 0002.003#34-producers — propose precise pointer homes without asserting unchecked source facts.
-/
namespace SDscan.Split.Quote.ConstModel
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

inductive Base where
  | source | tokens | refusals | scratch | frames | image
  deriving Repr, DecidableEq, BEq
deriving instance ToExpr for Base

inductive Tag where
  | pointer (base : Base) (offset : Addr)
  | length (offset : Addr)
  | capacity (offset : Addr)
  | constant (value : Addr)
  deriving Repr, DecidableEq, BEq
deriving instance ToExpr for Tag

abbrev Registers := Array (Option Tag)
abbrev Homes := Array (Nat × Tag)

def read (regs : Registers) (r : Reg) : Option Tag := if r.toNat = 31 then some (.constant 0) else regs[r.toNat]?.join
def write (regs : Registers) (r : Reg) (value : Option Tag) : Registers := if r.toNat < 31 then regs.set! r.toNat value else regs

def add (left right : Tag) : Option Tag := match left,right with
  | .constant a,.constant b => some (.constant (a+b))
  | .pointer base off,.constant n | .constant n,.pointer base off => some (.pointer base (off+n))
  | .length off,.constant n | .constant n,.length off => some (.length (off+n))
  | .capacity off,.constant n | .constant n,.capacity off => some (.capacity (off+n))
  | _,_ => none

def operand (regs : Registers) : Operand → Option Tag
  | .imm n => some (.constant n)
  | .shifted r .lsl 0 => read regs r
  | _ => none

def homeAt (homes : Homes) (off : Nat) : Option Tag := (homes.find? (fun pair => pair.1 == off)).map Prod.snd

def transfer (homes : Homes) (i : Nat) (instruction : Instr) (regs : Registers) : Registers := Id.run do
  match instruction with
  | .branch true _ => return write regs 30 (some (.pointer .image (BitVec.ofNat 64 (4*(i+1)))))
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => return regs
  | .moveWide .x64 op d imm amount =>
    let value := (imm.setWidth 64) <<< amount
    let tag := match op with
      | .movz => some (.constant value)
      | .movn => some (.constant (~~~value))
      | .movk => match read regs d with
        | some (.constant before) => some (.constant ((before &&& ~~~((65535 : Addr) <<< amount)) ||| value))
        | _ => none
    return write regs d tag
  | .logical .x64 .orr false d n (.shifted m .lsl 0) =>
    if n == 31 then return write regs d (read regs m)
    if m == 31 then return write regs d (read regs n)
    return write regs d none
  | .addSub .x64 subtract _ d n rhs =>
    let tag := do
      if n == 31 then none else pure ()
      let left ← read regs n
      let right ← operand regs rhs
      if subtract then
        match right with
        | .constant value => add left (.constant (-value))
        | _ => none
      else add left right
    return write regs d tag
  | .adr false d off => return write regs d (some (.pointer .image (BitVec.ofNat 64 (4*i)+off)))
  | .memory load size rt base mode =>
    if !load || size == .q then return regs
    let baseTag := if base == 31 then none else read regs base
    let tag := match size,baseTag,mode with
      | .x,some (.pointer .frames baseOff),.offset off => homeAt homes (baseOff+off).toNat
      | _,_,_ => none
    return write regs rt tag
  | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. => return regs
  | .vecToGP _ _ rt _ _ => return write regs rt none
  | _ =>
    match SPromote.Static.effects instruction with
    | some effects => return effects.definitions.foldl (fun state r => if r < 31 then state.set! r none else state) regs
    | none => return Array.replicate 31 none

def initial : Registers := #[some (.pointer .source 0),some (.length 0),some (.pointer .tokens 0),
  some (.capacity 0),some (.pointer .refusals 0),some (.pointer .scratch 0),some (.pointer .frames 0)] ++ Array.replicate 24 none

def propagate (homes : Homes) : Array (Option Registers) := Id.run do
  let mut states : Array (Option Registers) := (Array.replicate 4359 none).set! 0 (some initial)
  let mut queue := [0]
  let mut steps := 0
  while !queue.isEmpty && steps < 200000 do
    let i := queue.head!
    queue := queue.tail!
    steps := steps+1
    let before := (states[i]!).getD initial
    let after := transfer homes i (Dead.code i) before
    for j in Dead.next i do
      if j < 4359 then
        let merged := match states[j]! with
          | none => after
          | some old => (Array.range 31).map fun r => if old[r]! == after[r]! then old[r]! else none
        let merged := merged.set! 6 (some (.pointer .frames 0))
        if states[j]! != some merged then
          states := states.set! j (some merged)
          queue := j::queue
  return states

def stores (states : Array (Option Registers)) : Array (Nat × Option Tag) := Id.run do
  let mut result := #[]
  for i in [:4359] do
    match states[i]!,Dead.code i with
    | some regs,.memory false .x rt base (.offset off) =>
      if base == 6 && off.toNat%8 == 0 then result := result.push (off.toNat,read regs rt)
    | _,_ => pure ()
  return result

def propose : Homes := Id.run do
  let mut homes : Homes := #[]
  for _ in [:32] do
    let values := stores (propagate homes)
    let mut candidates : Homes := #[]
    for (off,tag) in values do
      if let some tag := tag then
        if !(values.any fun other => other.1 == off && other.2.isSome && other.2 != some tag) then
          if !(SPromote.Context.proposal.taken.contains off) && !(candidates.any fun other => other.1 == off) then
            candidates := candidates.push (off,tag)
    if candidates == homes then break
    homes := candidates
  for _ in [:32] do
    let values := stores (propagate homes)
    let reduced := homes.filter fun (off,tag) => values.all fun other => other.1 != off || other.2 == some tag
    if reduced == homes then break
    homes := reduced
  return homes

structure Model where
  homes : Homes
  rows : Array (Array (Option Registers))
deriving instance ToExpr for Model

syntax (name := quoteConstModel) "quote_const_model%" : term
open Meta Elab Term in
@[term_elab quoteConstModel] unsafe def elabQuoteConstModel : TermElab := fun _ _ => do
  let homes := propose
  let rows := propagate homes
  logInfo m!"Stage-2 constant-origin proposal: {homes.size} homes, {rows.countP Option.isSome} CFG positions"
  for (offset,tag) in homes do logInfo m!"Const home {offset}: {reprStr tag}"
  return toExpr (Model.mk homes ((Array.range 69).map fun j => rows.extract (64*j) (64*(j+1))))

def model : Model := quote_const_model%

end SDscan.Split.Quote.ConstModel
