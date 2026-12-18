import Main

-- @ref LLP 0049.017.008#revision — distinguish concrete wrong answers
-- from cases where the model refuses to execute.
open Laser.Edit Laser.Edit.Prefix
namespace Resume.Controls

#guard (Arm.decodeAt 0 0xb8008423).isNone  -- +8
#guard (Arm.decodeAt 0 0xb8004421).isNone  -- base and data overlap
#guard (Arm.decodeAt 0 0xb8004430).isNone  -- w16
#guard (Arm.Gpr.partialW 9).x.isNone

def v : Views := fun j => if j = 0 then ⟨0,3⟩ else ⟨4,4⟩
def h : Heap := fun i => match i with | 0 => 7 | 1 => 8 | 2 => 0 | _ => 77
def initial : Arm.State := ⟨fun _ => .undef,fun _ => ⟨0,0,0,0⟩,none,h⟩

def store (reg : Arm.Gpr) (j i : Nat) :=
  Arm.step 1 v 0 ((initial.set 3 reg).set 1 (.ptr j i)) (.store 3 1)

#guard (store (.num 9) 0 0).isNone
#guard (store (.num 9) 1 4).isNone
#guard (store (.ptr 0 0) 1 0).isNone
#guard (store .undef 1 0).isNone
#guard ((store (.partialW 9) 1 2).map fun p => p.2.heap 6) == some 9
#guard ((store (.num (limit+3)) 1 2).map fun p => p.2.heap 6) == some 3

def parent := start (v 0) (v 1) 1 h
#guard (K.resume parent 3 none).isNone
#guard (K.resume parent 3 (some (.more parent))).isNone
#guard (K.resume parent 3 (some (.done ⟨limit,h⟩))).isNone

-- Use the actual quoted nested call followed by the actual continuation.
def readBack (slot : Nat) (stale : Bool) : Option Nat := do
  let .more t ← K.Client.enter Direct.client0 (fun a => some (expect a)) 0 slot
    [.read 0,.edit 1,.scalar 2] parent | none
  let .done a ← K.seq ((Direct.client1Code (fun _ => none) 0).drop 4)
    (if stale then { t with heap := h } else t) | none
  return a.status

#guard readBack 3 false == some (op 8).toNat
#guard readBack 2 false == some 4294967299
#guard readBack 3 true == some 77

-- Reversing these two pointers tries to store through the read view.
def swapped := (((initial.set S (.ptr 1 0)).set D (.ptr 0 0)).set C (.partialW 3))
#guard (Arm.run code v 64 0 swapped).isNone

-- An early store and an incorrect pending count both terminate.
def wrong (early : Bool) : Arm.Code :=
  ⟨[.narrow C C,.load X S] ++
    (if early then [.store X D] else [.mov C 0]) ++ [.ret],1,C⟩
def atStop := (((initial.set S (.ptr 0 2)).set D (.ptr 1 2)).set C (.partialW 1))
def observeStop (c : Arm.Code) :=
  (Arm.run c v 8 0 atStop).map fun a => (a.status,(a.heap 6).toNat)
#guard observeStop code == some (1,77)
#guard observeStop (wrong true) == some (1,0)
#guard observeStop (wrong false) == some (0,77)
end Resume.Controls
