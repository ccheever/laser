-- @ref LLP 0049.017.010.003#share-the-edit-step-with-concrete-replay
import Replay
open ArmBlock
namespace ArmBlock.Edit.Tests
set_option maxHeartbeats 1500000
set_option maxRecDepth 4096

def memory (out : Nat := 512) : Env := ⟨0,fun _ => none,out⟩
def start : State :=
  ⟨fun i => if i = 2 then 400 else if i = 10 then 23 else 7,
   fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

-- STR W9,[X2,#4] is the first store in the Ibex3 middle-field loop.
def code : Words := [0xb9000449,0xd65f03c0]
example : Edit.Runs code (memory 512) 0 start [(404,7)] 1 start :=
  .storeAt (d:=9) (a:=2) (off:=.plus 4) (by decide +kernel) rfl rfl
    (by decide +kernel) (by decide +kernel) (by decide +kernel) .same

def done : Trace.Test := fun m _ s w =>
  decide (w = [(404,7)] ∧ m.read 404 = some 7 ∧ s.result = none)
def checkOne (out : Nat) (s : State) (test : Trace.Test := done) :=
  Trace.seek code (Trace.label 1) test 2 true (memory out) 0 s []
example : checkOne 512 start = true := by decide +kernel
example : checkOne 512 (start.set 2 404) = false := by decide +kernel
example : checkOne 404 start = false := by decide +kernel
example : checkOne 404 start (fun _ _ s w => decide (w = [] ∧ s.result = some 7)) = true :=
  by decide +kernel

-- Classification does not know slot width. A wide caller must also
-- reject an edit at the second word, including a same-value write.
example : checkOne 400 start = true := by decide +kernel
example : ¬ SlotFor 8 (memory 400) [(404,7)] := by
  intro h
  have ne := h.2.2 404 7 (by simp)
  simp [memory] at ne

def reaches (s : State) :=
  checkOne 512 s (fun _ _ _ _ => true)
example : reaches (start.set 2 402) = false := by decide +kernel
example : reaches {start with result := some 7} = false := by decide +kernel

-- STR W9, STR W10, LDR W11 at the same address. Masked replay
-- needs all of X2 but only the low words of X9 and X10.
def repeated : Words := [0xb9000449,0xb900044a,0xb940044b,0xd65f03c0]
def mask : Inputs.Mask :=
  ⟨fun i => i == 2,fun i => i == 9 || i == 10,fun _ => false,false⟩
def again (m : Inputs.Mask) (first last value : Nat) :=
  Inputs.replay repeated (Trace.label 3) (fun known e _ t w =>
    known.r 11 && decide (w = [(404,first),(404,last)] ∧ e.read 404 = some 23 ∧ t.r 11 = value))
    4 m (memory 512) 0 start []
example : again mask 7 23 23 = true := by decide +kernel
example : again mask 7 23 7 = false := by decide +kernel
example : again mask 23 7 23 = false := by decide +kernel
example : again {mask with r := fun _ => false, w := fun _ => true} 7 23 23 = false :=
  by decide +kernel
example : again {mask with w := fun i => i == 9} 7 23 23 = false := by decide +kernel
example : Inputs.reads mask (.act (.store 9 2 (.index 12 2))) = false := by decide +kernel

-- Publish to [X6] then try to edit [X2,#4] before returning.
example : Trace.seek [0xb90000c9,0xb9000449,0xd65f03c0] (Trace.label 2)
    (fun _ _ _ _ => true) 3 true (memory 512) 0 (start.set 6 512) [] = false := by decide +kernel

-- Store at 404, publish a wide result, set status zero, return.
def wide (out : Nat) :=
  Inputs.check [0xb9000449,0xf90000c9,0xd2800000,0xd65f03c0]
    ⟨fun _ => true,fun _ => true,fun _ => false,false⟩ 7 9 [(404,7)]
    (memory out) (start.set 6 out)
example : wide 512 = true := by decide +kernel
example : wide 400 = false := by decide +kernel

-- The upper word of 7*2^32+7 also equals the edited value 7.
-- Publication still needs an exclusive slot.
def sameBits (out : Nat) :=
  Inputs.check [0xb9000449,0xf90000c9,0xd2800000,0xd65f03c0]
    ⟨fun _ => true,fun _ => true,fun _ => false,false⟩ 30064771079 9 [(404,7)]
    (memory out) ((start.set 6 out).set 9 30064771079)
example : sameBits 512 = true := by decide +kernel
example : sameBits 400 = false := by decide +kernel

-- Both sides of the slot may touch another word without overlapping.
example : Inputs.reserves (memory 400) [(396,7),(408,7)] = true := by decide +kernel
example : Inputs.reserves (memory 400) [(397,7)] = false := by decide +kernel
example : Inputs.reserves (memory 404) [] = false := by decide +kernel
example : Inputs.reserves (memory 18446744073709551608) [] = true := by decide +kernel
example : Inputs.reserves (memory 18446744073709551612) [] = false := by decide +kernel
example : Inputs.reserves (memory 18446744073709551616) [] = false := by decide +kernel

-- STP W9,W10 at 400 then a post-index STR W9 repeats the first write.
def pairPost (base : Nat) (log : Laser.Portable.Writes) :=
  Inputs.replay [0x29002849,0xb8004449,0xd65f03c0] (Trace.label 2)
    (fun _ e _ t w => decide (w = log ∧ t.r 2 = base ∧ e.read 404 = some 23))
    3 ⟨fun _ => true,fun _ => true,fun _ => false,false⟩ (memory 512) 0 start []
example : pairPost 404 [(400,7),(404,23),(400,7)] = true := by decide +kernel
example : pairPost 400 [(400,7),(404,23),(400,7)] = false := by decide +kernel
example : pairPost 404 [(400,7),(404,23)] = false := by decide +kernel

-- Reserve the full slot for pair and post-index stores too. A pair
-- at 396 crosses the lower boundary, one at 404 the upper boundary.
def beforeWide (op base : Nat) (log : Laser.Portable.Writes) :=
  Inputs.check [op,0xf90000c9,0xd2800000,0xd65f03c0]
    ⟨fun _ => true,fun _ => true,fun _ => false,false⟩ 7 9 log
    (memory 400) ((start.set 6 400).set 2 base)
example : beforeWide 0x29002849 392 [(392,7),(396,23)] = true := by decide +kernel
example : beforeWide 0x29002849 396 [(396,7),(400,23)] = false := by decide +kernel
example : beforeWide 0x29002849 404 [(404,7),(408,23)] = false := by decide +kernel
example : beforeWide 0x29002849 408 [(408,7),(412,23)] = true := by decide +kernel
example : beforeWide 0xb8004449 396 [(396,7)] = true := by decide +kernel
example : beforeWide 0xb8004449 400 [(400,7)] = false := by decide +kernel
example : beforeWide 0xb8004449 404 [(404,7)] = false := by decide +kernel
example : beforeWide 0xb8004449 408 [(408,7)] = true := by decide +kernel
example : Slot (memory 400) [(404,7)] := by simp [Slot,SlotFor,memory]
example : ¬ Slot (memory 400) [(400,7)] := by simp [Slot,SlotFor,memory]

-- The final 15 words of the linked middle-field offset implementation
-- in LLP 0050.001.008. Enter at its second store with one slot left.
-- This trace never takes the back edge to the omitted byte decoder.
def exitWords : Words :=
  [0xb9001049,0x91006042,0x0b0d0129,0x7100056b,0x540000e0,0x6b01013f,
   0x54fffce3,0x4b0d012a,0xf90000ca,0x52800000,0xd65f03c0,0x6b01013f,
   0x54ffff62,0xd2c0002a,0x17fffffa]
def known : Inputs.Mask :=
  ⟨fun i => i == 2 || i == 6 || i == 9 || i == 13,
   fun i => i == 1 || i == 9 || i == 11 || i == 13,fun _ => false,false⟩
def second (len : Nat) : State :=
  ⟨fun i => [0,len,400,0,0,0,512,0,0,7,0,1,0,2][i]?.getD 0,
   fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

theorem replaySecond {t} (same : Inputs.Same known (second 9) t) :
    ∃ pc v, Edit.Runs exitWords (memory 512) 0 t [(416,7)] pc v ∧
    Wide.End exitWords (Edit.replay (memory 512) [(416,7)]) pc v 7
      (fun y => decide (X (y.r 10) = 7) = true) :=
  Inputs.execute same (by decide +kernel)

example : Inputs.check exitWords known 4294967296 10 [(416,7)] (memory 512) (second 10) = true :=
  by decide +kernel
example : Inputs.check exitWords known 7 10 [(412,7)] (memory 512) (second 9) = false :=
  by decide +kernel
end ArmBlock.Edit.Tests
