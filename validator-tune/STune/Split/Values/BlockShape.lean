import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — expose the literal block-shape calculation without broad unfolding.
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal Certificate.source Certificate.selected

def blockShape (index : Nat) (b : Block) : Bool :=
  decide (b.start < b.stop ∧ b.stop ≤ 6027) &&
    decide (b.start = if index = 0 then 0 else (proposal.blocks[index-1]?.getD default).stop) &&
    (if index+1 = proposal.blocks.size then decide (b.stop = 6027) else true) &&
    (List.range (b.stop-b.start-1)).all (fun offset => Checker.internal (Certificate.source (b.start+offset))) &&
    (List.range (b.stop-b.start)).all (fun offset =>
      match Certificate.source (b.start+offset) with
      | .branch true off =>
        let destination := (BitVec.ofNat 64 (4*(b.start+offset))+off).toNat/4
        match proposal.blocks.find? (fun callee => callee.start == destination) with
        | some callee => callee.claims.isEmpty && !callee.flagsEqual
        | none => false
      | _ => true)

theorem block_bridge (index : Nat) (block : Block) (found : proposal.blocks[index]? = some block) :
    Checker.block index = blockShape index block := by
  unfold Checker.block
  rw [found]
  rfl

theorem bool_parts {a b : Bool} (checked : (a && b) = true) : a = true ∧ b = true := by
  cases a <;> cases b <;> simp_all

theorem shape_bounds (index : Nat) (block : Block) (checked : blockShape index block = true) :
    block.start < block.stop ∧ block.stop ≤ 6027 := by
  unfold blockShape at checked
  rcases bool_parts checked with ⟨previous, _⟩
  rcases bool_parts previous with ⟨previous, _⟩
  rcases bool_parts previous with ⟨previous, _⟩
  rcases bool_parts previous with ⟨bounds, _⟩
  exact of_decide_eq_true bounds

theorem shape_internal (index : Nat) (block : Block) (checked : blockShape index block = true)
    (offset : Nat) (bound : offset+1 < block.stop-block.start) :
    Checker.internal (Certificate.source (block.start+offset)) = true := by
  unfold blockShape at checked
  rcases bool_parts checked with ⟨previous, _⟩
  rcases bool_parts previous with ⟨_, internal⟩
  exact List.all_eq_true.mp internal offset (List.mem_range.mpr (by omega))

theorem shape_root (block : Block) (checked : blockShape 0 block = true) : block.start = 0 := by
  unfold blockShape at checked
  rcases bool_parts checked with ⟨previous, _⟩
  rcases bool_parts previous with ⟨previous, _⟩
  rcases bool_parts previous with ⟨previous, _⟩
  rcases bool_parts previous with ⟨_, beginning⟩
  have equal := of_decide_eq_true beginning
  simpa only [↓reduceIte] using equal

end STune.Split.Values
