import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteFacts

/-!
[inferred] Pure bounds expose the quote summary's cursor for outer path certificates.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — escaped source cursor may reach limit+1.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple

theorem quote_end_bounds (a : EntryInput) (m : Mem) (limit cursor : Nat) (bound : cursor ≤ limit+1) :
    cursor ≤ quoteEnd a m limit cursor ∧ quoteEnd a m limit cursor ≤ limit+1 := by
  rw [quoteEnd]
  split
  next h =>
    have delta : 1 ≤ quoteJump a m cursor ∧ quoteJump a m cursor ≤ 2 := by unfold quoteJump; split <;> omega
    have result := quote_end_bounds a m limit (cursor+quoteJump a m cursor) (by omega)
    exact ⟨by omega,result.2⟩
  next h => exact ⟨Nat.le_refl _,bound⟩
termination_by limit+1-cursor
decreasing_by unfold quoteJump; split <;> omega

#print axioms quote_end_bounds
end Validator.Showcase.FragmentV1.Lexer.Scanners
