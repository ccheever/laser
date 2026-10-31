import SDscan.Split.InlineIdent.Origins.Shaped

/-! [inferred] Native-prefix facts for descriptors, bounds, and return origins.
These facts describe actual values; proposed fixed points are checked later.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover context from execution rather than admission alone.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

inductive OriginAtom where
  | literal (value : Nat)
  | source | size | length | tokens | capacity | refusals | scratch | frames | host
  | code (byte : Nat)
  | frame (byte : Nat)
  | external (region byte : Nat)
  deriving Repr,BEq,DecidableEq,Inhabited

def OriginAtom.value (a : EntryInput) (host : Addr) : OriginAtom → Addr
  | .literal n => BitVec.ofNat 64 n
  | .source => a.source | .size => BitVec.ofNat 64 a.n
  | .length => BitVec.ofNat 64 (a.n+64)
  | .tokens => a.tokens | .capacity => BitVec.ofNat 64 a.tokenCapacity
  | .refusals => a.refusals | .scratch => a.scratch | .frames => a.frames
  | .host => host | .code byte => a.imageBase+BitVec.ofNat 64 byte
  | .frame byte => a.frames+BitVec.ofNat 64 byte
  | .external region byte =>
      (match region with | 0 => a.source | 1 => a.tokens | 2 => a.refusals | _ => a.scratch)+BitVec.ofNat 64 byte

structure OriginFact where
  exact : Option OriginAtom := none
  lower : Nat := 0
  upper : Option Nat := none
  nUpper : Option Int := none
  deriving Repr,BEq,DecidableEq,Inhabited

def OriginFact.Holds (a : EntryInput) (host : Addr) (fact : OriginFact) (value : Addr) : Prop :=
  (∀ atom, fact.exact = some atom → value = atom.value a host) ∧
  fact.lower ≤ value.toNat ∧
  (∀ upper, fact.upper = some upper → value.toNat ≤ upper) ∧
  (∀ upper, fact.nUpper = some upper → (value.toNat : Int) ≤ (a.n : Int)+upper)

inductive OriginOperand where
  | reg (r : Fin 31)
  | literal (value : Addr)
  deriving Repr,BEq,DecidableEq

structure OriginCompare where
  left : Option OriginOperand
  right : Option OriginOperand
  leftFact : OriginFact
  rightFact : OriginFact
  deriving Repr,BEq,DecidableEq

structure OriginState where
  gp : Array OriginFact := Array.replicate 31 {}
  homes : List (Nat × OriginFact) := []
  compare : Option OriginCompare := none
  truth : Option (Reg × BitVec 4) := none
  aliases : List (List Nat) := []
  deriving Repr,BEq,DecidableEq,Inhabited

def OriginOperand.value (s : Arm64.State) : OriginOperand → Addr
  | .reg r => s.x r
  | .literal value => value

def OriginState.Holds (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : FragmentV1Machine.State) : Prop :=
  facts.gp.size = 31 ∧
  (∀ r : Fin 31, OriginFact.Holds a host (facts.gp[r.val]?.getD {}) (s.machine.x r)) ∧
  (∀ offset fact, (offset,fact) ∈ facts.homes →
    OriginFact.Holds a host fact (s.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8)) ∧
  (∀ comparison, facts.compare = some comparison →
    ∃ left right : Addr,
      s.machine.flags = (Arm64.addWithCarry left (~~~right) true).2 ∧
      comparison.leftFact.Holds a host left ∧ comparison.rightFact.Holds a host right ∧
      (∀ operand, comparison.left = some operand → operand.value s.machine = left) ∧
      (∀ operand, comparison.right = some operand → operand.value s.machine = right)) ∧
  (∀ r cond, facts.truth = some (r,cond) →
    s.machine.readX r = if Arm64.condition s.machine.flags cond then 0 else 1) ∧
  (∀ group ∈ facts.aliases, ∀ r ∈ group, ∀ q ∈ group,
    ∀ hr : r < 31, ∀ hq : q < 31, s.machine.x ⟨r,hr⟩ = s.machine.x ⟨q,hq⟩)

def originUnknown : OriginFact := {}
def originLiteral (value : Nat) : OriginFact :=
  ⟨some (.literal value),value,some value,if value ≤ 64 then some value else none⟩
