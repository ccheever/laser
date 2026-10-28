import SPromote.Boundary
import SPromote.IndirectMemory

/-!
[inferred] Unchanged indirect accesses must see either equal data bytes or a
retained borrowed word. The public case excludes differing code bytes as well
as promoted private cells; canonical pool bytes remain in the data domain.
-- @ref LLP 0002.003#118-s4-the-route — state the exact memory-scope premise needed by executable promotion.
-/
namespace SPromote.AccessClass
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def Classified (frame code : Addr) (taken : List Nat) (event : Lower.Access) : Prop :=
  (∀ byte, byte < event.bytes → Boundary.DataByte frame code (event.addr+BitVec.ofNat 64 byte)) ∨
    (event.bytes = 8 ∧ ∃ offset ∈ taken, event.addr = frame+BitVec.ofNat 64 offset)

def Primitive (frame code : Addr) (taken : List Nat) (instruction : Arm64.Instr)
    (state : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory _ _ _ 6 (.offset _) => True
  | _ => ∀ event ∈ Lower.accesses instruction state.machine, Classified frame code taken event

def Path (frame code : Addr) (taken : List Nat) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::tail,state => Primitive frame code taken instruction state ∧
      Path frame code taken tail (Word.exec instruction state)

theorem append (frame code : Addr) (taken : List Nat) (left right : List Arm64.Instr)
    (state : FragmentV1Machine.State) :
    Path frame code taken (left++right) state ↔
      Path frame code taken left state ∧ Path frame code taken right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [Path,Word.execute]
  | cons instruction tail ih => simp [Path,Word.execute,ih,and_assoc]

theorem data_outside (frame code address : Addr) (bytes : Nat)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (data : ∀ byte, byte < bytes → Boundary.DataByte frame code (address+BitVec.ofNat 64 byte)) :
    MemoryMachine.OutsideArena frame 3238 address bytes := by
  intro offset bound byte byteBound same
  have outside := (data byte byteBound).1
  apply outside
  rw [←same,PrivateMemory.byte_toNat frame offset 25904 nowrap bound]
  omega

theorem read_data (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (related : Boundary.Related frame code host context index source target)
    (address : Addr) (bytes : Nat)
    (data : ∀ byte, byte < bytes → Boundary.DataByte frame code (address+BitVec.ofNat 64 byte)) :
    source.machine.mem.readLE address bytes = target.machine.mem.readLE address bytes := by
  apply Lower.readLE_congr
  intro byte bound
  exact related.memory _ (data byte bound)

theorem initialized_data (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (related : Boundary.Related frame code host context index source target)
    (address : Addr) (bytes : Nat)
    (data : ∀ byte, byte < bytes → Boundary.DataByte frame code (address+BitVec.ofNat 64 byte))
    (initialized : ∀ byte, byte < bytes → source.initialized (address+BitVec.ofNat 64 byte) = true) :
    ∀ byte, byte < bytes → target.initialized (address+BitVec.ofNat 64 byte) = true := by
  intro byte bound
  rw [←related.initialized _ (data byte bound)]
  exact initialized byte bound

#print axioms data_outside
#print axioms read_data
end SPromote.AccessClass
