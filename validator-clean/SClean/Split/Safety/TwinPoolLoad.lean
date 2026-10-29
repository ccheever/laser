import SClean.Split.Safety.TwinMemoryStep
import SClean.Split.Safety.TwinPoolIndex

/-!
[inferred] The actual guarded byte index selects equal bytes from the two
readonly source pools. No address-shape Boolean supplies the bound.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret the bounded relocated pool access.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem twin_pool_load_value (run : Run) (source other : FragmentV1Machine.State)
    (related : TwinRelated run 4996 source other) (bound : (source.machine.x 9).toNat < 309) :
    LoadInterpretation.value source.machine .b 0 0 = LoadInterpretation.value other.machine .b 0 0 := by
  have addresses := related.poolAddress rfl
  have index := related.registers 9 (by decide)
  unfold LoadInterpretation.value
  apply congrArg (BitVec.setWidth 64)
  rw [show source.machine.x 0+(0 : Addr) = source.machine.x 0 by bv_decide,
    show other.machine.x 0+(0 : Addr) = other.machine.x 0 by bv_decide]
  change source.machine.mem.readLE (source.machine.x 0) 1 = other.machine.mem.readLE (other.machine.x 0) 1
  simp only [Mem.readLE,addresses.1,addresses.2,←index]
  have equal := related.pool (source.machine.x 9).toNat bound
  rw [BitVec.ofNat_toNat,BitVec.setWidth_eq] at equal
  rw [equal]

theorem twin_pool_load (run : Run) (source other : FragmentV1Machine.State)
    (related : TwinRelated run 4996 source other) (bound : (source.machine.x 9).toNat < 309)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source 4996) source.machine, AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses (Position.source 4996) other.machine, AccessAllowed other event) :
    TwinRelated run 4997 (Word.exec (Position.source 4996) source) (Word.exec (Position.source 4996) other) := by
  have actual : Position.source 4996 = .memory true .b (Recipe.reg 0) (Recipe.reg 0) (.offset 0) := by decide +kernel
  rw [actual] at sourceSafe otherSafe ⊢
  apply twin_memory_assemble run 4996 4997 source other related (by decide) true .b 0 0 0 (by decide) actual
  · apply twin_load_registers run 4996 4997 source other related .b 0 0 0 (by decide)
      (twin_pool_load_value run source other related bound)
    intro register member different
    have constraints := (twin_live_register 4997 register).mp member
    exact (twin_live_register 4996 register).mpr
      ⟨constraints.1,constraints.2.1,Or.inl (by intro equal; exact different (Fin.ext equal))⟩
  · exact twin_memory_link run 4996 source other related true .b 0 0 0 (by decide) (by decide)
  · exact twin_links_no_stores run source other _ related.links rfl rfl
  · exact twin_memory_no_stores run source other _ related.memory rfl rfl
  · exact sourceSafe
  · exact otherSafe
  · exact ⟨by decide,by decide⟩

end SClean.Split.Safety
