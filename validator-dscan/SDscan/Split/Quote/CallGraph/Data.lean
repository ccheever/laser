import SDscan.Split.Quote.FramePointer.Trace
import Std.Data.HashMap

/-! [inferred] An untrusted finite call-context graph and LR-origin proposal
for the actual stage-2 source. Independent checks and interpretation follow.
-- @ref LLP 0002.003#34-producers — quote context information without assuming it describes a source prefix.
-/
namespace SDscan.Split.Quote.CallGraph
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

inductive Tag where
  | host | point (index : Nat)
  deriving Repr,BEq,ReflBEq,LawfulBEq,DecidableEq,Inhabited
structure Abs where
  lr : Option Tag
  homes : List (Nat × Tag)
  deriving Repr,BEq,ReflBEq,LawfulBEq,DecidableEq,Inhabited
structure Node where
  context : List Nat
  index : Nat
  next : List Nat
  before : Option Abs
  deriving Repr,BEq,ReflBEq,LawfulBEq,DecidableEq,Inhabited

deriving instance ToExpr for Tag
deriving instance ToExpr for Abs
deriving instance ToExpr for Node

def home (facts : Abs) (offset : Nat) : Option Tag :=
  (facts.homes.find? (fun pair => pair.1 == offset)).map Prod.snd

def initial : Abs := ⟨some .host,[]⟩
def store (facts : Abs) (offset : Nat) : Abs :=
  {facts with homes := (match facts.lr with | none => [] | some tag => [(offset,tag)]) ++ facts.homes.filter (fun pair => pair.1 != offset)}

def transfer (i : Nat) (facts : Abs) : Abs := match Dead.code i with
  | .branch true _ => {facts with lr := some (.point (i+1))}
  | instruction => match linkSlot instruction with
    | some (true,off) => {facts with lr := home facts off.toNat}
    | some (false,off) => store facts off.toNat
    | none => facts

def join (left right : Abs) : Abs :=
  ⟨if left.lr == right.lr then left.lr else none,
    left.homes.filter (fun pair => home right pair.1 == some pair.2)⟩

def contextNext (context : List Nat) (i : Nat) : List (List Nat × Nat) := match Dead.code i with
  | .branch true _ => (Dead.next i).map (fun j => (context++[i],j))
  | .branchReg .. => match context.reverse with
    | [] => []
    | caller::_ => [(context.dropLast,caller+1)]
  | _ => (Dead.next i).map (fun j => (context,j))

syntax (name := quoteCallGraph) "quote_call_graph%" : term
open Meta Elab Term in
@[term_elab quoteCallGraph] unsafe def elabQuoteCallGraph : TermElab := fun _ _ => do
  let mut keys : Array (List Nat × Nat) := #[( [],0)]
  let mut ids : Std.HashMap (List Nat × Nat) Nat := ({} : Std.HashMap (List Nat × Nat) Nat).insert ([],0) 0
  let mut edges : Array (List Nat) := #[]
  let mut cursor := 0
  while cursor < keys.size do
    if keys.size > 12000 then throwError "call graph exceeds quotation budget"
    let (context,i) := keys[cursor]!
    let mut children := []
    for key in contextNext context i do
      if key.2 ≥ 4359 || key.1.length > 16 then throwError "call graph leaves checked prefix"
      let (next,known) := match ids[key]? with
        | some id => (id,true)
        | none => (keys.size,false)
      if !known then
        ids := ids.insert key next
        keys := keys.push key
      children := children++[next]
    edges := edges.push children
    cursor := cursor+1
  let mut states : Array (Option Abs) := (Array.replicate keys.size none).set! 0 (some initial)
  let mut queue := [0]
  let mut steps := 0
  while !queue.isEmpty && steps < 500000 do
    let id := queue.head!
    queue := queue.tail!
    steps := steps+1
    let some before := states[id]! | throwError "empty worklist state"
    let after := transfer keys[id]!.2 before
    for child in edges[id]! do
      let merged := match states[child]! with | none => after | some old => join old after
      if states[child]! != some merged then
        states := states.set! child (some merged)
        queue := queue++[child]
  if !queue.isEmpty then throwError "call graph LR proposal did not converge"
  let nodes := (Array.range keys.size).map fun id => Node.mk keys[id]!.1 keys[id]!.2 edges[id]! states[id]!
  logInfo m!"Call graph: {keys.size} nodes, {steps} worklist steps"
  return toExpr ((Array.range ((nodes.size+63)/64)).map fun chunk => nodes.extract (64*chunk) (64*(chunk+1)))

def model : Array (Array Node) := quote_call_graph%
def node (id : Nat) : Node := (model[id/64]?.getD #[])[id%64]?.getD default
def nodeCount : Nat := model.foldl (fun count chunk => count+chunk.size) 0

def entails (after wanted : Abs) : Bool :=
  (match wanted.lr with | none => true | some tag => after.lr == some tag) &&
  wanted.homes.all (fun pair => home after pair.1 == some pair.2)

def child (parent : Node) (after : Abs) (index : Nat) (context : List Nat) : Bool := parent.next.any fun id =>
  decide (id < nodeCount) && (node id).index == index && (node id).context == context &&
    match (node id).before with | none => false | some wanted => entails after wanted

def pointCheck (id : Nat) : Bool :=
  let row := node id
  decide (row.index < 4359) && match row.before with
  | none => false
  | some before =>
    before.homes.all (fun pair => SPromote.Context.links.contains pair.1) &&
    (match Dead.code row.index with
    | .branchReg _ _ => match row.context.reverse with
      | [] => before.lr == some .host
      | caller::_ => before.lr == some (.point (caller+1)) && child row (transfer row.index before) (caller+1) row.context.dropLast
    | .branch true _ => (Dead.next row.index).all (fun j => child row (transfer row.index before) j (row.context++[row.index]))
    | _ => (Dead.next row.index).all (fun j => child row (transfer row.index before) j row.context))

def checkChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (nodeCount-64*chunk))).all (fun k => pointCheck (64*chunk+k))

#eval show IO Unit from do
  IO.println s!"Call graph nodes: {nodeCount}"
  IO.println s!"Call graph failed points: {(List.range nodeCount).filter (fun id => !pointCheck id)}"

end SDscan.Split.Quote.CallGraph
