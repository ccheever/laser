import Validator.Showcase.LexerLeaf.Simple.DeclarationExec

/-!
[inferred] The frozen declaration helper returns the exact maximal-prefix keyword test.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — universal helper contract.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

theorem declaration (a : EntryInput) : declaration_contract a := by
  classical
  intro before start limit fn hfn
  have lookup : lexerS3.function "declaration" = .ok LaserFragment.fn_948 := rfl
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,source,hstart,hlimit,inputs⟩
  obtain ⟨finish,maximal⟩ := maximalAlpha_exists a c.state.mem start limit hstart
  obtain ⟨env,run⟩ := declaration_exec a c.state.mem start limit finish source.1.1.1
    maximal.1 maximal.2.1 hlimit
  rw [← declaration_full_code] at run
  obtain ⟨t,path,frame,effect,_,_⟩ := declaration_program_sound c source
    ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs) hstart hlimit maximal run
  have meaning : keywordCode a c.state.mem start finish = true ↔ DeclarationAt a c.state.mem start limit := by
    rw [keyword_code_iff,declarationAt_iff hstart]
    have he := maximalAlpha_unique maximal (declarationEnd_spec (a := a) (m := c.state.mem) hstart)
    rw [he]
  exact ⟨.returned,[.bool (keywordCode a c.state.mem start finish)],t,path,
    ⟨_,rfl,meaning⟩,effect_of_read ready frame (segment_callers path.segment) effect⟩

#print axioms declaration
end Validator.Showcase.FragmentV1.Lexer.Simple
