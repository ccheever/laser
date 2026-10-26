import S4Homes.R1.LayoutProof
import S4V2R.Lite.Stage.Encoded

-- @ref LLP 0002.003#34-producers — assemble layout from bounded resolution and encoding equalities.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

export _root_.Validator.Lower.FragmentV1.S4Homes.R1 (layoutResolved_as_request)

theorem lexer_layoutResolved : layoutResolved program allocation lexerResolved = .ok lexerImage := by
  rewrite [layoutResolved_as_request]
  have instructions_eq : lexerResolved.instructions = lexerImage.intentions := rfl
  rewrite [instructions_eq]
  -- Keep the instruction list abstract until the encoder premise has replaced
  -- pass two; reducing a closed bind here would rerun all checked encodings.
  generalize hi : lexerImage.intentions = instructions
  have length : instructions.length = 9645 := by
    rewrite [← hi]
    exact lexerImage_intentions_length
  have encoded : encodeInstructions instructions = .ok lexerCodeWords := by
    rewrite [← hi]
    exact lexer_encoded
  have bound : 0 + 4*instructions.length ≤ 2^32 := by
    rewrite [length]
    decide
  rewrite [Encode.layoutRaw, firstPass_entry, firstPass_instructions _ _ _ bound]
  simp only [Nat.zero_add, bind, Except.bind]
  rewrite [length]
  have pools : Encode.placePools program.constants (4*9645) = .ok lexerPools := lexer_pools
  rewrite [pools]
  simp only [bind, Except.bind, secondPass_entry, secondPass_instructions, encoded]
  rewrite [← hi]
  rfl

theorem lexer_layout : layoutSymbolic program allocation lexerSymbolic = .ok lexerImage := by
  rewrite [layoutSymbolic_resolved program allocation lexerSymbolic lexerResolved lexer_resolved_image]
  exact lexer_layoutResolved

#print axioms lexer_layout
end S4V2R.Lite.Stage
