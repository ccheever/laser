-- @ref LLP 0049.017.014#chunk-contracts
import Stream

-- Program equations on arbitrary machine states. A continuation
-- always runs in the same linked image and retains all register writes.
namespace Segments
open Route Wide Masks ByteLeaf Chunks

def run := Reach.run
def launch (s : State) :=
  {s.set 2 (s.r 1) with flags := some (s.r 1,16),wordFlags := false,zero := none}

def Entry (p : Text) := ∀ m s b n,
  run p m 0 (n+8) s b =
    if s.r 1 < 8 then run p m 61 (n+5) (init .delegate s) b
    else if s.r 1 < 16 then run p m 88 n (launch s) (setup b)
    else run p m 8 n (launch s) (setup b)

def Read (p : Text) := ∀ m s b n,
  run p m 8 (n+1) s b =
    (if b.permits (s.r 0) 16 then some (s,fetchQ m b 0 (s.r 0)) else none).bind
      (fun y => run p m 9 n y.1 y.2)

def Compute (p : Text) := ∀ m s b n,
  run p m 9 (n+7) s b =
    let t := painted .delegate b
    run p m 16 n (s.set 3 (moveD (t.q 1))) t

def Test (p : Text) := ∀ m s b n,
  run p m 16 (n+1) s b =
    if (s.r 3 == 0) != true then run p m 74 n s b else run p m 17 n s b

def bump (s : State) (w : Word) :=
  (s.set 0 (s.r 0+w)).set 1 (s.r 1-w)

def Move (p : Text) := ∀ m s b n,
  run p m 17 (n+2) s b = run p m 19 n (bump s 16) b

def flags (s : State) := {s with flags := some (s.r 1,64),wordFlags := false,zero := none}

def Advance (p : Text) := ∀ m s b n,
  run p m 19 (n+2) s b =
    if s.r 1 < 64 then run p m 21 n (flags s) b else run p m 28 n (flags s) b

def residue (s : State) := {s with flags := some (s.r 1,16),wordFlags := false,zero := none}

def Residue (p : Text) := ∀ m s b n,
  run p m 21 (n+2) s b =
    if s.r 1 < 16 then run p m 23 n (residue s) b else run p m 8 n (residue s) b

def Last (p : Text) := ∀ m s b n,
  run p m 23 (n+1) s b =
    if (s.r 1 == 0) != false then run p m 72 n s b else run p m 24 n s b

def reset (s : State) (w : Word) := ((s.set 0 (s.r 0+s.r 1)).set 0 (s.r 0+s.r 1-w)).set 1 w

def Reset (p : Text) := ∀ m s b n,
  run p m 24 (n+4) s b = run p m 8 n (reset s 16) b

def Empty (p : Text) := ∀ m s b n,
  run p m 72 (n+2) s b = some ⟨(s.r 30).toNat,s.set 0 (s.r 2-s.r 1),b⟩

def finish (s : State) :=
  let k := (s.r 3).reverse.clz
  let t := ((s.set 3 (s.r 3).reverse).set 3 k).set 0 (s.r 2-s.r 1)
  t.set 0 (s.r 2-s.r 1 + (k >>> 2))

def Found (p : Text) := ∀ m s b n,
  run p m 74 (n+5) s b = some ⟨(s.r 30).toNat,finish s,b⟩

structure Linked (p : Text) : Prop where
  entry : Entry p
  read : Read p
  compute : Compute p
  test : Test p
  move : Move p
  advance : Advance p
  residue : Residue p
  last : Last p
  reset : Reset p
  empty : Empty p
  found : Found p

end Segments
