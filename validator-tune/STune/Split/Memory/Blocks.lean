import STune.Split.Memory.Checked

-- @ref LLP 0002.003#34-producers — extract block bounds, internal steps and successor blocks from checked recipes.
namespace STune.Split.Memory.Blocks
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem shape (number : Nat) (bound : number < 964) (block : Block)
    (found : proposal.blocks[number]? = some block) :
    block.start < block.stop ∧ block.stop ≤ 6027 ∧
    (∀ offset, offset < block.stop-block.start-1 → Checker.internal (source (block.start+offset)) = true) := by
  have checked := (ValueSound.checked number bound).1
  unfold Checker.block at checked
  rw [found] at checked
  dsimp only at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  refine ⟨checked.1.1.1.1.1,checked.1.1.1.1.2,?_⟩
  intro offset inside
  exact List.all_eq_true.mp checked.1.2 offset (List.mem_range.mpr inside)

theorem successor (block : Block) (values : ScalarReplay.Pair)
    (checked : ScalarReplay.output block values = true) (next : Nat)
    (member : next ∈ (ScalarReplay.site (block.stop-1)).next) :
    ∃ candidate number, number < 964 ∧ proposal.blocks[number]? = some candidate ∧ candidate.start = next ∧
      proposal.blocks.find? (fun other => other.start == next) = some candidate := by
  have all := List.all_eq_true.mp checked next member
  cases found : proposal.blocks.find? (fun other => other.start == next) with
  | none => simp only [found,Bool.and_false,Bool.false_eq_true] at all
  | some candidate =>
    have hit : (candidate.start == next) = true := Array.find?_some (p := fun other : Block => other.start == next) (a := candidate) found
    have start : candidate.start = next := beq_iff_eq.mp hit
    have present := Array.mem_of_find?_eq_some found
    obtain ⟨number,foundAt⟩ := Array.mem_iff_getElem?.mp present
    have bound : number < proposal.blocks.size := by
      by_cases inside : number < proposal.blocks.size
      · exact inside
      · rw [Array.getElem?_eq_none (by omega)] at foundAt
        contradiction
    rw [ValueSound.block_count] at bound
    exact ⟨candidate,number,bound,foundAt,start,rfl⟩

def root : Block := proposal.blocks[0]?.getD default

theorem root_found : proposal.blocks[0]? = some root := by
  have inside : 0 < proposal.blocks.size := by rw [ValueSound.block_count]; decide
  unfold root
  rw [Array.getElem?_eq_getElem inside]
  rfl

theorem root_fields : root.start = 0 ∧ root.claims = [] ∧ root.flagsEqual = true := by decide +kernel

end STune.Split.Memory.Blocks
