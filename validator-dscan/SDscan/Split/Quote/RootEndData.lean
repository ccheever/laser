import SDscan.Split.Quote.CallGraph.Data

/-! [inferred] A two-fact demand certificate carries the trimmed x15 end
through the root's private save/reload and the precise call contexts.
-- @ref LLP 0002.003#34-producers — isolate root control from arithmetic inside the trimmer.
-/
namespace SDscan.Split.Quote.RootEnd
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Facts where
  register : Bool := false
  saved : Bool := false
  deriving Repr,BEq,DecidableEq,Inhabited

deriving instance ToExpr for Facts

def preserves (instruction : Instr) : Bool := match instruction with
  | .branch .. | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. => true
  | .vecToGP _ _ rd _ _ => rd != 15
  | _ => scalarPreserves 15 instruction

def loadSaved (instruction : Instr) : Bool := match instruction with
  | .memory true .x rt base (.offset off) => rt == 15 && base == 6 && off == 0x4aa0
  | _ => false

def storeSaved (instruction : Instr) : Bool := match instruction with
  | .memory false .x rt base (.offset off) => rt == 15 && base == 6 && off == 0x4aa0
  | _ => false

def directCheck (i : Nat) : Bool := match Dead.code i with
  | .memory false size rt base (.offset off) => if base == 6 then
      decide (size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904) &&
      (off != 0x4aa0 || rt == 15)
    else true
  | _ => true

def transfer (i : Nat) (facts : Facts) : Facts :=
  ⟨if i = 128 then true else if loadSaved (Dead.code i) then facts.saved else preserves (Dead.code i) && facts.register,
    if storeSaved (Dead.code i) then facts.register else facts.saved⟩

def join (a b : Facts) : Facts := ⟨a.register && b.register,a.saved && b.saved⟩
syntax (name := quoteRootEnd) "quote_root_end%" : term
open Meta Elab Term in
@[term_elab quoteRootEnd] unsafe def elabQuoteRootEnd : TermElab := fun _ _ => do
  let mut states : Array (Option Facts) := (Array.replicate CallGraph.nodeCount none).set! 0 (some {})
  let mut queue := [0]
  while !queue.isEmpty do
    let id := queue.head!
    queue := queue.tail!
    let after := transfer (CallGraph.node id).index states[id]!.get!
    for child in (CallGraph.node id).next do
      let merged := match states[child]! with | none => after | some old => join old after
      if states[child]! != some merged then
        states := states.set! child (some merged)
        queue := queue++[child]
  return toExpr ((Array.range ((states.size+63)/64)).map fun chunk => states.extract (64*chunk) (64*(chunk+1)))

def model : Array (Array (Option Facts)) := quote_root_end%
def facts (id : Nat) : Option Facts := (model[id/64]?.getD #[])[id%64]?.join

def entails (after wanted : Facts) : Bool := (!wanted.register || after.register) && (!wanted.saved || after.saved)
def pointCheck (id : Nat) : Bool := match facts id with
  | none => false
  | some before => ((CallGraph.node id).next.all (fun child => match facts child with
      | none => false | some wanted => entails (transfer (CallGraph.node id).index before) wanted)) &&
      ((CallGraph.node id).index != 704 || before.register)

def checkChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (CallGraph.nodeCount-64*chunk))).all (fun k => pointCheck (64*chunk+k))

#eval show IO Unit from do
  IO.println s!"Root-end failed points: {(List.range CallGraph.nodeCount).filter (fun id => !pointCheck id)}"
  for id in [:CallGraph.nodeCount] do
    if (CallGraph.node id).index == 704 then IO.println s!"Root end: {id}, {repr (facts id)}"

end SDscan.Split.Quote.RootEnd
