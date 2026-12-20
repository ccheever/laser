-- @ref LLP 0049.017.014#chunk-contracts
import Digits
namespace ChunkChecks
open Route Wide Masks Chunks Traverse ScanLaw ByteLeaf

-- An unaligned span. One byte can differ from 'A', even beyond the grant.
def sample (i : Nat) (b : UInt8) : Journal.Memory := fun a =>
  let t := 4097+i
  if a.toNat = t/4*4 then idx (0x41414141 - 65*256^(t%4) + b.toNat*256^(t%4))
  else 0x41414141

def trial (k : Mode) (p : Text) (n i : Nat) (b : UInt8) (ticks : Nat) (grant : Nat := n) :=
  let r : Regs := fun j => if j == 0 then 4097 else if j == 1 then idx n
    else if j == 4 then idx n + 0xffffffff00000000 else 193
  run p k (sample i b) 0 ticks {r := r} ⟨fun _ => fill 187,[],within 4097 grant⟩

def agrees (k : Mode) (p : Text) (n i : Nat) (b : UInt8) :=
  let got := trial k p n i b (fuel k (n/16)+head k)
  let batch := k == Mode.delegate && n ≥ 80
  let total := if batch then 16 else n/16*16
  let mark := b < 32 || b == 34 || b == 92 || (k == Mode.delegate && b ≥ 128)
  let taken := mark && i < total
  let walked := if taken then i/16*16 else total
  let stop := if taken then hit k else if batch then 28 else tail k
  match got with
  | none => false
  | some y =>
    let cursor := if k == Mode.mixed then y.s.r 8 else y.s.r 0 - 4097
    y.pc == loc p stop && cursor == idx walked &&
      y.b.log.length == walked + (if taken then 16 else 0) &&
      (!taken || Digits.first (y.s.r (out k)) == i%16) &&
      (k != Mode.mixed || ((List.ofFn (y.b.q 19)).all (· < 128)) == !(i < walked && b ≥ 128))

def casesFor (k : Mode) (p : Text) :=
  [16,17,31,32,47,63,64,79,80,81].all fun n =>
    (List.range (n+1)).all fun i =>
      [0,31,32,34,65,92,127,128,255].all (agrees k p n i)

def change (p : Text) (i w : Nat) : Text :=
  {p with code := p.code.set i (loc p i,w)}

-- A full-width first read is impossible under a zero-lookahead grant
-- when the first byte stops, irrespective of the permission to read memory.
theorem strict {a l} (bs : List UInt8) (cost : 16 ≤ List.length l) :
    ¬Window.Licensed a (34::bs) 0 l := by
  intro h
  have bound := (Window.cost h).2
  simp [inspected,Prefix.scan] at bound
  omega

example : Wide.decode 0 0x3ce86800 = some (.plugin 0x3ce86800) := by decide +kernel
example : Wide.decode 1 0x3ce86800 = none := by decide +kernel
example : Wide.decode 0 0x13ce86800 = none := by decide +kernel
example : Wide.decode 0 0x3ce86be0 = none := by decide +kernel
example : Wide.decode 0 0x3cff6800 = none := by decide +kernel
example : Wide.decode 0 0x9e66003f = none := by decide +kernel
example : Wide.decode 0 0x0f0d8421 = none := by decide +kernel
example : Wide.decode 0 0x6cc007e0 = none := by decide +kernel
example : Wide.decode 0 0x94000000 = none := by decide +kernel
example : Wide.decode 0 0x910003e0 = none := by decide +kernel
example : Wide.decode 0 0x4f00e41f = some (.plugin 0x4f00e41f) := by decide +kernel
example : shrink (fill 255) 8 = 0 := by decide +kernel
example : moveD (shrink (fill 255)) = 0xffffffffffffffff := by decide +kernel
example : (Wide.apply (fun _ => 0) {r := fun _ => 0} ⟨fun _ => fill 0,[],fun _ _ => false⟩
    (.pair .greater 30 29 28)).map (fun r => r.2.q 30 15) = some 0 := by decide +kernel
example : within 4097 16 4096 16 = false := by decide +kernel
example : within 4097 16 4097 16 = true := by decide +kernel
example : within 4097 16 4098 16 = false := by decide +kernel
example : within 0xfffffffffffffff8 16 0xfffffffffffffff8 16 = false := by decide +kernel

-- Exercise real address/value traces, simultaneous triggers, the
-- 79/80 handoff, each alignment, one tick too few and a short grant.
def piece (bytes : List UInt8) (base : Nat) : Journal.Memory := fun a =>
  let byte := fun j => if a.toNat+j < base then 224
    else bytes[a.toNat+j-base]?.getD 225
  idx ((byte 0).toNat + 256*(byte 1).toNat + 65536*(byte 2).toNat + 16777216*(byte 3).toNat)

