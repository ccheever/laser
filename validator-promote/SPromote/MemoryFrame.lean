import SPromote.PublicDomain
import SPromote.CopySafety

/-!
[inferred] Data-byte equality is independent of dead private values and saved
code-pointer representations. Private stores and added transfers preserve it;
identical public stores preserve it even when they update visible bytes.
-- @ref LLP 0002.003#118-s4-the-route — preserve public memory and its initialization through executable rewrites.
-/
namespace SPromote.MemoryFrame
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def EqualOn (domain : Addr → Prop) (source target : FragmentV1Machine.State) : Prop :=
  ∀ address, domain address → source.machine.mem address = target.machine.mem address ∧
    source.initialized address = target.initialized address

theorem exec_frame (domain : Addr → Prop) (instruction : Arm64.Instr) (state : FragmentV1Machine.State)
    (outside : ∀ address, domain address → ∀ base bytes,
      (base,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      ∀ byte, byte < bytes → address ≠ base+BitVec.ofNat 64 byte) :
    ∀ address, domain address →
      (Word.exec instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec instruction state).initialized address = state.initialized address := by
  intro address member
  refine ⟨Arm64.Conformance.exec_frame instruction state.machine address (outside address member),?_⟩
  apply exec_initialized_outside instruction state address
  exact outside address member

theorem pair_frame (domain : Addr → Prop) (source target nextSource nextTarget : FragmentV1Machine.State)
    (related : EqualOn domain source target)
    (left : ∀ address, domain address → nextSource.machine.mem address = source.machine.mem address ∧
      nextSource.initialized address = source.initialized address)
    (right : ∀ address, domain address → nextTarget.machine.mem address = target.machine.mem address ∧
      nextTarget.initialized address = target.initialized address) : EqualOn domain nextSource nextTarget := by
  intro address member
  exact ⟨(left address member).1.trans ((related address member).1.trans (right address member).1.symm),
    (left address member).2.trans ((related address member).2.trans (right address member).2.symm)⟩

theorem slot_outside (frame code : Addr) (words : Nat) (nowrap : frame.toNat+8*words ≤ 2^64)
    (extent : 8*words ≤ 25904) (slot : Fin words) (address : Addr)
    (publicByte : Boundary.DataByte frame code address) (byte : Nat) (bound : byte < 8) :
    address ≠ (frame+BitVec.ofNat 64 (8*slot.val))+BitVec.ofNat 64 byte := by
  intro same
  apply publicByte.1
  rw [same,BitVec.add_assoc,←BitVec.ofNat_add,
    PrivateMemory.byte_toNat frame (8*slot.val+byte) (8*words) nowrap (by have := slot.isLt; omega)]
  omega

theorem copy_frame (frame code : Addr) (state : FragmentV1Machine.State)
    (operation : CopyMachine.Copy 3238) (frameBase : state.machine.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64) :
    ∀ address, Boundary.DataByte frame code address →
      (Word.exec operation.instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec operation.instruction state).initialized address = state.initialized address := by
  apply exec_frame
  intro address member base bytes stores byte bound
  cases operation with
  | store input slot =>
    simp only [CopyMachine.Copy.instruction,Arm64.Conformance.stores,List.mem_singleton,
      Arm64.address,Recipe.read_reg,Arm64.Size.bytes,Prod.mk.injEq] at stores
    rcases stores with ⟨rfl,rfl⟩
    change address ≠ state.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte
    rw [frameBase]
    exact slot_outside frame code 3238 nowrap (by decide) slot address member byte bound
  | load destination slot => simp [CopyMachine.Copy.instruction,Arm64.Conformance.stores] at stores
  | move destination input => simp [CopyMachine.Copy.instruction,Recipe.move,Arm64.Conformance.stores] at stores

theorem copies_frame (frame code : Addr) (state : FragmentV1Machine.State)
    (operations : List (CopyMachine.Copy 3238))
    (frameBase : state.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (baseSafe : ∀ operation ∈ operations, operation.baseSafe) :
    ∀ address, Boundary.DataByte frame code address →
      (Word.execute (operations.map CopyMachine.Copy.instruction) state).machine.mem address = state.machine.mem address ∧
      (Word.execute (operations.map CopyMachine.Copy.instruction) state).initialized address = state.initialized address := by
  induction operations generalizing state with
  | nil => intro address member; exact ⟨rfl,rfl⟩
  | cons head tail ih =>
    intro address member
    have first := copy_frame frame code state head frameBase nowrap address member
    have later := ih (Word.exec head.instruction state)
      ((CopyMachine.copy_base state.machine head (baseSafe head (by simp))).trans frameBase)
      (fun operation member => baseSafe operation (by simp [member])) address member
    exact ⟨later.1.trans first.1,later.2.trans first.2⟩

theorem no_stores (domain : Addr → Prop) (instruction : Arm64.Instr) (state : FragmentV1Machine.State)
    (empty : Arm64.Conformance.stores instruction state.machine = []) :
    ∀ address, domain address →
      (Word.exec instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec instruction state).initialized address = state.initialized address := by
  apply exec_frame
  intro address member base bytes stores
  rw [empty] at stores
  contradiction

theorem written_equal (source target : Arm64.State) (left right : Arm64.Instr)
    (same : Arm64.Conformance.stores left source = Arm64.Conformance.stores right target)
    (address : Addr) : FragmentV1Machine.written left source address = FragmentV1Machine.written right target address := by
  apply Bool.eq_iff_iff.mpr
  simp only [written_iff,same]

theorem common_store (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (size : Arm64.Size) (input addressBase : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (address : source.machine.x addressBase = target.machine.x addressBase)
    (value : source.machine.x input = target.machine.x input)
    (related : EqualOn domain source target) :
    EqualOn domain
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) source)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) target) := by
  intro byte member
  constructor
  · change (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) source.machine).mem byte =
      (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) target.machine).mem byte
    rw [Recipe.store_offset source.machine size input addressBase offset scalar,
      Recipe.store_offset target.machine size input addressBase offset scalar]
    simp only [address,value]
    exact PrivateMemory.common_store domain source.machine.mem target.machine.mem
      (fun byte member => (related byte member).1) _ _ _ byte member
  · have stores : Arm64.Conformance.stores
        (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) source.machine =
        Arm64.Conformance.stores
        (.memory false size (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) target.machine := by
      simp only [Arm64.Conformance.stores,Arm64.address,Recipe.read_reg,address]
    simp only [Word.exec,(related byte member).2,written_equal _ _ _ _ stores byte]

#print axioms common_store
#print axioms copy_frame
#print axioms copies_frame
end SPromote.MemoryFrame
