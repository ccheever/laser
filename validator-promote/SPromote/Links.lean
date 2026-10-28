import SPromote.Context
import SPromote.AbstractSound
import SPromote.WordView

/-!
[inferred] Code pointers carry exact call-site origins. Ordinary integer
equality is inappropriate for link registers and their saved private cells
after adding spill words. Facts below are proposals, checked along every edge.
-- @ref LLP 0002.003#118-s4-the-route — preserve actual LR origins through the unchanged call protocol.
-/
namespace SPromote.Links
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Facts where
  context : Nat
  index : Nat
  reachable : Bool
  known : List (Nat × Nat)
  deriving Repr, DecidableEq, BEq, Inhabited

deriving instance ToExpr for Facts

syntax (name := linksSnapshot) "promotion_links%" : term
open Meta Elab Term in
@[term_elab linksSnapshot] unsafe def elabLinksSnapshot : TermElab := fun _ _ => do
  let data ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/promote/links.json"))
  let proposed ← IO.ofExcept (data.getObjValAs? (Array Json) "rows")
  let rows ← proposed.mapM fun row => do
    return Facts.mk (← IO.ofExcept (row.getObjValAs? Nat "context"))
      (← IO.ofExcept (row.getObjValAs? Nat "index"))
      (← IO.ofExcept (row.getObjValAs? Bool "reachable"))
      (← IO.ofExcept (row.getObjValAs? (List (Nat × Nat)) "known"))
  return toExpr ((Array.range ((rows.size+63)/64)).map fun block => rows.extract (64*block) (64*(block+1)))

def blocks : Array (Array Facts) := promotion_links%

def atRow (context index : Nat) : Facts :=
  let owner := Context.frame context
  let position := owner.first+index-owner.entry
  (blocks[position/64]?.getD #[])[position%64]?.getD default

def after (facts : Facts) (row : Context.Row) (instruction : Arm64.Instr) (location : Nat) : Option Nat :=
  match instruction with
  | .branch true _ => if location = 30 then some (row.index+1) else Abstract.lookup location facts.known
  | .memory load .x 30 6 (.offset offset) =>
    let destination := if load then 30 else 100000+offset.toNat
    let input := if load then 100000+offset.toNat else 30
    if location = destination then Abstract.lookup input facts.known else Abstract.lookup location facts.known
  | _ => Abstract.lookup location facts.known

def edgeCheck (facts : Facts) (row : Context.Row) (instruction : Arm64.Instr) : Bool :=
  row.successors.all (fun (context,index) =>
    let next := atRow context index
    next.reachable && next.known.all (fun pair => after facts row instruction pair.1 == some pair.2))

def returnCheck (facts : Facts) (row : Context.Row) : Arm64.Instr → Bool
  | .branchReg 30 true =>
    let expected := ((Context.frame row.context).parent.map (fun pair => pair.2+1)).getD 0
    Abstract.lookup 30 facts.known == some expected
  | _ => true

def rowCheck (facts : Facts) (row : Context.Row) (instruction : Arm64.Instr) : Bool :=
  decide (facts.context = row.context) && decide (facts.index = row.index) &&
  if facts.reachable then edgeCheck facts row instruction && returnCheck facts row instruction else true

def blockCheck (index : Nat) : Bool :=
  match blocks[index]?, Context.blocks[index]? with
  | some facts, some source => decide (facts.size = source.rows.size) &&
    source.rows.zipIdx.all (fun (row,offset) =>
      match facts[offset]?,source.code[offset]? with
      | some fact,some instruction => rowCheck fact row instruction
      | _,_ => false)
  | _,_ => false

def initialCheck : Bool := (atRow 0 0).reachable &&
  (atRow 0 0).known.all (fun pair => decide (pair = (30,0)))

def sourceValue (base host : Addr) (tag : Nat) : Addr :=
  if tag = 0 then host else base+BitVec.ofNat 64 (4*tag)

def targetValue (base host : Addr) (tag : Nat) : Addr :=
  if tag = 0 then host else base+BitVec.ofNat 64 (4*Target.returnLanding (tag-1))

def view (base : Addr) (state : Arm64.State) (location : Nat) : Addr :=
  WordView.view 3238 base state location

def Holds (values : Nat → Addr) (base : Addr) (facts : Facts) (state : Arm64.State) : Prop :=
  ∀ location tag, Abstract.lookup location facts.known = some tag → view base state location = values tag

theorem edge_holds (facts : Facts) (row : Context.Row) (instruction : Arm64.Instr)
    (values : Nat → Addr) (base : Addr) (state : Arm64.State)
    (checked : edgeCheck facts row instruction = true)
    (preserved : ∀ location tag, after facts row instruction location = some tag →
      view base state location = values tag)
    (next : Nat × Nat) (member : next ∈ row.successors) :
    (atRow next.1 next.2).reachable = true ∧
      Holds values base (atRow next.1 next.2) state := by
  have checkedNext := List.all_eq_true.mp checked next member
  simp only [Bool.and_eq_true] at checkedNext
  refine ⟨checkedNext.1,?_⟩
  intro location tag known
  have member := AbstractSound.lookup_member location tag _ known
  have follows := List.all_eq_true.mp checkedNext.2 (location,tag) member
  apply preserved location tag
  exact beq_iff_eq.mp follows

#eval show IO Unit from do
  let bad := (Array.range blocks.size).filter (fun index => !blockCheck index)
  IO.println s!"Link-origin proposal: {blocks.size} blocks; failures {bad.toList}; entry {initialCheck}"
  unless bad.isEmpty && initialCheck do throw (IO.userError "link-origin proposal failed")

end SPromote.Links
