-- @ref LLP 0049.017.014#chunk-contracts
import Switch

namespace Quad
open Route ByteLeaf Wide Masks

def run := Reach.run
def ReadA (p : Text) := ∀ m s b n, run p m 28 (n+1) s b =
    (Reach.twice m s b 0 1 (s.r 0+0)).bind (fun y => run p m 29 n y.1 y.2)
def ReadB (p : Text) := ∀ m s b n, run p m 29 (n+1) s b =
    (Reach.twice m s b 2 3 (s.r 0+32)).bind (fun y => run p m 30 n y.1 y.2)

def map4 (b : Bank) (d : Nat) (v : Nat → Q) :=
  (((b.put d (v 0)).put (d+1) (v 1)).put (d+2) (v 2)).put (d+3) (v 3)

def compare4 (b : Bank) :=
  let x := fun i => Wide.zip .greater (b.q 16) (b.q i)
  let y := fun i => Wide.zip .equal (b.q i) (b.q 17)
  let z := fun i => Wide.zip .equal (b.q i) (b.q 18)
  let xy := fun i => Wide.zip .union (x i) (y i)
  let t := map4 (map4 (map4 (map4 b 4 x) 19 y) 0 z) 4 xy
  map4 t 0 (fun i => Wide.zip .union (z i) (xy i))

def Compare (p : Text) := ∀ m s b n, run p m 30 (n+20) s b =
    run p m 50 n s (compare4 b)

def reduce (b : Bank) :=
  let a := Wide.zip .union (b.q 0) (b.q 1)
  let c := Wide.zip .union (b.q 2) (b.q 3)
  let v := Wide.zip .union a c
  (((b.put 4 a).put 5 c).put 6 v).put 7 (shrink v)

def Reduce (p : Text) := ∀ m s b n, run p m 50 (n+5) s b =
    let t := reduce b
    run p m 55 n (s.set 3 (moveD (t.q 7))) t

def Test (p : Text) (entry : Nat) := ∀ m s b n, run p m 55 (n+1) s b =
    if (s.r 3 == 0) != true then run p m entry n s b else run p m 56 n s b

def Move (p : Text) := ∀ m s b n, run p m 56 (n+2) s b =
    run p m 58 n (Segments.bump s 64) b

def Advance (p : Text) := ∀ m s b n, run p m 58 (n+2) s b =
    if s.r 1 < 64 then run p m 60 n (Segments.flags s) b
    else run p m 28 n (Segments.flags s) b

def Jump (p : Text) := ∀ m s b n, run p m 60 (n+1) s b = run p m 21 n s b

structure Linked (p : Text) : Prop where
  a : ReadA p
  b : ReadB p
  compare : Compare p
  reduce : Reduce p
  move : Move p
  advance : Advance p
  jump : Jump p
  pick : ∃ entry, Test p entry ∧ Switch.Valid p entry

end Quad
