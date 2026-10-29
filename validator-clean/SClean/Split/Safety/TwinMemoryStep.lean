import SClean.Split.Safety.TwinControl
import SClean.Split.Safety.TwinPool
import SClean.ReservedRows

/-!
[inferred] Paired scalar memory rules expose the actual read value and byte
frames separately. Their premises are discharged from the two safe source
paths, rather than from any assumed safety of the cleaned path.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use real scalar accesses in the relocation argument.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem twin_memory_assemble (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985)
    (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q)
    (actual : Position.source index = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (registers : ∀ register : Fin 31, register.val ∈ twinLive next →
      (Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine).x register =
      (Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other.machine).x register)
    (link : twinWord run
      ((Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine).x 30)
      ((Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other.machine).x 30))
    (links : twinLinkWords run
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other))
    (memory : MachineMemory.EqualOn (twinDomain run)
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other))
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine,
      AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other.machine,
      AccessAllowed other event)
    (notPool : next ≠ 4995 ∧ next ≠ 4996) :
    TwinRelated run next
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other) := by
  have left := ReservedRows.source index bound source.machine
  have right := ReservedRows.source index bound other.machine
  rw [actual] at left right
  have leftFrame := SPromote.MemoryResources.frame source.machine load size input base offset scalar
  have rightFrame := SPromote.MemoryResources.frame other.machine load size input base offset scalar
  refine ⟨related.sourceEntry,related.otherEntry,left.2.1.trans related.sourceBase,right.2.1.trans related.otherBase,
    registers,?_,left.1.trans (related.stack.trans right.1.symm),link,links,memory,
    twin_pool_step run index source other _ related sourceSafe otherSafe,?_,?_⟩
  · change (Arm64.exec _ source.machine).flags = (Arm64.exec _ other.machine).flags
    rw [leftFrame.2.2,rightFrame.2.2]
    exact related.flags
  · intro same
    exact False.elim (notPool.1 same)
  · intro same
    exact False.elim (notPool.2 same)

theorem twin_load_registers (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q)
    (value : LoadInterpretation.value source.machine size base offset = LoadInterpretation.value other.machine size base offset)
    (carry : ∀ register : Fin 31, register.val ∈ twinLive next → register ≠ input → register.val ∈ twinLive index) :
    ∀ register : Fin 31, register.val ∈ twinLive next →
      (Arm64.exec (.memory true size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine).x register =
      (Arm64.exec (.memory true size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other.machine).x register := by
  intro register member
  by_cases same : register = input
  · subst register
    rw [Recipe.load_offset _ _ _ _ _ scalar,Recipe.load_offset _ _ _ _ _ scalar,
      Recipe.write_reg_same,Recipe.write_reg_same]
    exact value
  · rw [SPromote.MemoryResources.register source.machine true size input base register offset scalar (fun _ => Ne.symm same),
      SPromote.MemoryResources.register other.machine true size input base register offset scalar (fun _ => Ne.symm same)]
    exact related.registers register (carry register member same)

theorem twin_memory_link (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nonlink : load = true → input ≠ 30) :
    twinWord run
      ((Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine).x 30)
      ((Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other.machine).x 30) := by
  rw [SPromote.MemoryResources.register source.machine load size input base 30 offset scalar nonlink,
    SPromote.MemoryResources.register other.machine load size input base 30 offset scalar nonlink]
  exact related.link

theorem twin_store_registers (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q)
    (carry : ∀ register : Fin 31, register.val ∈ twinLive next → register.val ∈ twinLive index) :
    ∀ register : Fin 31, register.val ∈ twinLive next →
      (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine).x register =
      (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other.machine).x register := by
  intro register member
  rw [Recipe.store_offset _ _ _ _ _ scalar,Recipe.store_offset _ _ _ _ _ scalar]
  exact related.registers register (carry register member)

theorem twin_saved_load (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (slot : Fin 3238)
    (member : 8*slot.val ∈ SPromote.Context.links)
    (safe : ∀ event ∈ Lower.accesses (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine,
      AccessAllowed source event) :
    twinWord run
      ((Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine).x 30)
      ((Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) other.machine).x 30) := by
  have allowed := safe ⟨true,source.machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩ (by
    simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
  obtain ⟨_,_,_,_,_,_,initialized⟩ := allowed
  change ∀ byte, byte < 8 → source.initialized
    (source.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true at initialized
  have first : source.initialized (run.a.frames+BitVec.ofNat 64 (8*slot.val)) = true := by
    have byte := initialized 0 (by omega)
    simpa [related.sourceBase] using byte
  rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
    Recipe.load_offset _ _ _ _ _ (by decide),Recipe.load_offset _ _ _ _ _ (by decide),
    Recipe.write_reg_same,Recipe.write_reg_same]
  simp only [Arm64.Size.bytes,BitVec.setWidth_eq,related.sourceBase,related.otherBase]
  exact related.links (8*slot.val) member first

end SClean.Split.Safety
