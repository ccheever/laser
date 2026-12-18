-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import LinkedWalk
open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine

-- Byte one and the adjacent table byte have identical bits. A code
-- read of byte one is still outside the live view of length one.
def ones : Env := ⟨0,fun _ => some 0x01010101,4096⟩
example : atByte ones 0 = atByte ones 1 ∧
    permits ⟨0,1⟩ ⟨1,256⟩ 4 1 ∧ ¬ permits ⟨0,1⟩ ⟨1,256⟩ 0 1 := by
  simp [atByte,ones,permits]

-- Deliberately invalid alias. One edit changes the second byte.
-- The model cannot grant the source snapshot premise here.
def overlap : Views := fun i => if i = 0 then ⟨0,4⟩ else if i = 1 then ⟨0,4⟩ else ⟨8,256⟩
def shared : Heap := fun i => if i = 0 then word 0x01010101 else word 0x100
def before : Env := ⟨0,fun p => some (shared (p/4)).toNat,4096⟩
def after := ArmBlock.Edit.replay before [(0,0)]

example : ¬ separate (overlap 0) (overlap 1) := by unfold separate; decide
example : atByte before 0 = some 1 ∧ atByte before 9 = some 1 ∧
    atByte after 1 = some 0 ∧ atByte after 8 = some 0 := by decide +kernel
example : (Authored.closed0 (projected shared) overlap shared).map
    (fun r => (r.values,r.events.length)) = some ([3],4) := by decide +kernel

example : Authored.name0 = ascii "walk.walk" ∧
    Authored.modes0 = [.bytes,.words,.bytes] ∧ Authored.shape0 = Quoted.shape1 :=
  ⟨rfl,rfl,rfl⟩
end PCs.Machine
