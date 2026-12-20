-- @ref LLP 0049.017.014#executing-the-provider
import ByteLeaf
namespace LoopBody
open Route ByteLeaf

inductive Shape where
  | laser
  | matched
  deriving DecidableEq

def Shape.period : Shape → Nat | .laser => 14 | .matched => 12

def mark : Word := 0x80000000

def finish (s : State) (v : Word) (l : Log) : Option ReturnState :=
  some ⟨((s.set 8 v).set 0 0).r,s.r 30,.write (s.r 2 + BitVec.ofNat 64 0) (low v)::l⟩

def start (k : Shape) (s : State) : State :=
  match k with
  | .laser => ((s.set 8 0).set 10 (low (s.r 1))).set 9 mark
  | .matched => ((s.set 10 (low (s.r 1))).set 8 0).set 9 mark

def empty (k : Shape) (s : State) :=
  match k with
  | .laser => finish (s.set 9 mark) (low mark ||| low (s.r 1)) []
  | .matched => finish (s.set 10 (low (s.r 1))) mark []

def Launch (k : Shape) (p : Text) :=
  ∀ m s n, p.run m 0 (n+6+4) s [] =
    if (low (s.r 1) == 0) != false then empty k s else
    p.run m 4 (n+6) (start k s) []

def word (b : UInt8) : Word := BitVec.ofNat 64 b.toNat

def sample (k : Shape) (s : State) (b : UInt8) :=
  let t := s.set 11 (word b)
  match k with
  | .laser => t.set 12 (word b &&& 255)
  | .matched => t

def operand (k : Shape) (b : UInt8) :=
  match k with
  | .laser => low (word b &&& 255)
  | .matched => low (word b)

def halt (k : Shape) (s : State) (l : Log) :=
  match k with
  | .laser => finish s (low (s.r 9) ||| low (s.r 8)) l
  | .matched => finish s (low (s.r 8) ||| low (s.r 9)) l

def pick (k : Shape) (b : UInt8) :=
  match k with
  | .laser => ((low (signedByte (low (word b)))).setWidth 32).slt 0
  | .matched => !((word b &&& 128) == 0)

def advance (k : Shape) (s : State) (b : UInt8) : State :=
  let f := if pick k b then 0 else low (s.r 9)
  let t := match k with
    | .laser => ((s.set 11 (signedByte (low (word b)))).set 9 f).set 8 (s.r 8+1)
    | .matched => (s.set 8 (s.r 8+1)).set 9 f
  {t with wordFlags := false, zero := none, flags := some (s.r 10,s.r 8+1)}

def last (k : Shape) (s : State) (l : Log) :=
  match k with
  | .laser => finish s (low (s.r 9) ||| low (s.r 1)) l
  | .matched => finish (s.set 8 (s.r 1)) (low (s.r 1) ||| low (s.r 9)) l

def second : Shape → Word | .laser => 92 | .matched => 34
def third : Shape → Word | .laser => 34 | .matched => 92

-- The continuation is the very same graph with an arbitrary residual
-- budget. A taken back edge consumes exactly one period.
def Lap (k : Shape) (p : Text) :=
  ∀ m s l n, p.run m 4 (n+6+k.period) s l =
    let a := s.r 0 + s.r 8
    let b := ByteView.read m a
    let t := sample k s b
    let x := operand k b
    let log := Event.read a b :: l
    if x < 32 then halt k t log else
    if x = second k then halt k t log else
    if x = third k then halt k t log else
    let u := advance k t b
    if s.r 10 = s.r 8+1 then last k u log else
      p.run m 4 (n+6) u log

end LoopBody
