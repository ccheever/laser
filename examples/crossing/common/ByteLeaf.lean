-- @ref LLP 0049.017.014#executing-the-provider
import ByteView

-- Scalar byte reads and ordered word writes share the caller's memory.
-- Calls, wider accesses and out-of-band exits are unavailable here.
namespace ByteLeaf
open Route

inductive Event where
  | read (address : Word) (value : UInt8)
  | write (address value : Word)
  deriving DecidableEq

abbrev Log := List Event
structure ReturnState where
  r : Regs
  link : Word
  log : Log

def policy : Policy (Log × Journal.Memory) ReturnState where
  fetch := extended
  load8 a l :=
    let b := ByteView.read l.2 a
    some (b,.read a b::l.1,l.2)
  store a v l :=
    some (.write a v::l.1,Journal.put l.2 a (low v))
  call _ _ _ _ := none
  done s l link := some ⟨s.r,link,l.1⟩

structure Text where
  pc : Nat
  code : Code

def Text.run (p : Text) (m : Journal.Memory) (idx fuel : Nat) (s : State) (l : Log) :=
  execute p.code policy fuel (p.pc+4*idx : Nat) s (l,m)

-- Return the actual scratch registers. Preserved registers and link
-- are checked in the provider proof, not imposed by this interpreter.
def Saved (r t : Regs) := ∀ i, (18 ≤ i ∧ i ≤ 29) ∨ i = 31 ∨ (40 ≤ i ∧ i ≤ 47) → t i = r i

def Returns (r : Regs) (v : Word) (l : Log) (run : Option ReturnState) :=
  ∃ y, run = some y ∧ y.link = r 30 ∧ Saved r y.r ∧ y.r 0 = 0 ∧
    y.log = .write (r 2) v::l

def visits (a : Word) (xs : List UInt8) (l : Log) : Log :=
  match xs with
  | [] => l
  | b::bs => visits (a+1) bs (.read a b::l)

-- A well-defined binding between authorized byte reads and a single
-- aligned output. Grants concern mathematical addresses.
structure Grant (r : Regs) (bytes : Bytes) (xs : List UInt8) : Prop where
  view : View bytes (r 0) xs
  len : (low (r 1)).toNat = xs.length
  size : xs.length < 2^31
  range : (r 0).toNat + xs.length < 2^64
  align : (r 2).toNat % 4 = 0
  out : (r 2).toNat + 4 ≤ 2^64
  live : r 0 ≠ 0 ∧ r 2 ≠ 0
  apart : xs.length = 0 ∨ (r 0).toNat + xs.length ≤ (r 2).toNat ∨ (r 2).toNat + 4 ≤ (r 0).toNat

end ByteLeaf
