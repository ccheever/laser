-- @ref LLP 0049.017.014#chunk-contracts
import Masks

-- Equations for two linked schedules. Each mentions the original
-- program on both sides, with arbitrary remaining fuel on backedges.
namespace Chunks
open Route ByteLeaf Wide Masks

def head : Mode → Nat | .mixed => 9 | .delegate => 8
def hit : Mode → Nat | .mixed => 42 | .delegate => 74
def tail : Mode → Nat | .mixed => 22 | .delegate => 23
def exits : Mode → List Nat | .mixed => [42,22] | .delegate => [74,23,28]
def out : Mode → Nat | .mixed => 11 | .delegate => 3
def len (k : Mode) (s : State) := match k with
  | .mixed => low (s.r 4)
  | .delegate => s.r 1

def loc (p : Text) (i : Nat) := p.pc + 4*i
def run (p : Text) (k : Mode) (m : Journal.Memory) (i n : Nat) (s : State) (b : Bank) :=
  execute p.code (Wide.policy m ((exits k).map (loc p))) n (loc p i : Nat) s b

def init (k : Mode) (s : State) : State := match k with
  | .mixed => (s.set 8 0).set 9 0
  | .delegate => {s.set 2 (s.r 1) with flags := some (s.r 1,8),zero := none,wordFlags := false}

def start (k : Mode) (s : State) : State :=
  let t := init k s
  match k with
  | .mixed =>
    {t.set 10 (low (s.r 4 - 16)) with flags := some (low (s.r 4),16),zero := none,wordFlags := true}
  | .delegate => {t with flags := some (s.r 1,16)}

def setup (b : Bank) := ((b.put 16 (fill 32)).put 17 (fill 34)).put 18 (fill 92)
def ready (k : Mode) (b : Bank) := match k with
  | .mixed => (setup b).put 19 (fill 0)
  | .delegate => setup b

def Launch (k : Mode) (p : Text) := ∀ m s b n,
  run p k m 0 (n+head k) s b =
  let next := run p k m (head k) n (start k s) (ready k b)
  match k with
  | .mixed =>
    if (len k s == 0) != false then run p k m 38 (n+6) (init k s) b
    else if len k s < 16 then run p k m 27 (n+4) (start k s) b else next
  | .delegate =>
    if len k s < 8 then run p k m 61 (n+5) (init k s) b
    else if len k s < 16 then run p k m 88 n (start k s) (setup b) else next

def pointer (k : Mode) (s : State) := match k with
  | .mixed => s.r 0 + s.r 8
  | .delegate => s.r 0

def painted (k : Mode) (b : Bank) :=
  let x := Wide.zip (cmp k) (b.q 16) (b.q 0)
  let y := Wide.zip .equal (b.q 0) (b.q 17)
  let z := Wide.zip .equal (b.q 0) (b.q 18)
  let xy := Wide.zip .union x y
  let t := (((b.put 1 x).put 2 y).put (if k == .mixed then 3 else 0) z).put 1 xy
  let u := paint k (b.q 16) (b.q 17) (b.q 18) (b.q 0)
  (t.put (if k == .mixed then 1 else 0) u).put 1 (shrink u)

def Read (k : Mode) (p : Text) := ∀ m s b n,
  run p k m (head k) (n+1) s b =
    (if b.permits (pointer k s) 16 then some (s,fetchQ m b 0 (pointer k s)) else none).bind
      fun u => run p k m (head k+1) n u.1 u.2

def Prepare (k : Mode) (p : Text) := ∀ m s b n,
  run p k m (head k+1) (n+7) s b =
    let t := painted k b
    run p k m (head k+8) n (s.set (out k) (moveD (t.q 1))) t

def Test (k : Mode) (p : Text) := ∀ m s b n,
  run p k m (head k+8) (n+1+1) s b =
    if (s.r (out k) == 0) != true then some ⟨loc p (hit k),s,b⟩
    else run p k m (head k+9) (n+1) s b

def plus (k : Mode) (s : State) : State :=
  match k with
  | .mixed =>
    let u := s.set 8 (low (s.r 8+16))
    {u with flags := some (low (u.r 8),low (u.r 10)),zero := none,wordFlags := true}
  | .delegate =>
    let u := (s.set 0 (s.r 0+16)).set 1 (s.r 1-16)
    {u with flags := some (u.r 1,16),zero := none,wordFlags := false}

def merge (k : Mode) (b : Bank) := match k with
  | .mixed => b.put 19 (Wide.zip .union (b.q 19) (b.q 0))
  | .delegate => b

def period : Mode → Nat | .mixed => 4 | .delegate => 6

def Advance (k : Mode) (p : Text) := ∀ m s b n,
  run p k m (head k+9) (n+1+period k) s b =
    let u := plus k s
    let t := merge k b
    let next := run p k m (head k) (n+1) u t
    let exit := some (Cut.mk (loc p (tail k)) u t)
    match k with
    | .mixed => if low (u.r 10) < low (u.r 8) then exit else next
    | .delegate =>
      if u.r 1 < 64 then (if u.r 1 < 16 then exit else next)
      else some ⟨loc p 28,{u with flags := some (u.r 1,64)},t⟩

structure Linked (k : Mode) (p : Text) : Prop where
  launch : Launch k p
  read : Read k p
  prepare : Prepare k p
  test : Test k p
  advance : Advance k p

end Chunks
