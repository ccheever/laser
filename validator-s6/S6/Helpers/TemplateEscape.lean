import S6.Helpers.TemplateValues

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact template replay retains actual source permissions.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
variable {loans : List String} [ClearLoans loans]
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context}
variable {start limit scratch frames cursor : Nat}

def escapeSourceContext (ctx : Surface.Context) (cursor : Nat) : Surface.Context :=
  (ctx.set "c" (Val.nat .u8 92)).set "i" (Val.nat .size (cursor+2))

/-- A universal branch instance, rather than a concrete execution test or an
exit-specific history. The generic continue rule skips all later depth reads. -/
theorem template_escape_source (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (more : cursor < limit) (hl : limit ≤ a.n) (byte : byteAt a ir.state.mem cursor = 92) :
    TemplateReplay (loans := loans) layouts templateProgram templateBody ctx .continueLoop (escapeSourceContext ctx cursor) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have read : PureValue (loans := loans) layouts templateProgram ctx (.index "b" (.var "i")) (Val.nat .u8 92) :=
    (pure_template_byte (loans := loans) (p := templateProgram) source h (show cursor < a.n+64 by omega)).trans (by rw [byte])
  change TemplateReplay (loans := loans) layouts templateProgram (.binding false "c" none (.index "b" (.var "i")) :: _) _ _ _
  apply TemplateReplay.binding (loans := loans) read
  apply TemplateReplay.branch (loans := loans) (b := true)
    (pure_local_eq (loans := loans) (read_set_scalar ctx "c" .u8 _) (by decide) (by decide) (by decide))
  exact TemplateReplay.add_local (loans := loans)
    ((read_set_other ctx "c" "i" _ (by decide)).trans (template_read_cursor h))
    (by change cursor < 2^64; omega) (by decide : 2 < 2^64) (by decide)
    (by change cursor+2 ≤ 9007199254740991; omega) (TemplateReplay.continueLoop (loans := loans))

/-- Only the cursor changes among the five loop-header scalars. -/
theorem template_escape_inputs
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    SourceInputs (escapeSourceContext ctx cursor) (templateSourceValues start limit scratch frames (cursor+2)) := by
  intro pair hp
  simp only [templateSourceValues,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl|rfl|rfl|rfl|rfl
  · simp only [escapeSourceContext,read_set_other _ _ _ _ (by decide : "start" ≠ "i"),
      read_set_other _ _ _ _ (by decide : "start" ≠ "c")]
    exact template_read_start h
  · simp only [escapeSourceContext,read_set_other _ _ _ _ (by decide : "limit" ≠ "i"),
      read_set_other _ _ _ _ (by decide : "limit" ≠ "c")]
    exact template_read_limit h
  · simp only [escapeSourceContext,read_set_other _ _ _ _ (by decide : "scratch" ≠ "i"),
      read_set_other _ _ _ _ (by decide : "scratch" ≠ "c")]
    exact template_read_scratch h
  · simp only [escapeSourceContext,read_set_other _ _ _ _ (by decide : "frames" ≠ "i"),
      read_set_other _ _ _ _ (by decide : "frames" ≠ "c")]
    exact template_read_frames h
  · exact read_set_scalar _ _ _ _

#print axioms template_escape_source
end S6.Pilot.ScopeTemplate
