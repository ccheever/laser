import STune.Split.Memory.State
import STune.ScalarSound

/-!
[inferred] Address and payload equality preserve real memory and initialized
bytes even when the chosen target uses different registers or an indexed
address. These rules do not identify fresh symbolic load names by themselves.
-- @ref LLP 0002.003#34-producers — interpret the checked store schedule in actual machine states.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def plain : Address → Prop
  | .offset _ | .reg .. => True
  | _ => False

theorem address_plain (state : Arm64.State) (base : Reg) (mode : Address) (modePlain : plain mode) :
    (Arm64.address state base mode).2 = none := by
  cases mode <;> first | rfl | contradiction

theorem memory_store (state : Arm64.State) (size : Size) (input base : Reg) (mode : Address)
    (scalar : size ≠ .q) (modePlain : plain mode) :
    (Arm64.exec (.memory false size input base mode) state).mem =
      state.mem.writeLE (Arm64.address state base mode).1 size.bytes
        (((state.readX input).setWidth 128).setWidth (8*size.bytes)) := by
  have notVector : (size == Size.q) = false := by cases size <;> first | rfl | contradiction
  simp only [Lower.exec_memory,Arm64.execMemory,Bool.false_eq_true,↓reduceIte,
    notVector,address_plain state base mode modePlain,Arm64.writeback]

theorem stores_scalar (state : Arm64.State) (size : Size) (input base : Reg) (mode : Address) :
    Arm64.Conformance.stores (.memory false size input base mode) state =
      [((Arm64.address state base mode).1,size.bytes)] := rfl

theorem common_store (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (size : Size) (leftInput leftBase rightInput rightBase : Reg) (leftMode rightMode : Address)
    (scalar : size ≠ .q) (leftPlain : plain leftMode) (rightPlain : plain rightMode)
    (address : (Arm64.address source.machine leftBase leftMode).1 =
      (Arm64.address target.machine rightBase rightMode).1)
    (payload : source.machine.readX leftInput = target.machine.readX rightInput)
    (equal : EqualOn domain source target) :
    EqualOn domain
      (Word.exec (.memory false size leftInput leftBase leftMode) source)
      (Word.exec (.memory false size rightInput rightBase rightMode) target) := by
  intro byte member
  constructor
  · change (Arm64.exec (.memory false size leftInput leftBase leftMode) source.machine).mem byte =
      (Arm64.exec (.memory false size rightInput rightBase rightMode) target.machine).mem byte
    rw [memory_store source.machine size leftInput leftBase leftMode scalar leftPlain,
      memory_store target.machine size rightInput rightBase rightMode scalar rightPlain,address,payload]
    exact SPromote.PrivateMemory.common_store domain source.machine.mem target.machine.mem
      (fun address inside => (equal address inside).1) _ _ _ byte member
  · have sameStores : Arm64.Conformance.stores (.memory false size leftInput leftBase leftMode) source.machine =
        Arm64.Conformance.stores (.memory false size rightInput rightBase rightMode) target.machine := by
      rw [stores_scalar,stores_scalar,address]
    simp only [Word.exec,(equal byte member).2,
      SPromote.MemoryFrame.written_equal _ _ _ _ sameStores byte]

theorem load_frame (state : FragmentV1Machine.State) (size : Size) (input base : Reg) (mode : Address)
    (_modePlain : plain mode) (address : Addr) :
    (Word.exec (.memory true size input base mode) state).machine.mem address = state.machine.mem address ∧
      (Word.exec (.memory true size input base mode) state).initialized address = state.initialized address := by
  exact SPromote.MemoryFrame.no_stores (fun _ => True) _ state rfl address trivial

theorem actual_read (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (equal : EqualOn domain source target) (left right : Addr) (bytes : Nat) (same : left = right)
    (inside : ∀ i, i < bytes → domain (left+BitVec.ofNat 64 i)) :
    source.machine.mem.readLE left bytes = target.machine.mem.readLE right bytes := by
  rw [←same]
  apply Lower.readLE_congr
  intro i bound
  exact (equal _ (inside i bound)).1

theorem initialized_read (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (equal : EqualOn domain source target) (left right : Addr) (bytes : Nat) (same : left = right)
    (inside : ∀ i, i < bytes → domain (left+BitVec.ofNat 64 i))
    (initialized : ∀ i, i < bytes → source.initialized (left+BitVec.ofNat 64 i) = true) :
    ∀ i, i < bytes → target.initialized (right+BitVec.ofNat 64 i) = true := by
  intro i bound
  rw [←same,←(equal _ (inside i bound)).2]
  exact initialized i bound

#print axioms common_store
#print axioms actual_read
end STune.Split.Memory

namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

-- @ref LLP 0002.003#34-producers — plain scalar stores change only memory and PC.
theorem store_state (state : Arm64.State) (size : Size) (input base : Reg) (mode : Address)
    (scalar : size ≠ .q) (modePlain : plain mode) :
    Arm64.exec (.memory false size input base mode) state =
      {state with
        pc := state.pc+4
        mem := state.mem.writeLE (Arm64.address state base mode).1 size.bytes
          (((state.readX input).setWidth 128).setWidth (8*size.bytes))} := by
  have notVector : (size == Size.q) = false := by cases size <;> first | rfl | contradiction
  simp only [Lower.exec_memory,Arm64.execMemory,Bool.false_eq_true,↓reduceIte,
    notVector,address_plain state base mode modePlain,Arm64.writeback]

end STune.Split.Memory