def originAtom (atom : OriginAtom) : OriginFact :=
  ⟨some atom,0,none,if atom == .size then some 0 else none⟩

def originHome (facts : OriginState) (offset : Nat) : OriginFact :=
  (facts.homes.find? (fun pair => pair.1 == offset)).map Prod.snd |>.getD {}

def originGP (facts : OriginState) (r : Reg) : OriginFact :=
  if r.toNat < 31 then facts.gp[r.toNat]?.getD {} else originLiteral 0

def originDropAlias (facts : OriginState) (r : Nat) : OriginState :=
  {facts with aliases := facts.aliases.filterMap fun group =>
    let next := group.filter (· != r)
    if 2 ≤ next.length then some next else none}

def originWriteGP (facts : OriginState) (r : Reg) (fact : OriginFact) : OriginState :=
  if r.toNat < 31 then { (originDropAlias facts r.toNat) with gp := facts.gp.set! r.toNat fact } else facts

def originCopyGP (facts : OriginState) (destination source : Reg) : OriginState :=
  let next := originWriteGP facts destination (originGP facts source)
  if destination.toNat < 31 && source.toNat < 31 then
    if destination == source then {next with aliases := facts.aliases} else
    let related := (next.aliases.find? (fun group => group.contains source.toNat)).getD [source.toNat]
    {next with aliases := (destination.toNat::related)::next.aliases.filter (fun group => !group.contains source.toNat)}
  else next

def originWriteHome (facts : OriginState) (offset : Nat) (fact : OriginFact) : OriginState :=
  { facts with homes := (if fact == originUnknown then [] else [(offset,fact)])++
      facts.homes.filter (fun pair => pair.1 != offset) }

def originOptionalMax {α : Type} [Max α] : Option α → Option α → Option α
  | some a,some b => some (max a b)
  | _,_ => none

def originOptionalMin {α : Type} [Min α] : Option α → Option α → Option α
  | some a,some b => some (min a b)
  | some a,none => some a
  | none,some b => some b
  | none,none => none

def originMeetFact (old refined : OriginFact) : OriginFact :=
  { exact := refined.exact.orElse (fun _ => old.exact)
    lower := max old.lower refined.lower
    upper := originOptionalMin old.upper refined.upper
    nUpper := originOptionalMin old.nUpper refined.nUpper }

def originJoinFact (a b : OriginFact) : OriginFact :=
  ⟨if a.exact == b.exact then a.exact else none,min a.lower b.lower,
    originOptionalMax a.upper b.upper,originOptionalMax a.nUpper b.nUpper⟩

def originWidenFact (a b : OriginFact) : OriginFact :=
  let joined := originJoinFact a b
  { joined with
    upper := if joined.upper == a.upper then joined.upper else none }

def originJoinCompare : Option OriginCompare → Option OriginCompare → Option OriginCompare
  | some a,some b => some {
      left := if a.left == b.left then a.left else none
      right := if a.right == b.right then a.right else none
      leftFact := originWidenFact a.leftFact b.leftFact
      rightFact := originWidenFact a.rightFact b.rightFact }
  | _,_ => none

def originJoin (a b : OriginState) : OriginState :=
  { gp := (Array.range 31).map (fun r => originWidenFact (a.gp[r]!) (b.gp[r]!))
    homes := a.homes.filterMap fun (offset,fact) =>
      let merged := originWidenFact fact (originHome b offset)
      if merged == originUnknown then none else some (offset,merged)
    compare := originJoinCompare a.compare b.compare
    truth := if a.truth == b.truth then a.truth else none
    aliases := a.aliases.flatMap fun left => b.aliases.filterMap fun right =>
      let shared := left.filter right.contains
      if 2 ≤ shared.length then some shared else none }

def originInitial : OriginState :=
  { gp := (Array.range 31).map fun r =>
      match r with
      | 0 => originAtom .source | 1 => originAtom .size | 2 => originAtom .tokens
      | 3 => originAtom .capacity | 4 => originAtom .refusals | 5 => originAtom .scratch
      | 6 => originAtom .frames | 30 => originAtom .host | _ => {} }

end SDscan.Split.InlineIdent
