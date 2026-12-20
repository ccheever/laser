-- @ref LLP 0049.017.014#chunk-contracts
import Exchange
import Delivery

namespace UltraTrial
open Exchange Pause
set_option maxRecDepth 12000
set_option maxHeartbeats 1800000

-- Refer to the image used by the P theorem, never a transcribed block.
abbrev a := BuildBridge.images.validator

theorem original : Checked a := by
  constructor
  · intro s d
    unfold target
    rw [apply_ite (fun pc => some (Point.mk pc _ _))]
    rfl
  · intro z;rfl
  · intro s d
    unfold whereTo
    rw [apply_ite (fun pc => some (Point.mk pc _ _))]
    rfl
  · intro z;rfl

theorem changed : Checked (reordered a) := by
  constructor
  · intro s d
    rw [swapK]
    unfold target
    rw [apply_ite (fun pc => some (Point.mk pc _ _))]
    rfl
  · intro z
    rw [swapO]
    rfl
  · intro s d
    unfold whereTo
    rw [apply_ite (fun pc => some (Point.mk pc _ _))]
    rfl
  · exact original.test

#guard words a != words (reordered a)
#guard stale a

private def data : Mixed.Data := ⟨⟨fun _ => 7,[]⟩,Mixed.bank (fun _ => 3)⟩

-- The increment wraps to zero and the comparison ignores high bits.
def wraps (b : Rows.Image) :=
  let s : Route.State := {r:=fun i =>
    if i == 13 then 0x100000000 else if i == 14 then 0 else 0xffffffffffffffff}
  let z := project s (fun _ => 9)
  match pause b s data, Arm.Isa.run (b.pc 70) (words b) z with
  | some p, some (pc,t) =>
    pc == b.pc 30 && p.pc == pc &&
    [(12,0),(11,127),(14,2^64-128),(15,511)].all fun (j,w) =>
      t.r j == w && (p.s.r j).toNat == w
  | _,_ => false

-- Consume the updated counter. Exactly 256 keys fit, 255 do not.
def boundary (b : Rows.Image) (n dest : Nat) :=
  let s : Route.State := {r:=fun i =>
    if i == 13 then 2 else if i == 2 then BitVec.ofNat 64 n else 0}
  let pc := b.pc dest
  let left := Route.execute (Walking.code b)
    (before Mixed.policy [b.pc 2,b.pc 30,b.pc 80]) 11 (b.pc 70) s data
  let right := (Arm.Isa.run (b.pc 70) (words b) (project s (fun _ => 9))).bind
    fun (j,z) => Arm.Isa.run j (table b j) z
  left.map Point.pc == some pc && right.map Prod.fst == some pc

-- Read the modeled P result and bin one on the 257-key example.
def attempt (b : Rows.Image) : Option (Nat × Nat) :=
  let p := {BuildBridge.images with validator := b}
  let v := Network.body b (Paths.lanes 17) 1900
  let f := Submit.bindCall p v
  match Submit.invoke Delivery.a f 0 Submit.Example.long Submit.Example.sample 17 with
  | some (.done u _ l) => some ((u 0).toNat,(l.mem (Paths.ptr 258)).toNat)
  | _ => none

#guard wraps a && wraps (reordered a)
#guard boundary a 255 2 && boundary a 256 80
#guard boundary (turn a 76 77) 255 80
#guard boundary (Returned.Test.replace a 79 0x54fff662) 256 2
#guard attempt a == some (0,256) && attempt (reordered a) == some (0,256)
#guard attempt (turn a 70 74) == some (1,1)


-- The next address calculation and Q pair are beyond this Ultra ISA.
theorem limit (s : Arm.S) :
    Arm.Isa.run (a.pc 80) ((a.words.drop 80).take 1) s = none ∧
    Arm.Isa.run (a.pc 81) ((a.words.drop 81).take 1) s = none := by
  exact ⟨rfl,rfl⟩

theorem installed : Checked a ∧ Claim a := ⟨original,propagate original⟩
theorem revised : Checked (reordered a) ∧ Claim (reordered a) :=
  ⟨changed,propagate changed⟩

#print axioms installed
#print axioms revised
#print axioms limit

end UltraTrial
