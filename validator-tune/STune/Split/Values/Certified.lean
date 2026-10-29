import STune.Split.Values.Certificates
import STune.Split.Values.Prefixes
import STune.Split.Values.BlockShape

/-!
[inferred] The literal partition and successful lane replay expose actual
prefixes and boundary obligations. No machine meaning is a certificate field.
-- @ref LLP 0002.003#34-producers — package finite checked blocks for trace composition.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal Certificate.source Certificate.selected

structure Certified (number : Nat) (block : Block) : Prop where
  bound : number < 964
  found : proposal.blocks[number]? = some block
  shape : Checker.block number = true
  replay : replayBlock number = true

theorem certified (number : Nat) (bound : number < 964) : ∃ block, Certified number block := by
  have within : number < proposal.blocks.size := by rw [ValueSound.block_count]; exact bound
  exact ⟨proposal.blocks[number],bound,Array.getElem?_eq_getElem within,(ValueSound.checked number bound).1,replay_checked number bound⟩

theorem certified_member (block : Block) (member : block ∈ proposal.blocks) : ∃ number, Certified number block := by
  obtain ⟨number,within,equal⟩ := Array.mem_iff_getElem.mp member
  have bound : number < 964 := by rw [←ValueSound.block_count]; exact within
  have found : proposal.blocks[number]? = some block := by rw [Array.getElem?_eq_getElem within,equal]
  exact ⟨number,bound,found,(ValueSound.checked number bound).1,replay_checked number bound⟩

variable {number : Nat} {block : Block}

theorem Certified.bounds (certificate : Certified number block) : block.start < block.stop ∧ block.stop ≤ 6027 :=
  shape_bounds number block ((block_bridge number block certificate.found) ▸ certificate.shape)

theorem Certified.internal (certificate : Certified number block) (offset : Nat) (bound : offset+1 < block.stop-block.start) :
    Checker.internal (Certificate.source (block.start+offset)) = true :=
  shape_internal number block ((block_bridge number block certificate.found) ▸ certificate.shape) offset bound

theorem Certified.root (certificate : Certified 0 block) : block.start = 0 :=
  shape_root block ((block_bridge 0 block certificate.found) ▸ certificate.shape)

theorem Certified.claims (certificate : Certified number block) :
    block.claims.all (fun claim => decide (claim.1 < 31 ∧ claim.1 ≠ 30 ∧ claim.2 < 14)) = true := by
  have checked := certificate.replay
  simp only [replayBlock,certificate.found,Option.getD_some,Bool.and_eq_true] at checked
  exact checked.1.1

theorem Certified.locations (certificate : Certified number block) :
    ∀ q ∈ common block.start, q < 31 ∨ q = 32 ∨ q = 33 := by
  have checked := certificate.replay
  simp only [replayBlock,certificate.found,Option.getD_some,Bool.and_eq_true] at checked
  intro q member
  exact of_decide_eq_true (List.all_eq_true.mp checked.1.2 q member)

theorem common_ordinary (index q : Nat) (member : q ∈ common index) : q ≠ 30 := by
  simp only [common,List.mem_filter,decide_eq_true_eq] at member
  exact member.2.2

theorem Certified.executed (certificate : Certified number block) :
    ∃ final, checkedExecute block = some final ∧ checkedBoundary block final = true := by
  have checked := certificate.replay
  simp only [replayBlock,certificate.found,Option.getD_some,Bool.and_eq_true] at checked
  cases ran : checkedExecute block with
  | none =>
    rw [ran] at checked
    exact False.elim (Bool.noConfusion checked.2)
  | some final =>
    rw [ran] at checked
    exact ⟨final,rfl,checked.2⟩

theorem Certified.next_prefix (certificate : Certified number block) (offset : Nat)
    (bound : offset < block.stop-block.start) (before : Symbolic.Pair) (ran : ranPrefix block offset = some before) :
    ∃ after, checkedStep block before offset = some after ∧ ranPrefix block (offset+1) = some after := by
  obtain ⟨final,checked,_boundary⟩ := certificate.executed
  exact checked_at_prefix block offset bound before final checked ran

theorem Certified.output (certificate : Certified number block) (final : Symbolic.Pair)
    (ran : ranPrefix block (block.stop-block.start) = some final) : checkedBoundary block final = true := by
  obtain ⟨actual,checked,boundary⟩ := certificate.executed
  have raw := checked_agree block (List.range (block.stop-block.start)) (initial block) actual checked
  change ranPrefix block (block.stop-block.start) = some actual at raw
  cases Option.some.inj (raw.symm.trans ran)
  exact boundary

#print axioms certified
end STune.Split.Values
