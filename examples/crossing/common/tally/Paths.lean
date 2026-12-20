-- @ref LLP 0049.017.014#chunk-contracts
import Supplier

namespace Paths
open Route Lap Rows

-- Separate witness for the remaining dispatch condition. It suffices
-- to exhibit two distant keys anywhere in the original packet.
theorem separated {r : Regs} {m : Memory} {i j : Nat}
    (left : i < (low (r 2)).toNat) (right : j < (low (r 2)).toNat)
    (gap : (Envelope.data m (r 0) i).toNat+4 ≤ (Envelope.data m (r 0) j).toNat) :
    Network.Supported r m := by
  intro _ _ _ lo hi part
  have a := (part.between i left).1
  have b := (part.between j right).2
  rw [Nat.zero_add,BitVec.le_def] at a b
  obtain ⟨_,top⟩ := Envelope.narrow part
  have h : hi.toNat < 4294967296 := by
    have eq := congrArg BitVec.toNat top
    rw [Batch.low_nat] at eq;omega
  refine ⟨by intro eq;rw [eq] at b;omega,?_⟩
  rw [BitVec.lt_def,Batch.low_nat,BitVec.toNat_sub_of_le (by rw [BitVec.le_def];omega)]
  change 3 < (hi.toNat-lo.toNat)%4294967296
  omega

-- Full linked execution, with no comparison to the older fragment
-- evaluator. Use two different nonzero incoming vector files.
def ptr (j : Nat) : Word := BitVec.ofNat 64 (100+4*j)
def input (bad : Nat) (flat : Bool) : Memory := fun x =>
  if x == ptr bad then 5 else if flat then 2 else
  if x == ptr 0 then 0 else if x == ptr 1 then 4 else 1

def args (k : Nat) : Regs := fun i => match i with
  | 0 => 100
  | 1 => BitVec.ofNat 64 (k+5)
  | 2 => BitVec.ofNat 64 k
  | 3 => 2048
  | 30 => 724
  | 31 => 4096
  | _ => BitVec.ofNat 64 i

def lanes (seed : Word) : Lanes.Values := fun i => seed + BitVec.ofNat 64 i

def replay (a : Image) (seed : Word) (k bad : Nat) (flat : Bool) (expected : List Nat) :=
  let m := input (if bad < k then bad else 600) flat
  let prior := [Event.read 104, .write 2032 777]
  let failed := bad < k
  let status := if failed then 0x200000000 + BitVec.ofNat 64 bad else 0
  let lo : Word := if failed || k < 64 then 0 else if flat then 2 else 0
  let hi : Word := if failed || k < 64 then 0 else if flat then 2 else 4
  match Network.body a (lanes seed) 1900 {r:=args k} ⟨m,prior⟩ with
  | some (t,link,l) =>
    t.r 0 == 0 && link == 724 && t.r 31 == 4096 &&
    Slot.load64 l.mem 2048 == status && l.mem 2056 == lo && l.mem 2060 == hi &&
    l.events == ([Event.write 2060 hi,.write 2056 lo,.write 2052 (low (status >>> 32)),
      .write 2048 (low status)] ++ ((expected.map ptr).reverse.map Event.read ++ prior))
  | _ => false

def passes (a : Image) :=
  [63,64,127,128,129,255,256,257].all fun k =>
    let reads := (if k < 64 then [] else [0,1]) ++ List.range k
    replay a 0xffffffff k 600 false reads && replay a 17 k 600 false reads &&
      replay a 17 k 600 true reads

-- An invalid lane does not stop the paired vector loads early.
-- Its group is rescanned only up to and including the first invalid key.
def failures (a : Image) :=
  [0,1,2,127,128,129,230,255,256].all fun i =>
    let reads := if i < 2 then List.range (i+1) else [0,1] ++
      (if i < 256 then List.range ((i/128+1)*128) ++ List.range' (i/128*128) (i%128+1)
       else List.range 257)
    replay a 91 257 i false reads

def changed (a : Image) :=
  let edit := Returned.Test.replace a
  let ok := fun v => replay v 91 257 129 false
    ([0,1] ++ List.range 256 ++ [128,129])
  -- Remove a vector load, bypass the second group or jump past the
  -- first rejected lane. Never execute an altered native program.
  !(Mixed.linked (Walking.code (edit 81 0)) (a.pc 81) (Mapped.site a).fast.groups.words) &&
    !(ok (edit 81 0)) && !(ok (edit 75 0x17ffffd3)) && !(ok (edit 172 0x14000001))

-- A scalar result taken from a live-in lane is legal to execute but
-- cannot be replaced by a run from an unrelated bank.
def sample : Lanes.File := {x:=Lanes.assign (fun _ => none) 17 (some (.input 0))}

theorem needed : Lanes.run 16 [0x1e260011] {} = some sample ∧ ¬ Mixed.Closed sample := by
  refine ⟨rfl,?_⟩
  intro closed
  rcases closed 17 (by decide) with empty|⟨op,mask,hit,bound⟩
  · contradiction
  change some (2^0 : Nat) = some mask at hit
  cases hit
  exact absurd (bound 0 (by decide)) (by decide)

def guards :=
  (Mixed.fetch 1 0x1e260011).isNone &&
  (Mixed.fetch 0 0x6dbf27e8).isNone &&
  (Mixed.fetch 0 0x6cc127e8).isNone &&
  (Mixed.fetch 0 0x4f00e408).isNone &&
  (Mixed.fetch 0 0x1e26001f).isNone &&
  (Mixed.fetch 0 0xad400000).isNone &&
  !(Mixed.untouched [0x6ea06408] 8) &&
  Mixed.untouched [0x6ea06408] 9

-- Two different bad lanes in group 0 and another in group 1. Refuse
-- a temporary result if it reports the second fault or reads group 1.
def precedence (a : Image) :=
  let m := put (put (input 99 false) (ptr 41) 5) (ptr 189) 6
  let reads := [0,1] ++ List.range 128 ++ List.range 42
  match Network.body a (lanes 23) 1900 {r:=args 257} ⟨m,[]⟩ with
  | some (_,_,l) =>
    Slot.load64 l.mem 2048 == 0x200000029 &&
    l.events.drop 4 == (reads.map ptr).reverse.map Event.read
  | none => false

-- Check the observation even when an invalid width exceeds all limits.
def noRead (a : Image) :=
  match Network.body a (lanes 7) 32 {r:=change (args 0) 2 0xffffffff} ⟨input 0 false,[]⟩ with
  | some (_,_,l) => Slot.load64 l.mem 2048 == 0x100000000 &&
    l.events == [Event.write 2060 0, .write 2056 0, .write 2052 1, .write 2048 0]
  | none => false

-- Both paths validate. Only the four-apart case gets the current
-- ordinary updater proof. Read the dispatch fields from the real slot.
def boundary (a : Image) (hi : Word) :=
  let m := put (input 600 false) (ptr 1) hi
  match Network.body a (lanes 29) 1900 {r:=args 257} ⟨m,[]⟩ with
  | some (_,_,l) =>
    Slot.load64 l.mem 2048 == 0 && l.mem 2056 == 0 && l.mem 2060 == hi
  | _ => false

end Paths
