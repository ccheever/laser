import SClean.Split.Safety.TwinOutside
import SClean.Split.Safety.TwinControlPath

/-!
[inferred] Ordinary scalar source loads read common bytes. Ordinary stores
write common payloads and preserve the separately relocated saved links.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — combine actual permissions and byte footprints at each source memory event.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem twin_physical (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (notTemporary : poolTemporary index = false)
    (notLoad : index ≠ 4996) (register : Fin 31) (nonlink : register.val ≠ 30) :
    source.machine.x register = other.machine.x register :=
  related.registers register ((twin_live_register index register).mpr ⟨nonlink,Or.inr notTemporary,Or.inr notLoad⟩)

theorem twin_ordinary_memory (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985)
    (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (actual : Position.source index = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (notTemporary : poolTemporary index = false) (notLoad : index ≠ 4996)
    (inputNotLink : input.val ≠ 30) (baseNotLink : base.val ≠ 30)
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine,
      AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other.machine,
      AccessAllowed other event)
    (sourceScope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
    (otherScope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 (shadowBase run)) SPromote.Context.proposal.taken
      (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other)
    (notPool : next ≠ 4995 ∧ next ≠ 4996) :
    TwinRelated run next
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Word.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other) := by
  have form := source_origin_form index bound
  rw [actual] at form
  have leftOutside := source_memory_outside run.a.frames (BitVec.ofNat 64 run.base) source load size input base offset
    inputNotLink related.sourceBase run.entry.frameNoWrap form sourceScope
  have rightOutside := source_memory_outside run.a.frames (BitVec.ofNat 64 (shadowBase run)) other load size input base offset
    inputNotLink related.otherBase run.entry.frameNoWrap form otherScope
  have address := twin_physical run index source other related notTemporary notLoad base baseNotLink
  have data := twin_physical run index source other related notTemporary notLoad input inputNotLink
  have carry := twin_full_carry index next notTemporary notLoad
  apply twin_memory_assemble run index next source other related bound load size input base offset scalar actual
  · cases load with
    | false => exact twin_store_registers run index next source other related size input base offset scalar carry
    | true =>
      have left := sourceSafe ⟨true,source.machine.x base+offset,size.bytes⟩ (by rw [SPromote.MemoryResources.accesses]; exact List.mem_cons_self)
      have right := otherSafe ⟨true,other.machine.x base+offset,size.bytes⟩ (by rw [SPromote.MemoryResources.accesses]; exact List.mem_cons_self)
      have value := twin_read_value run index source other related size base offset address left right leftOutside
      exact twin_load_registers run index next source other related size input base offset scalar value
        (fun register member _ => carry register member)
  · exact twin_memory_link run index source other related load size input base offset scalar
      (fun _ equal => inputNotLink (congrArg Fin.val equal))
  · cases load with
    | true => exact twin_links_no_stores run source other _ related.links rfl rfl
    | false =>
      exact twin_links_outside run source other _ related.links
        (memory_store_outside run.a.frames source size input base offset leftOutside)
        (memory_store_outside run.a.frames other size input base offset rightOutside)
  · cases load with
    | true => exact twin_memory_no_stores run source other _ related.memory rfl rfl
    | false => exact twin_memory_store run source other size input base offset scalar address data related.memory
  · exact sourceSafe
  · exact otherSafe
  · exact notPool

theorem twin_link_memory (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985) (load : Bool) (slot : Fin 3238)
    (member : 8*slot.val ∈ SPromote.Context.links)
    (actual : Position.source index = .memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
    (notTemporary : poolTemporary index = false) (notLoad : index ≠ 4996)
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine,
      AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) other.machine,
      AccessAllowed other event)
    (notPool : next ≠ 4995 ∧ next ≠ 4996) :
    TwinRelated run next
      (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) other) := by
  have carry := twin_full_carry index next notTemporary notLoad
  apply twin_memory_assemble run index next source other related bound load .x 30 6 (BitVec.ofNat 64 (8*slot.val)) (by decide) actual
  · intro register live
    have different : (30 : Fin 31) ≠ register := by
      intro same
      have nonlink := ((twin_live_register next register).mp live).1
      exact nonlink (congrArg Fin.val same.symm)
    rw [SPromote.MemoryResources.register source.machine load .x 30 6 register _ (by decide) (fun _ => different),
      SPromote.MemoryResources.register other.machine load .x 30 6 register _ (by decide) (fun _ => different)]
    exact related.registers register (carry register live)
  · cases load with
    | true => exact twin_saved_load run index source other related slot member sourceSafe
    | false => exact twin_memory_link run index source other related false .x 30 6 _ (by decide) (by intro impossible; contradiction)
  · cases load with
    | true => exact twin_links_no_stores run source other _ related.links rfl rfl
    | false => exact twin_links_store run source other slot related.sourceBase related.otherBase related.link related.links
  · cases load with
    | true => exact twin_memory_no_stores run source other _ related.memory rfl rfl
    | false =>
      exact SPromote.MemoryFrame.pair_frame _ source other _ _ related.memory
        (twin_link_store_frame run source slot member related.sourceBase)
        (twin_link_store_frame run other slot member related.otherBase)
  · exact sourceSafe
  · exact otherSafe
  · exact notPool

end SClean.Split.Safety
