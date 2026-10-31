import SDscan.Split.InlineIdent.Origins.Proposal
import SDscan.Split.InlineIdent.Origins.Facts

/-! [inferred] Check the candidate prefix invariant without applying hints.
These finite checks do not replace the semantic transfer theorem.
-- @ref LLP 0002.003#34-producers — force every proposed loop bound to survive the incoming transfer.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def originReferenceEntails (strong weak : Option OriginOperand) : Bool :=
  match weak with | none => true | some operand => decide (strong = some operand)

def originCompareEntails (strong weak : Option OriginCompare) : Bool :=
  match weak with
  | none => true
  | some weak => match strong with
    | none => false
    | some strong =>
        originReferenceEntails strong.left weak.left && originReferenceEntails strong.right weak.right &&
        originEntails strong.leftFact weak.leftFact && originEntails strong.rightFact weak.rightFact

def originAliases (state : OriginState) (left right : Nat) : Bool :=
  decide (left = right) || state.aliases.any (fun group => group.contains left && group.contains right)

def originStateEntails (strong weak : OriginState) : Bool :=
  decide (strong.gp.size = 31 ∧ weak.gp.size = 31) &&
  (List.range 31).all (fun r => originEntails (strong.gp[r]?.getD {}) (weak.gp[r]?.getD {})) &&
  weak.homes.all (fun (offset,fact) => originEntails (originHome strong offset) fact) &&
  originCompareEntails strong.compare weak.compare &&
  (match weak.truth with | none => true | some predicate => decide (strong.truth = some predicate)) &&
  weak.aliases.all (fun group => group.all (fun left => group.all (originAliases strong left)))

def originNext (context : List Nat) (index : Nat) : List (List Nat × Nat) :=
  let destination := fun off : Addr => (BitVec.ofNat 64 (4*index)+off).toNat/4
  match SShape.Certificate.target index with
  | .branch true off => [(context++[index],destination off)]
  | .branch false off => [(context,destination off)]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off =>
      [(context,index+1),(context,destination off)]
  | .branchReg .. => match context.reverse with
    | [] => []
    | call::_ => [(context.dropLast,call+1)]
  | _ => [(context,index+1)]

def originStateValid (state : OriginState) : Bool :=
  decide (state.gp.size = 31) &&
  state.homes.all (fun (offset,_) => decide (offset%8 = 0 ∧ offset+8 ≤ 25904)) &&
  state.aliases.all (fun group => group.all (fun r => decide (r < 31)))

def originReturnCheck (row : OriginRow) (state : OriginState) : Bool :=
  match SShape.Certificate.target row.index with
  | .branchReg r returned =>
    let expected : OriginAtom := match row.context.reverse with
      | [] => .host
      | call::_ => .code (4*(call+1))
    decide (r = 30 ∧ returned = true) && originEntails (originGP state r) (originAtom expected)
  | _ => true

def originCheck (number : Nat) : Bool :=
  let row := originRow number
  decide (row.index < 4359) &&
  decide (row.next.map (fun next => ((originRow next).context,(originRow next).index)) = originNext row.context row.index) &&
  row.next.all (fun next => decide (next < 4938)) &&
  match originState number with
  | none => true
  | some before =>
    let instruction := SShape.Certificate.target row.index
    let after := originTransfer row.index instruction before
    originStateValid before && originReturnCheck row before &&
    (List.range row.next.length).all fun edge =>
      if originEdgePossible instruction (edge == 1) after then
        match originState row.next[edge]! with
        | none => false
        | some next => originStateEntails (originEdge instruction (edge == 1) after) next
      else true

def originCheckChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4938-64*chunk))).all (fun offset => originCheck (64*chunk+offset))

#eval do
  let failures := (List.range 4938).filter (fun number => !originCheck number)
  IO.println s!"Origin candidate: {failures.length} failing transfers; first {failures.take 12}"
  for number in failures.take 12 do
    IO.println s!"  {number}: index {(originRow number).index}, context {(originRow number).context}"

end SDscan.Split.InlineIdent
