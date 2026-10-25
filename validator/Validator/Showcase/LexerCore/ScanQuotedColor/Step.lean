import Validator.Showcase.LexerCore.ScanQuotedColor.StringStep
import Validator.Showcase.LexerCore.ScanQuotedColor.TemplateStep
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorStep

/-!
[inferred] Quoted, template, and color routes execute the frozen arms and join
through the permitted commit callback or a checked refusal.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked quoted/color transitions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit
set_option backward.isDefEq.respectTransparency false

theorem quoted_color_step (a : EntryInput) (helpers : HelperSummaries a)
    (commit : CommitCorrect a) : RoutingCorrect a QuotedColor := by
  intro c initial current start finish cursor available rest ready selected
  rcases selected with quote | template | color
  · exact quoted_string_step a commit c initial current start finish cursor available rest ready quote
  · exact template_step a helpers commit c initial current start finish cursor available rest ready template
  · exact color_step a helpers commit c initial current start finish cursor available rest ready color

#print axioms quoted_color_step
end Validator.Showcase.FragmentV1.Lexer.ScanSplit
