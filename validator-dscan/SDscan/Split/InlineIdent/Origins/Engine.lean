import SDscan.Split.InlineIdent.Origins.Facts

/-! [inferred] A deliberately small abstract transfer for the frozen scalar source.
Unsupported computed values become unknown. Indirect-store provenance is a
separate semantic obligation in the interpretation of these transfers.
-- @ref LLP 0002.003#34-producers — transfer computations propose facts, not proofs.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def originOperandUses : OriginOperand → List Nat
  | .reg r => [r.val]
  | .literal _ => []

def originOperandFact (facts : OriginState) : OriginOperand → OriginFact
  | .reg r => facts.gp[r.val]?.getD {}
  | .literal value => originLiteral value.toNat

def originForgetOperand (written : List Nat) (operand : OriginOperand) : Option OriginOperand :=
  if (originOperandUses operand).any written.contains then none else some operand

def originDefault (facts : OriginState) (instruction : Instr) : OriginState :=
  let effect := (SShape.Split.Values.hardwareEffects instruction).getD ([],[])
  let compare := if effect.2.contains 32 then none else facts.compare.map fun comparison =>
    {comparison with
      left := comparison.left.bind (originForgetOperand effect.2)
      right := comparison.right.bind (originForgetOperand effect.2)}
  let gp := effect.2.foldl (fun gp key => if key < 31 then gp.set! key originUnknown else gp) facts.gp
  let truth := if effect.2.contains 32 then none else facts.truth.filter fun predicate => !effect.2.contains predicate.1.toNat
  let next := effect.2.foldl originDropAlias facts
  { next with gp,compare,truth }

def originAdd (fact : OriginFact) (amount : Nat) : OriginFact :=
  if amount = 0 then fact else
  match fact.exact with
  | some (.literal value) => originLiteral ((BitVec.ofNat 64 value+BitVec.ofNat 64 amount).toNat)
  | some .size => if amount = 64 then originAtom .length else
      let upper := fact.nUpper.bind fun upper => if upper+(amount : Int) ≤ 64 then some (upper+(amount : Int)) else none
      if upper.isSome then {lower := fact.lower+amount,upper := fact.upper.map (·+amount),nUpper := upper} else {}
  | some .frames => originAtom (.frame amount)
  | some (.frame offset) => originAtom (.frame (offset+amount))
  | some .source => originAtom (.external 0 amount)
  | some .tokens => originAtom (.external 1 amount)
  | some .refusals => originAtom (.external 2 amount)
  | some .scratch => originAtom (.external 3 amount)
  | some (.external region offset) => originAtom (.external region (offset+amount))
  | _ =>
    let upper := fact.nUpper.bind fun upper => if upper+(amount : Int) ≤ 64 then some (upper+(amount : Int)) else none
    if upper.isSome then
      { lower := fact.lower+amount
        upper := fact.upper.map (·+amount)
        nUpper := upper }
    else {}

def originSub (fact : OriginFact) (amount : Nat) : OriginFact :=
  match fact.exact with
  | some (.literal value) => originLiteral ((BitVec.ofNat 64 value-BitVec.ofNat 64 amount).toNat)
  | _ =>
    if amount ≤ fact.lower then
      { lower := fact.lower-amount
        upper := fact.upper.map (·-amount)
        nUpper := fact.nUpper.map (·-(amount : Int)) }
    else {}

def originCompareOperand : Arm64.Operand → Option OriginOperand
  | .imm value => some (.literal value)
  | .shifted r .lsl 0 =>
      if bound : r.toNat < 31 then some (.reg ⟨r.toNat,bound⟩) else some (.literal 0)
  | _ => none

def originTransfer (index : Nat) (instruction : Instr) (facts : OriginState) : OriginState :=
  let next := originDefault facts instruction
  match instruction with
  | .logical .x64 .orr false d 31 (.shifted source .lsl 0) =>
      let copied := originCopyGP facts d source
      {copied with compare := next.compare, truth := next.truth}
  | .moveWide .x64 .movz d immediate amount =>
      originWriteGP next d (originLiteral ((immediate.setWidth 64 <<< amount).toNat))
  | .addSub .x64 subtract _ d source (.imm amount) =>
      let value := if subtract then originSub (originGP facts source) amount.toNat else originAdd (originGP facts source) amount.toNat
      let next := originWriteGP next d value
      match instruction with
      | .addSub .x64 true true 31 source rhs =>
          if bound : source.toNat < 31 then
            { next with compare := (originCompareOperand rhs).map fun right =>
              ⟨some (.reg ⟨source.toNat,bound⟩),some right,originGP facts source,originOperandFact facts right⟩ }
          else { next with compare := none }
      | _ => next
  | .addSub .x64 true true 31 source rhs =>
      if bound : source.toNat < 31 then
        { next with compare := (originCompareOperand rhs).map fun right =>
          ⟨some (.reg ⟨source.toNat,bound⟩),some right,originGP facts source,originOperandFact facts right⟩ }
      else next
  | .addSub .x64 subtract _ d source (.shifted operand .lsl 0) =>
      match (originGP facts operand).exact with
      | some (.literal amount) => originWriteGP next d
          (if subtract then originSub (originGP facts source) amount else originAdd (originGP facts source) amount)
      | _ => next
  | .bitfield .x64 false d source 0 top =>
      let old := originGP facts source
      originWriteGP next d { upper := some (2^(top+1)-1), nUpper := old.nUpper }
  | .memory true .x d 6 (.offset offset) => originWriteGP next d (originHome facts offset.toNat)
  | .memory false .x source 6 (.offset offset) =>
      if offset.toNat%8 = 0 && offset.toNat+8 ≤ 25904 then
        originWriteHome next offset.toNat (originGP facts source)
      else next
  | .memory false _ _ 6 _ => { next with homes := [] }
  | .memory true .x d base (.offset offset) =>
      match (originGP facts base).exact with
      | some (.frame start) => originWriteGP next d (originHome facts (start+offset.toNat))
      | _ => next
  | .memory false .x source base (.offset offset) =>
      match (originGP facts base).exact with
      | some (.frame start) => originWriteHome next (start+offset.toNat) (originGP facts source)
      | _ => {next with homes := next.homes.filter (fun pair => !SPromote.Context.proposal.taken.contains pair.1 || originEntails (originGP facts source) pair.2)}
  | .branch true _ => originWriteGP next 30 (originAtom (.code (4*(index+1))))
  | .adr false d offset => originWriteGP next d (originAtom (.code (BitVec.ofNat 64 (4*index)+offset).toNat))
  | .select .x64 .csel d a b _ => originWriteGP next d (originJoinFact (originGP facts a) (originGP facts b))
  | .select .x64 .csinc d 31 31 cond =>
      { (originWriteGP next d {upper := some 1,nUpper := some 1}) with truth := some (d,cond) }
  | _ => next