def detailed (k : Mode) (p : Text) (offset : Nat) (xs : List UInt8) : Bool :=
  let n := xs.length
  let a := idx (4096+offset)
  let r : Regs := fun j => if j == 0 then a else if j == 1 || j == 4 then idx n else 193
  let executeAt := fun ticks grant =>
    run p k (piece xs (4096+offset)) 0 ticks {r := r} ⟨fun _ => fill 187,[],within a grant⟩
  let batch := k == Mode.delegate && n ≥ 80
  let cap := if batch then 16 else n/16*16
  let pos := xs.findIdx (Digits.trigger k)
  let taken := pos < cap
  let walked := if taken then pos/16*16 else cap
  let wanted := walked + (if taken then 16 else 0)
  let exit := if taken then hit k else if batch then 28 else tail k
  let ticks := head k + walked/16*(period k+9) + (if taken then 9 else 0)
    + 1 - (if !taken && batch then 2 else 0)
  match executeAt ticks n with
  | none => false
  | some y =>
    let seen := (xs.take walked).all (· < 128)
    y.pc == loc p exit && y.b.log == visits a (xs.take wanted) [] &&
      (!taken || Digits.first (y.s.r (out k)) == pos%16) &&
      (k != Mode.mixed || (List.ofFn (y.b.q 19)).all (· < 128) == seen) &&
      (executeAt (ticks-1) n).isNone && (executeAt ticks (wanted-1)).isNone

def high (k : Mode) (p : Text) (base : Word) : Bool :=
  let r : Regs := fun j => if j == 0 then base else 32
  let b : Bank := ⟨fun _ => fill 187,[],within base 32⟩
  let ans := run p k (fun _ => 0x41414141) 0 80 {r := r} b
  match ans with
  | none => false
  | some y => y.pc == loc p (tail k) && y.b.log == visits base (List.replicate 32 65) []

def wrapDenied (k : Mode) (p : Text) : Bool :=
  let a := idx (2^64-32)
  let r : Regs := fun j => if j == 0 then a else 32
  let b : Bank := ⟨fun _ => fill 187,[],within a 32⟩
  (run p k (fun _ => 0x41414141) 0 80 {r := r} b).isNone

def edges (k : Mode) (p : Text) :=
  let pad := fun n => List.replicate n (65 : UInt8)
  high k p (idx (2^64-33)) && wrapDenied k p &&
  (List.range 16).all fun off =>
    [pad 16,pad 32,pad 79,pad 80,pad 81,
     pad 15++[34,92]++pad 15,pad 16++[128,34,255]++pad 13,
     [34,128,92]++pad 13,[128,34,255]++pad 13,pad 14++[255,128,92,34]++pad 31,
     pad 1++[255]++pad 28++[34,0],pad 63++[92,0]++pad 14].all (detailed k p off)

def reaches (k : Mode) (p : Text) (n i : Nat) (b : UInt8) :=
  (trial k p n i b (fuel k (n/16)+head k)).isSome

-- Capture the first block before attempting a second read. Failure
-- alone cannot establish the trace of a partially executed program.
def shortSecond (k : Mode) (p : Text) : Bool :=
  let r : Regs := fun j => if j == 0 then 4097 else 32
  let b : Bank := ⟨fun _ => fill 187,[],within 4097 24⟩
  let pc := loc p (head k)
  let m := sample 40 128
  let watch := {Wide.policy m (pc :: (exits k).map (loc p)) with
    canStop := fun t => !t.log.isEmpty}
  match execute p.code watch 40 p.pc {r := r} b with
  | none => false
  | some y =>
    y.pc == pc && y.b.log == visits 4097 (List.replicate 16 65) [] &&
      pointer k y.s == 4113 && !y.b.permits 4113 16 &&
      (run p k m (head k) 40 y.s y.b).isNone && (run p k m 0 80 {r := r} b).isNone

def pattern (i byte : Nat) : Q := fun j =>
  if byte < 256 then UInt8.ofNat (if j.val = i then byte else byte*17 + j.val*23)
  else match byte with
    | 256 => 65
    | 257 => 34
    | 258 => if j.val = i then 92 else 65
    | 259 => if j.val = i then 128 else 65
    | 260 => if j.val = i then 0 else 65
    | 261 => if j.val = i then 34 else if j.val = (i+1)%16 then 255 else 65
    | 262 => if j.val = i then 255 else if j.val = (i+1)%16 then 34 else 65
    | _ => 255

-- Complete mask at a one-block cut, including non-hits, read from
-- the actual modeled register. A missing cut fails comparison.
def register (k : Mode) (p : Text) (i byte : Nat) : Option Word :=
  let bytes := List.ofFn (pattern i byte)
  let ptr := 4096+i
  let r : Regs := fun j => if j == 0 then idx ptr else 16
  let b : Bank := ⟨fun _ => fill 187,[],within (idx ptr) 16⟩
  (run p k (piece bytes ptr) 0 40 {r := r} b).map (fun y => y.s.r (out k))

def maskGrid (p q : Text) :=
  (List.range 16).all fun i =>
    (List.range 264).all fun byte =>
      let v := pattern i byte
      register .mixed p i byte == some (Masks.result .mixed v) &&
        register .delegate q i byte == some (Masks.result .delegate v)

-- A lone quote in lane eight produces a mask invisible to a W test.
-- Check that the mutation computes the right mask and takes a wrong edge.
def width (k : Mode) (p : Text) :=
  let narrow := match k with
    | .mixed => change p 17 0x3500032b
    | .delegate => change p 16 0x35000743
  let test := fun program => trial k program 16 8 34 40
  match test p, test narrow with
  | some ok, some bad =>
    ok.s.r (out k) == 0xf00000000 && bad.s.r (out k) == ok.s.r (out k) &&
      ok.pc == loc p (hit k) && bad.pc == loc p (tail k)
  | _,_ => false

end ChunkChecks
