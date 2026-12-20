-- @ref LLP 0049.017.014#chunk-contracts
import Narrow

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

def Test (p : Text) := ∀ m s b n, run p m 55 (n+1) s b =
    if (s.r 3 == 0) != true then run p m 105 n s b else run p m 56 n s b

def Move (p : Text) := ∀ m s b n, run p m 56 (n+2) s b =
    run p m 58 n (Segments.bump s 64) b

def Advance (p : Text) := ∀ m s b n, run p m 58 (n+2) s b =
    if s.r 1 < 64 then run p m 60 n (Segments.flags s) b
    else run p m 28 n (Segments.flags s) b

def Jump (p : Text) := ∀ m s b n, run p m 60 (n+1) s b = run p m 21 n s b

def split4 (b : Bank) := map4 b 4 (fun i => shrink (b.q i))
def unpack (s : State) (t : Bank) :=
  (((s.set 3 (moveD (t.q 4))).set 4 (moveD (t.q 5))).set 5 (moveD (t.q 6))).set 6 (moveD (t.q 7))

def Unpack (p : Text) := ∀ m s b n, run p m 105 (n+8) s b =
    let t := split4 b
    run p m 113 n (unpack s t) t

def Choose (p : Text) := ∀ m s b n, run p m 113 (n+4) s b =
    if (s.r 3 == 0) != true then run p m 74 (n+3) s b else
    if (s.r 4 == 0) != true then run p m 79 (n+2) s b else
    if (s.r 5 == 0) != true then run p m 82 (n+1) s b else run p m 85 n s b

def copy (s : State) (r : Nat) (w : Word) := (s.set 3 (s.r r)).set 1 (s.r 1-w)
def One (p : Text) := ∀ m s b n, run p m 79 (n+3) s b = run p m 74 n (copy s 4 16) b
def Two (p : Text) := ∀ m s b n, run p m 82 (n+3) s b = run p m 74 n (copy s 5 32) b
def Three (p : Text) := ∀ m s b n, run p m 85 (n+3) s b = run p m 74 n (copy s 6 48) b

structure Linked (p : Text) : Prop where
  a : ReadA p
  b : ReadB p
  compare : Compare p
  reduce : Reduce p
  test : Test p
  move : Move p
  advance : Advance p
  jump : Jump p
  unpack : Unpack p
  choose : Choose p
  one : One p
  two : Two p
  three : Three p

end Quad
