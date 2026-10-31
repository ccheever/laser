import SDscan.Split.Quote.ConstChecksDefs
import SDscan.Split.Quote.LimitTheorem

/-! [inferred] A small independent certificate extracts only the constant
frame pointers needed for indirect LexState accesses. The larger constant
proposal is an untrusted producer; every used edge is checked separately.
-- @ref LLP 0002.003#34-producers — quote only the pointer facts consumed by the semantic proof.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Home where
  offset : Nat
  target : Nat
  store : Nat
  deriving Repr, DecidableEq, BEq

def homes : List Home := [⟨0x43d0,0x4a20,708⟩,⟨0x43d8,0x4a28,711⟩,
  ⟨0x43e0,0x4a30,714⟩,⟨0x43e8,0x4a38,717⟩,⟨0x43f0,0x4a40,720⟩,
  ⟨0x43f8,0x4a48,723⟩,⟨0x4400,0x4a50,726⟩,⟨0x4408,0x4a58,729⟩,⟨0x4410,0x4b98,736⟩]
def slots : List Nat := homes.map Home.offset
def protectedSlots : List Nat := numericProtectedHomes++slots
def findHome (offset : Nat) : Option Home := homes.find? (fun home => home.offset == offset)
def setup (i : Nat) : Option (Bool × Nat) :=
  (homes.find? (fun home => i == home.store-1 || i == home.store)).map (fun home => (i == home.store,home.target))

syntax (name := quoteFrame16) "quote_frame16%" : term
open Meta Elab Term in
@[term_elab quoteFrame16] unsafe def elabQuoteFrame16 : TermElab := fun _ _ => do
  let info : Array (Option Addr) := (Array.range 4359).map fun i => do
    let regs ← ConstModel.row i
    match regs[16]?.join with
    | some (ConstModel.Tag.pointer ConstModel.Base.frames off) => some off
    | _ => none
  return toExpr ((Array.range 69).map fun j => info.extract (64*j) (64*(j+1)))

def frame16Model : Array (Array (Option Addr)) := quote_frame16%
def frame16 (i : Nat) : Option Addr := (frame16Model[i/64]?.getD #[])[i%64]?.join

def preserves16 (instruction : Instr) : Bool := match instruction with
  | .branch .. | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. => true
  | .vecToGP _ _ rd _ _ => rd != 16
  | _ => scalarPreserves 16 instruction

def setupEdge (i j : Nat) : Bool := match setup j with
  | none => true
  | some (false,target) => decide (target < 65536 ∧ Dead.code i = .moveWide .x64 .movz 0 (BitVec.ofNat 16 target) 0)
  | some (true,target) => decide (Dead.code i = .addSub .x64 false false 0 6 (.shifted 0 .lsl 0)) && setup i == some (false,target)

def load16 (instruction : Instr) (target : Addr) : Bool := match instruction with
  | .memory true .x rt base (.offset off) => rt == 16 && base == 6 &&
      (match findHome off.toNat with | none => false | some home => BitVec.ofNat 64 home.target == target)
  | _ => false

def reg16Edge (i j : Nat) : Bool := match frame16 j with
  | none => true
  | some target => load16 (Dead.code i) target || (preserves16 (Dead.code i) && frame16 i == some target)

def storeCheck (i : Nat) : Bool := match Dead.code i with
  | .memory false size rt base (.offset off) => if base == 6 then
      decide (size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904) &&
        match findHome off.toNat with
        | none => true
        | some home => decide (i = home.store ∧ rt = 0 ∧ setup i = some (true,home.target))
    else true
  | _ => true

def callback (i : Nat) : Bool := match Dead.code i with
  | .memory _ _ _ base (.offset _) => base == 16 && (frame16 i).isSome
  | _ => false

def callbackCheck (i : Nat) : Bool := match Dead.code i,frame16 i with
  | .memory _ size _ base (.offset off),some start => if base == 16 then
      decide ((start+off).toNat%8 = 0 ∧ (start+off).toNat+8 ≤ 25904 ∧ size.bytes ≤ 8 ∧ (start+off).toNat ∉ protectedSlots)
    else true
  | _,_ => true

def pointCheck (i : Nat) : Bool :=
  (Dead.next i).all (fun j => setupEdge i j && reg16Edge i j) && storeCheck i && callbackCheck i
def checkChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => pointCheck (64*chunk+k)

#eval show IO Unit from do
  IO.println s!"Frame-pointer failed points: {(List.range 4359).filter (fun i => !pointCheck i)}"
  IO.println s!"Frame-pointer callback sites: {(List.range 4359).filter callback}"

end SDscan.Split.Quote.FramePointer
