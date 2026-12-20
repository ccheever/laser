-- @ref LLP 0049.017.014#chunk-contracts
import LowMask

namespace ShortCode
open Route Wide ByteLeaf ScanLaw

def run := Reach.run

def Read (p : Text) := ∀ m s b n, run p m 88 (n+1) s b =
    (if b.permits (s.r 0) 8 then some (s,Reach.readD m b 0 (s.r 0)) else none).bind
      fun y => run p m 89 n y.1 y.2

def Compute (p : Text) := ∀ m s b n, run p m 89 (n+7) s b =
    let t := Chunks.painted .delegate b
    run p m 96 n (s.set 3 (low (moveD (t.q 1)))) t

def Test (p : Text) := ∀ m s b n, run p m 96 (n+1) s b =
    if (low (s.r 3) == 0) != true then run p m 74 n s b else run p m 97 n s b

def flag (s : State) := {s with flags := some (s.r 1,8),wordFlags := false,zero := none}

def Last (p : Text) := ∀ m s b n, run p m 97 (n+2) s b =
    if s.r 1 = 8 then run p m 103 n (flag s) b else run p m 99 n (flag s) b

def Reset (p : Text) := ∀ m s b n, run p m 99 (n+4) s b =
    run p m 88 n (Segments.reset s 8) b

def Finish (p : Text) := ∀ m s b n, run p m 103 (n+2) s b =
    some ⟨(s.r 30).toNat,s.set 0 (s.r 2),b⟩

def Start (p : Text) := ∀ m s b n, run p m 61 (n+1) s b =
    if (s.r 1 == 0) != false then run p m 72 n s b else run p m 62 n s b

def Byte (p : Text) := ∀ m s b n, run p m 62 (n+1) s b =
    (if b.permits (s.r 0) 1 then some (Reach.readByte m s b 3 0) else none).bind
      fun y => run p m 63 n y.1 y.2

def compare (s : State) (x : Word) :=
  {s with flags := some (low (s.r 3),x),wordFlags := true,zero := none}

def negative (v : Word) := ((low v).setWidth 32).slt 32

def Decide (p : Text) := ∀ m s b n, run p m 63 (n+6) s b =
    if negative (s.r 3) then run p m 72 (n+4) (compare s 32) b
    else if low (s.r 3) = 34 then run p m 72 (n+2) (compare s 34) b
    else if low (s.r 3) = 92 then run p m 72 n (compare s 92) b
    else run p m 69 n (compare s 92) b

def plus (s : State) := {Segments.bump s 1 with
  flags := some (s.r 1,1),wordFlags := false,zero := none}

def Move (p : Text) := ∀ m s b n, run p m 69 (n+3) s b =
    if s.r 1 = 1 then run p m 72 n (plus s) b else run p m 62 n (plus s) b

structure Linked (p : Text) : Prop where
  read : Read p
  compute : Compute p
  test : Test p
  last : Last p
  reset : Reset p
  finish : Finish p
  start : Start p
  byte : Byte p
  decide : Decide p
  move : Move p

end ShortCode
