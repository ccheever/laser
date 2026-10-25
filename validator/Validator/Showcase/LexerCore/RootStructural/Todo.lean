import Validator.Showcase.LexerCore.RootStructural.Execution

/-! [inferred] Administrative task changes preserve root resource predicates.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — separate task metadata from scalar and byte resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural

theorem current_todo (current : Current a c s count) (todo : List Task) :
    Current a {c with todo := todo} s count := by
  rcases current with ⟨buffers,live,callers,bounded,inputs,tokPrefix,refs⟩
  exact ⟨buffers,Split.live_todo live todo,callers,bounded,inputs,tokPrefix,refs⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
