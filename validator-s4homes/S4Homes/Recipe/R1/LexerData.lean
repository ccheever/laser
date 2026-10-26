import S4Homes.Recipe.R1.ImageSnapshot

-- @ref LLP 0002.003#34-producers — untrusted candidate data; equalities are checked separately.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerImage : Image := recipe_lexer_image%

def lexerResolved : Resolved := ⟨lexerImage.intentions, lexerImage.nodes, lexerImage.calls⟩

theorem lexerImage_allocation : lexerImage.allocation = lexerAllocation := rfl
theorem lexerImage_frameBytes : lexerImage.frameBytes = 25904 := rfl
theorem lexerImage_frameAlign : lexerImage.frameAlign = 16 := rfl
theorem lexerImage_codeWords : lexerImage.codeWords = 9946 := rfl

theorem lexerResolved_eq : lexerResolved = lexerResolvedData := by snapshot_rfl

theorem lexer_resolved_image : resolveSymbolic lexerS3 lexerSymbolic = .ok lexerResolved := by
  rewrite [lexerResolved_eq]
  exact lexer_resolved

theorem lexerImage_intentions_length : lexerImage.intentions.length = 9946 := by snapshot_rfl

end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
