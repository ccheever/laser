import SClean.Split.Memory.ReplayControl
import SClean.Split.Memory.ReplayFields
import SClean.Split.Memory.ReplayAssign
import SClean.Split.Memory.ReplayForm

/-!
[inferred] Sequential source replay changes only the finite source index.
-- @ref LLP 0002.003#34-producers — derive translated PCs from checked ISA steps.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem sequential_index (base : Addr) (index next : Nat) (source : Arm64.State)
    (indexBound : index < 8985) (nextBound : next < 8985)
    (pc : source.pc = base+BitVec.ofNat 64 (4*index))
    (destination : source.pc+4 = base+BitVec.ofNat 64 (4*next)) : next = index+1 := by
  rw [pc] at destination
  have relative : BitVec.ofNat 64 (4*(index+1)) = BitVec.ofNat 64 (4*next) := by
    rw [Nat.mul_add,BitVec.ofNat_add]
    bv_omega
  have numeric := congrArg BitVec.toNat relative
  simp only [BitVec.toNat_ofNat] at numeric
  rw [Nat.mod_eq_of_lt (by omega : 4*(index+1)<2^64),Nat.mod_eq_of_lt (by omega : 4*next<2^64)] at numeric
  omega

theorem sequential_target (leftBase rightBase : Addr) (index next : Nat)
    (source target : Arm64.State)
    (sourcePC : source.pc = leftBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = rightBase+BitVec.ofNat 64 (4*index))
    (instruction : Arm64.Instr) (sequential : Recipe.sequential instruction = true)
    (destination : (Arm64.exec instruction source).pc = leftBase+BitVec.ofNat 64 (4*next)) :
    (Arm64.exec instruction target).pc = rightBase+BitVec.ofNat 64 (4*next) := by
  rw [Recipe.sequential_pc instruction target sequential]
  rw [Recipe.sequential_pc instruction source sequential] at destination
  exact translated_relative leftBase rightBase index next 4 source target sourcePC targetPC destination

theorem pure_sequential (instruction : Arm64.Instr)
    (supported : SPromote.PureSound.supported instruction = true) :
    Recipe.sequential instruction = true := by
  cases instruction <;> simp_all [SPromote.PureSound.supported,Recipe.sequential]

end SClean.Split.Memory.Replay
