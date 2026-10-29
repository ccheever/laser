import SClean.JointInterpretation

/-!
[inferred] The finite snapshot includes every scalar, every direct private
operand on both sides, and every demanded boundary/intermediate name. These
inclusions are proved from the table construction, not producer assertions.
-- @ref LLP 0002.003#34-producers — justify reification's finite interpretation domain.
-/
namespace SClean.TableDomain
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

theorem scalar (block : BlockData.Block) (q : Nat) (valid : q < 31 ∨ q = 32 ∨ q = 33) : q ∈ Tables.keys block := by
  have bound : q < 34 := by omega
  simp [Tables.keys,bound]

theorem live (block : BlockData.Block) (q : Nat) (member : q ∈ block.live) : q ∈ Tables.keys block := by simp [Tables.keys,member]
theorem out (block : BlockData.Block) (q : Nat) (member : q ∈ block.out) : q ∈ Tables.keys block := by simp [Tables.keys,member]

theorem after (block : BlockData.Block) (after : List Nat) (present : after ∈ block.afters) (q : Nat) (member : q ∈ after) :
    q ∈ Tables.keys block := by
  have flattened : q ∈ block.afters.toList.flatten := List.mem_flatten.mpr ⟨after,by simpa using present,member⟩
  simp [Tables.keys,flattened]

theorem source (block : BlockData.Block) (load : Bool) (rt : Reg) (offset : Addr)
    (member : (.memory load .x rt 6 (.offset offset)) ∈ block.source) : 100000+offset.toNat ∈ Tables.keys block := by
  have names : 100000+offset.toNat ∈ block.source.toList.flatMap Tables.privateNames := by
    exact List.mem_flatMap.mpr ⟨_,by simpa using member,by simp [Tables.privateNames]⟩
  simp [Tables.keys,names]

theorem target (block : BlockData.Block) (load : Bool) (rt : Reg) (offset : Addr)
    (member : some (.memory load .x rt 6 (.offset offset)) ∈ block.target) : 100000+offset.toNat ∈ Tables.keys block := by
  have names : 100000+offset.toNat ∈ block.target.toList.flatMap (fun instruction => instruction.toList.flatMap Tables.privateNames) := by
    exact List.mem_flatMap.mpr ⟨_,by simpa using member,by simp [Tables.privateNames]⟩
  simp [Tables.keys,names]

theorem source_closed (block : BlockData.Block) (instruction : Instr) (member : instruction ∈ block.source) :
    OrdinaryInterpretation.Closed (fun q => q ∈ Tables.keys block) instruction := by
  refine ⟨scalar block,?_⟩
  intro load rt offset equal
  exact source block load rt offset (equal ▸ member)

theorem target_closed (block : BlockData.Block) (instruction : Instr) (member : some instruction ∈ block.target) :
    OrdinaryInterpretation.Closed (fun q => q ∈ Tables.keys block) instruction := by
  refine ⟨scalar block,?_⟩
  intro load rt offset equal
  exact target block load rt offset (equal ▸ member)

#print axioms scalar
#print axioms source_closed
#print axioms target_closed
end SClean.TableDomain
