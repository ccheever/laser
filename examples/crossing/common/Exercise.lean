-- @ref LLP 0049.017.014#chunk-contracts
import Bridge
import ChunkChecks

namespace Exercise
open ByteLeaf Route ScanLaw Wide

def poison (i : Nat) := Masks.fill (193+i)

def state (a n : Nat) : State :=
  { r := fun j => if j == 0 then idx a else if j == 1 then idx n else idx (16384+4*j) }

-- Schedule oracle independent of the modeled counters, masks and branches.
def expected (a : Word) (xs : List UInt8) (i : Nat) : Log :=
  let n := xs.length
  let span := fun k => visits a (xs.take k) []
  let last := fun k w => visits (a+idx (n-w)) (xs.drop (n-w)) (span k)
  if n < 8 then span (i+1)
  else if n < 16 then if i < 8 || n == 8 then span 8 else last 8 8
  else if i < 16 then span 16
  else
    let bulk := 16+(n-16)/64*64
    let endAt := n/16*16
    if i < bulk then span (80+(i-16)/64*64)
    else if i < endAt then span (16+i/16*16)
    else if endAt == n then span n else last endAt 16

def matchesInput (p : Text) (base : Nat) (m : Journal.Memory) (xs : List UInt8) :=
  let s := state base xs.length
  let i := xs.findIdx (fun b => b < 32 || b == 34 || b == 92 || b ≥ 128)
  match RunWide.invoke p m s poison with
  | none => false
  | some y =>
    y.pc == (s.r 30).toNat && y.s.r 0 == idx i && y.b.log == expected (idx base) xs i &&
    (List.range' 18 14).all (fun j => y.s.r j == s.r j) &&
    (List.range' 8 8).all (fun j => List.ofFn (y.b.q j) == List.ofFn (poison j))

def single (p : Text) (n i : Nat) (b : UInt8) :=
  matchesInput p 4097 (ChunkChecks.sample i b) ((List.replicate n 65).set i b)

def grid (p : Text) :=
  [0,1,2,7,8,9,15,16,17,31,32,33,63,64,79,80,81,95,96,143,144,145].all fun n =>
    (List.range (n+1)).all fun i =>
      [31,34,92,127,128,255].all (single p n i)

def pad (n : Nat) := List.replicate n (65 : UInt8)

def multi (p : Text) :=
  (List.range 16).all fun offset =>
    let a := 4096+offset
    [[],[128,34],[92,255],pad 7++[34,0],pad 8++[128,34,92],
     pad 16++[255,34,92]++pad 61,pad 31++[34,128]++pad 47,
     pad 47++[0,34]++pad 31,pad 63++[92,128]++pad 15,pad 144++[34],
     pad 102++[34]++pad 16++[0]++pad 25].all fun xs =>
      matchesInput p a (ChunkChecks.piece xs a) xs

def restricted (p : Text) (n grant fuel : Nat) :=
  Reach.run p (ChunkChecks.sample n 34) 0 fuel (state 4097 n) ⟨poison,[],within 4097 grant⟩

def denied (p : Text) :=
  (restricted p 0 0 5).isNone &&
    [1,7,8,9,15,16,17,31,32,79,80,81,144,145].all fun n =>
      (restricted p n (n-1) (RunWide.ticks n)).isNone

def runs (p : Text) (n i : Nat) (b : UInt8) :=
  (RunWide.invoke p (ChunkChecks.sample i b) (state 4097 n) poison).isSome

def invoke (c : Passage.Site) (p : Text) (n : Nat) (m : Journal.Memory) :=
  let s : State := {r := fun j => if j == 27 then 4094 else if j == 21 then idx (n+3)
    else if j == c.cursor then 3 else idx (100*j)}
  Passage.run c m (Passage.deliver p m poison) c.start 14 s none

def caller (c : Passage.Site) (p : Text) (xs : List UInt8) (suffix : List UInt8 → Nat) :=
  Bridge.consume c xs suffix (invoke c p xs.length (ChunkChecks.piece xs 4097))

def raw (c : Passage.Site) (p : Text) (xs : List UInt8) :=
  let i := xs.findIdx (fun b => b < 32 || b == 34 || b == 92 || b ≥ 128)
  let l := expected 4097 xs i
  let want := match xs[i]? with
    | none => (idx i,c.full,l)
    | some b => (idx i,if b < 128 then c.ascii else c.high,Event.read (idx (4097+i)) b::l)
  invoke c p xs.length (ChunkChecks.piece xs 4097) == some want

def huge (c : Passage.Site) (p : Text) :=
  [2^31,2^32,2^63,2^64-4098].all fun n =>
    [34,128].all fun b =>
      let m := ChunkChecks.sample 0 b
      let l := visits 4097 (b::pad 15) []
      invoke c p n m == some (0,if b < 128 then c.ascii else c.high,.read 4097 b::l)

-- Start directly at the load to isolate its grant from B.HS.
def unlicensed (c : Passage.Site) :=
  let s := ((state 0 0).set c.ptr 4097).set c.len 3
  let attempt := fun i =>
    Passage.run c (fun _ => 0) (fun _ _ _ _ => none)
      (c.ascii-16) 5 (s.set c.index i) (some [])
  (attempt 2).isSome && (attempt 3).isNone && (attempt 4).isNone

def agree (c : Passage.Site) (p : Text) :=
  [[],[255,34],[128,65,92],[34,128],pad 15,pad 80,pad 81++[92],
   pad 143++[255,65,34,128],pad 144++[0]].all fun xs =>
    raw c p xs && caller c p xs (fun ys => (Prefix.scan ys).count) == some (Prefix.scan xs)

def refused (c : Passage.Site) (p : Text) :=
  let xs := pad 17++[255,65,34]++pad 60
  let wrongLink := ChunkChecks.change p 78 0xd65f03a0
  let good := fun ys => (Prefix.scan ys).count
  let bad := c.code.set 4 (c.start+16,0x94000001)
  (caller c wrongLink xs good).isNone &&
    (caller {c with code := bad} p xs good).isNone &&
    caller c p xs (fun _ => 0) == some ⟨18,false⟩ &&
    caller c p xs good == some ⟨19,false⟩

example : Reach.decode 0 0xad400000 = none := by decide +kernel
example : Reach.decode 0 0xad600400 = none := by decide +kernel
example : Reach.decode 0 0xad4007e0 = none := by decide +kernel
example : Reach.decode 0 0xfd4003e0 = none := by decide +kernel
example : Reach.decode 0 0x1e26003f = none := by decide +kernel
example : Reach.decode 0 0x39c0001f = none := by decide +kernel
example : Reach.decode 0 0x8b5f0800 = none := by decide +kernel
example : Reach.decode 0 0x94000001 = none := by decide +kernel
example : Reach.decode 1 0xad400400 = none := by decide +kernel
example : Reach.decode 0 0x1ad400400 = none := by decide +kernel
example : (Reach.twice (fun _ => 0) (state 4097 32)
    ⟨poison,[],within 4097 31⟩ 0 1 4097).isNone := by decide +kernel

-- Only the destination changes, keeping the address and mode intact.
-- The old read observation is blind to this. Running through TBNZ
-- distinguishes a refused WZR and a successful wrong-register exit.
def changeAt (c : Passage.Site) (j : Nat) (f : Nat → Nat) : Passage.Site :=
  match c.code[j]? with
  | none => c
  | some (pc,w) => {c with code := c.code.set j (pc,f w)}

def controlIndex (c : Passage.Site) :=
  let i := 2^32+1
  let s := ((state 0 0).set c.ptr 4097).set 0 (idx i)
  let m := ChunkChecks.sample i 255
  let run := fun n => Passage.run c m (fun _ _ _ _ => none)
    (c.start+20) 9 (s.set c.len (idx n)) (some [])
  ByteView.read m 4098 == 65 &&
    run (i+1) == some (idx i,c.high,[.read (idx (4097+i)) 255]) &&
    run i == some (idx i,c.full,[]) && run (i-1) == some (idx i,c.bounds,[])

-- Testing bit 7 and bit 31 agrees on sign-extended bytes, but the
-- local finish equation accepts arbitrary register contents.
def signTest (c : Passage.Site) (p : Text) :=
  let bit7 := changeAt c 12 (fun w => w ^^^ 0xc00000)
  let s := ((state 0 0).set c.index 3).set c.byte 128
  let finish := fun t => Passage.run t (fun _ => 0) (fun _ _ _ _ => none)
    (c.ascii-12) 4 s (some [])
  agree bit7 p && finish c == some (3,c.ascii,[]) && finish bit7 == some (3,c.high,[])

example : (Passage.load (fun _ => 0) (state 0 0) (some []) 8
    0xffffffffffffffff 1 0xffffffffffffffff).isNone := by decide +kernel

-- A refused WZR and a successful wrong-register exit can share an address.
def destinations (c : Passage.Site) (p : Text) :=
  let xs := pad 17++[255,65,34]++pad 60
  let good := fun ys => (Prefix.scan ys).count
  let gone := changeAt c 9 (fun w => w ||| 31)
  let other := changeAt c 9 (fun w => w/32*32+11)
  let invert := changeAt c 12 (fun w => w ^^^ 0x1000000)
  let loseIndex := changeAt c 10 (fun w => w/32*32+c.index)
  let loseByte := changeAt c 11 (fun w => w/32*32+c.byte)
  (caller loseIndex p xs good).isNone &&
    caller loseByte p xs good == some ⟨17,true⟩ &&
    (caller gone p xs good).isNone &&
    caller other p xs good == some ⟨17,true⟩ &&
    caller invert p xs good == some ⟨17,true⟩ &&
    caller c p xs good == some ⟨19,false⟩

-- At the caller cut X0 names the first byte, and CMP established 0 < 8.
-- Dropping flags must refuse. A stale Z can instead return a wrong
-- successful answer and skip the read, even with the same registers.
def resumeFlags (c : Passage.Site) (p : Text) :=
  let base : State := { r := fun i => if i == c.ptr then 4097 else if i == c.len then 8 else 0 }
  let s := Passage.compared c base
  let old := [Event.read 4104 65,Event.read 4103 65]
  let live := Event.read 4097 34 :: old
  let m := ChunkChecks.sample 0 34
  let tail := fun n t => Passage.run c m (fun _ _ _ _ => none) (c.start+24) n t (some old)
  let input : State := {r := fun j => if j == 27 then 4097 else if j == 21 then 8 else 0}
  let full := fun n => Passage.run c m (Passage.deliver p m poison) c.start n input none
  let log := Event.read 4097 34 :: expected 4097 (34::pad 7) 0
  tail 7 s == none && tail 8 base == none &&
    tail 8 {s with zero := some true} == some (0,c.full,old) &&
    tail 8 s == some (0,c.ascii,live) && tail 100 s == some (0,c.ascii,live) &&
    (full 13).isNone && full 14 == some (0,c.ascii,log) && full 100 == full 14

def border (p : Text) :=
  let m : Journal.Memory := fun _ => 0x41414141
  let top := 2^64-1
  [0,1,7,8,9,15,16,17,79,80,81,145].all fun n =>
    matchesInput p (top-n) m (pad n) &&
    (n == 0 || (RunWide.invoke p m (state (top-n+1) n) poison).isNone)

def flags (w : Nat) :=
  let test := {Reach.policy (fun _ => 0) with
    fetch := fun pc op => if pc == 0 then extended pc op else Reach.decode pc op}
  let s := (state 0 0).set 0 0xffffffff
  let b : Bank := ⟨poison,[],fun _ _ => false⟩
  (execute [(0,w),(4,0x5400004b),(8,0xd65f03c0),(12,0xd65f03a0)] test 4 0 s b).map (·.pc)

example : extended 0 0x7200001f = some (.testMask 0 1) := by decide +kernel
example : flags 0x7200001f = none := by decide +kernel
example : flags 0x7100001f = some (16384+4*29) := by decide +kernel
example : flags 0xf100001f = some (16384+4*30) := by decide +kernel
example : (Reach.twice (fun _ => 0) (state 4097 32)
    ⟨poison,[],within 4113 16⟩ 0 1 4097).isNone := by decide +kernel
example : (Reach.twice (fun _ => 0) (state 4097 32)
    ⟨poison,[],within 4097 16⟩ 0 1 4097).isNone := by decide +kernel

-- A log with the right length and bytes in the wrong order cannot
-- substitute for the actual trace. List head is most recent.
def pair : Sweep.Input := ⟨4097,[65,34],Locate.bad,by decide⟩

theorem ordered : ¬Sweep.Footprint pair 64 15 [.read 4097 65,.read 4098 34] := by
  have n : pair.count = 2 := rfl
  have hit : pair.first = 1 := by decide +kernel
  rintro (⟨e,_,_,_,h⟩|⟨_,_⟩|⟨c,i,_,_,_,_,_,h⟩)
  · have : e = 2 := by omega
    subst e; revert h;decide +kernel
  · omega
  · have size := congrArg List.length h
    rw [Sweep.Input.emit,Window.price,Sweep.Input.length (by omega),
      Sweep.Input.seen,Window.price,List.length_take] at size
    change 2 = pair.count-i+(min c 2+0) at size
    have eq : c = i := by omega
    subst c
    rcases (show i = 0 ∨ i = 1 by omega) with rfl|rfl <;> revert h <;> decide +kernel

end Exercise
