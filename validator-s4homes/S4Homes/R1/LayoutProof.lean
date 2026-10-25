import S4Homes.R1.Encoded

-- @ref LLP 0002.003#34-producers — assemble layout from bounded resolution and encoding equalities.
namespace Validator.Lower.FragmentV1.S4Homes.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem layoutResolved_as_request (p : Program) (candidate : AllocationCandidate) (resolved : Resolved) :
    layoutResolved p candidate resolved = Encode.layoutRaw
      ⟨p, candidate, Encode.Item.label (functionLabel p.entry.function) ::
        resolved.instructions.map Encode.Item.instruction,
        functionLabel p.entry.function, resolved.nodes, resolved.calls⟩ := rfl

theorem lexer_layoutResolved : layoutResolved lexerS3 lexerAllocation lexerResolved = .ok lexerImage := by
  rewrite [layoutResolved_as_request]
  have instructions_eq : lexerResolved.instructions = lexerImage.intentions := rfl
  rewrite [instructions_eq]
  -- Keep the instruction list abstract until the encoder premise has replaced
  -- pass two; reducing a closed bind here would rerun all checked encodings.
  generalize hi : lexerImage.intentions = instructions
  have length : instructions.length = 11464 := by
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
  have pools : Encode.placePools lexerS3.constants (4*11464) = .ok lexerPools := lexer_pools
  rewrite [pools]
  simp only [bind, Except.bind, secondPass_entry, secondPass_instructions, encoded]
  rewrite [← hi]
  rfl

theorem lexer_layout : layoutSymbolic lexerS3 lexerAllocation lexerSymbolic = .ok lexerImage := by
  rewrite [layoutSymbolic_resolved lexerS3 lexerAllocation lexerSymbolic lexerResolved lexer_resolved_image]
  exact lexer_layoutResolved

#print axioms lexer_layout
end Validator.Lower.FragmentV1.S4Homes.R1
