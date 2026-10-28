import SClean.Split.Memory.Invariant
import SClean.JointValues
import SClean.UnknownDemand

/-!+[inferred] The byte induction has two store cases: arbitrary private payloads
stay outside the visible domain; retained ordinary stores use equal operands.
No equality of dead private words is required by either case.
-- @ref LLP 0002.003#34-producers — interpret the actual stores and their initialization ghosts.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem private_frame (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (source : FragmentV1Machine.State)
    (operation : SPromote.CopyMachine.Copy 3238) (frameBase : source.machine.x 6 = a.frames)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) :
    ∀ address, Visible a address →
      (Word.exec operation.instruction source).machine.mem address = source.machine.mem address ∧
      (Word.exec operation.instruction source).initialized address = source.initialized address := by
  apply SPromote.MemoryFrame.exec_frame
  intro address visible base bytes stores byte bound
  cases operation with
  | store input slot =>
    simp only [SPromote.CopyMachine.Copy.instruction,Arm64.Conformance.stores,List.mem_singleton,
      Arm64.address,Arm64.Size.bytes,Prod.mk.injEq] at stores
    rcases stores with ⟨rfl,rfl⟩
    change address ≠ source.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte
    rw [frameBase]
    intro same
    have outside := visible_outside_frame a memory contract address visible
    apply outside
    rw [same,BitVec.add_assoc,←BitVec.ofNat_add,
      SPromote.PrivateMemory.byte_toNat a.frames (8*slot.val+byte) 25904 nowrap
        (by have := slot.isLt; omega)]
    have := slot.isLt
    omega
  | load destination slot =>
    simp [SPromote.CopyMachine.Copy.instruction,Arm64.Conformance.stores] at stores
  | move destination input =>
    simp [SPromote.CopyMachine.Copy.instruction,Recipe.move,Arm64.Conformance.stores] at stores

theorem common_store (a : EntryInput) (source target : FragmentV1Machine.State)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (address : source.machine.x base = target.machine.x base)
    (value : source.machine.x input = target.machine.x input)
    (related : EqualOn (Visible a) source target) :
    EqualOn (Visible a)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target) :=
  SPromote.MemoryFrame.common_store (Visible a) source target size input base offset scalar
    address value related

theorem demanded_store (a : EntryInput) (source target : FragmentV1Machine.State)
    (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair)
    (environment : Interpretation.Environment)
    (related : JointRows.Related sourceRow.live targetRow.live values environment a.frames
      source.machine target.machine)
    (memory : EqualOn (Visible a) source target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow
      (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow
      (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (address : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (value : Symbolic.same (values.source input.val) (values.target input.val) = true) :
    EqualOn (Visible a)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target) := by
  have left := UnknownDemand.store sourceRow size input base offset nonframe ordinary sourceEffects
  have right := UnknownDemand.store targetRow size input base offset nonframe ordinary targetEffects
  exact common_store a source target size input base offset scalar
    (JointValues.register _ _ values environment a.frames source.machine target.machine related
      base left.1 right.1 address)
    (JointValues.register _ _ values environment a.frames source.machine target.machine related
      input left.2.1 right.2.1 value) memory

#print axioms private_frame
#print axioms demanded_store
end SClean.Split.Memory