def originReadOperand (facts : OriginState) : OriginOperand → OriginFact
  | .reg r => facts.gp[r.val]?.getD {}
  | .literal value => originLiteral value.toNat

def originSetOperand (facts : OriginState) : OriginOperand → OriginFact → OriginState
  | .reg r,value =>
      let related := (facts.aliases.find? (fun group => group.contains r.val)).getD [r.val]
      { facts with gp := related.foldl (fun gp key => gp.set! key (originMeetFact (gp[key]?.getD {}) value)) facts.gp }
  | .literal _,_ => facts

def originRefineLe (facts : OriginState) (left right : Option OriginOperand)
    (leftFact rightFact : OriginFact) (strict : Bool) : OriginState :=
  let lhs := left.map (originReadOperand facts) |>.getD leftFact
  let rhs := right.map (originReadOperand facts) |>.getD rightFact
  let distance := if strict then 1 else 0
  let newLeft := { lhs with
    upper := originOptionalMin lhs.upper (rhs.upper.map (·-distance))
    nUpper := originOptionalMin lhs.nUpper (rhs.nUpper.map (·-(distance : Int))) }
  let newRight := { rhs with lower := max rhs.lower (lhs.lower+distance) }
  let next := match left with | some operand => originSetOperand facts operand newLeft | none => facts
  match right with | some operand => originSetOperand next operand newRight | none => next

def originCondition (cond : BitVec 4) (taken : Bool) (facts : OriginState) : OriginState :=
  match facts.compare with
  | some comparison =>
      let code := cond.toNat
      if (code = 3 && taken) || (code = 2 && !taken) then
        originRefineLe facts comparison.left comparison.right comparison.leftFact comparison.rightFact true
      else if (code = 9 && taken) || (code = 8 && !taken) then
        originRefineLe facts comparison.left comparison.right comparison.leftFact comparison.rightFact false
      else if (code = 8 && taken) || (code = 9 && !taken) then
        originRefineLe facts comparison.right comparison.left comparison.rightFact comparison.leftFact true
      else if (code = 2 && taken) || (code = 3 && !taken) then
        originRefineLe facts comparison.right comparison.left comparison.rightFact comparison.leftFact false
      else facts
  | none => facts

def originEdge (instruction : Instr) (taken : Bool) (facts : OriginState) : OriginState :=
  match instruction with
  | .branchCond cond _ =>
      let refined := originCondition cond taken facts
      match facts.truth with
      | some (r,predicate) =>
          if cond == predicate then
            if bound : r.toNat < 31 then originSetOperand refined (.reg ⟨r.toNat,bound⟩)
              (originLiteral (if taken then 0 else 1)) else refined
          else refined
      | none => refined
  | .compareBranch .x64 nonzero r _ =>
      let refined := if taken == nonzero then
          if bound : r.toNat < 31 then originSetOperand facts (.reg ⟨r.toNat,bound⟩)
            { (originGP facts r) with lower := max 1 (originGP facts r).lower } else facts
        else if bound : r.toNat < 31 then originSetOperand facts (.reg ⟨r.toNat,bound⟩) (originLiteral 0) else facts
      match facts.truth with
      | some (value,cond) => if r == value then originCondition cond (taken != nonzero) refined else refined
      | none => refined
  | _ => facts

def originEdgePossible (instruction : Instr) (taken : Bool) (facts : OriginState) : Bool :=
  match instruction with
  | .compareBranch .x64 nonzero r _ =>
      match (originGP facts r).exact with
      | some (.literal value) => (((BitVec.ofNat 64 value != 0) == nonzero) == taken)
      | _ => true
  | _ => true

end SDscan.Split.InlineIdent
