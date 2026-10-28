import SClean.Split.Memory.ReplaySequential

/-!
[inferred] The seven-instruction pool corridor temporarily changes which
registers denote data. Every pure source row carries precisely those data
registers needed after the row.
-- @ref LLP 0002.003#34-producers — check relocation exceptions without equating discarded pointers.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem pure_masks (index : Nat) (bound : index < 8985) (summary : SPromote.Static.Effects)
    (supported : SPromote.PureSound.supported (Position.source index) = true)
    (effects : SPromote.Static.effects (Position.source index) = some summary) :
    ((32 ∈ summary.definitions ∨ ∃ r : Fin 31, ¬ignored (index+1) r.val ∧ r.val ∈ summary.definitions) →
      ∀ r ∈ summary.uses, r < 31 → ¬ignored index r) ∧
    (∀ r : Fin 31, ¬ignored (index+1) r.val → r.val ∉ summary.definitions → ¬ignored index r.val) := by
  have noLink := pure_no_link index bound summary supported effects
  by_cases near : 4994 ≤ index ∧ index ≤ 5000
  · have casesIndex : index=4994 ∨ index=4995 ∨ index=4996 ∨ index=4997 ∨ index=4998 ∨ index=4999 ∨ index=5000 := by omega
    rcases casesIndex with rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · have instruction : Position.source 4994 = .adr false 1 15964 := corridor_instruction 4994 (by decide) (by decide)
      rw [instruction] at supported effects
      contradiction
    · have instruction : Position.source 4995 = Recipe.add 0 1 0 := corridor_instruction 4995 (by decide) (by decide)
      rw [instruction] at supported effects
      cases effects
      constructor
      · intro needed r used registerBound
        rcases needed with flags | ⟨output,tracked,written⟩
        · change 32 ∈ [0] at flags
          contradiction
        · change output.val ∈ [0] at written
          simp only [List.mem_cons,List.not_mem_nil,or_false] at written
          exact False.elim (tracked (Or.inr (Or.inr ⟨written,rfl⟩)))
      · intro r tracked unwritten
        change r.val ∉ [0] at unwritten
        simp only [List.mem_cons,List.not_mem_nil,or_false] at unwritten
        unfold ignored at *
        omega
    · have instruction : Position.source 4996 = .memory true .b 0 0 (.offset 0) := corridor_instruction 4996 (by decide) (by decide)
      rw [instruction] at supported effects
      contradiction
    · have instruction : Position.source 4997 = Recipe.move 10 0 := corridor_instruction 4997 (by decide) (by decide)
      rw [instruction] at supported effects
      cases effects
      constructor
      · intro needed r used registerBound
        change r ∈ [0] at used
        simp only [List.mem_cons,List.not_mem_nil,or_false] at used
        unfold ignored
        omega
      · intro r tracked unwritten
        change r.val ∉ [10] at unwritten
        simp only [List.mem_cons,List.not_mem_nil,or_false] at unwritten
        unfold ignored at *
        omega
    · have instruction : Position.source 4998 = .branch false 4 := corridor_instruction 4998 (by decide) (by decide)
      rw [instruction] at supported effects
      contradiction
    · have instruction : Position.source 4999 = Recipe.move 0 10 := corridor_instruction 4999 (by decide) (by decide)
      rw [instruction] at supported effects
      cases effects
      constructor
      · intro needed r used registerBound
        change r ∈ [10] at used
        simp only [List.mem_cons,List.not_mem_nil,or_false] at used
        unfold ignored
        omega
      · intro r tracked unwritten
        change r.val ∉ [0] at unwritten
        simp only [List.mem_cons,List.not_mem_nil,or_false] at unwritten
        unfold ignored at *
        omega
    · have instruction : Position.source 5000 = .moveWide .x64 .movz 1 48 0 := corridor_instruction 5000 (by decide) (by decide)
      rw [instruction] at supported effects
      cases effects
      constructor
      · intro needed r used registerBound
        change r ∈ [] at used
        contradiction
      · intro r tracked unwritten
        change r.val ∉ [1] at unwritten
        simp only [List.mem_cons,List.not_mem_nil,or_false] at unwritten
        unfold ignored at *
        omega

  · constructor
    · intro _ r used registerBound
      have ordinary : r ≠ 30 := fun same => noLink.1 (same ▸ used)
      unfold ignored
      omega
    · intro r tracked _
      unfold ignored at *
      omega

theorem pure_registers_at (index : Nat) (bound : index < 8985)
    (source target : Arm64.State) (related : Registers (ignored index) source target)
    (supported : SPromote.PureSound.supported (Position.source index) = true) :
    Registers (ignored (index+1)) (Arm64.exec (Position.source index) source)
      (Arm64.exec (Position.source index) target) := by
  obtain ⟨summary,effects⟩ := pure_effects _ supported
  have masks := pure_masks index bound summary supported effects
  exact pure_registers_demanded _ summary source target _ _ related supported effects
    (ReservedRows.source index bound)
    (fun needed => ⟨fun r member => related.data r (masks.1 needed r.val member r.isLt),fun _ => related.flags⟩)
    masks.2

#print axioms pure_masks
#print axioms pure_registers_at
end SClean.Split.Memory.Replay
