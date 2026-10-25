import Validator.Showcase.LexerCore.RootIndentScan.DedentSyntax
import Validator.Showcase.LexerCore.RootIndentScan.RangeLoop

/-!
[observed] The two frozen range loops instantiate the finite checked driver.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual range annotations and local declarations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
set_option maxRecDepth 65536

def dedentRangeCode : RangeCode where
  cursor := "$rangeCursor243"
  start := "$rangeStart241"
  finish := "$rangeEnd242"
  index := "j@7633"
  ann := loopAnn dedentLoop
  body := loopBody dedentLoop
  invariantSite := ⟨"lexer.lsr",271,11,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  indexDecl := rfl
  cursorDecl := rfl

def clearRangeCode : RangeCode where
  cursor := "$rangeCursor250"
  start := "$rangeStart248"
  finish := "$rangeEnd249"
  index := "j@7724"
  ann := loopAnn clearLoop
  body := loopBody clearLoop
  invariantSite := ⟨"lexer.lsr",274,11,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  indexDecl := rfl
  cursorDecl := rfl

theorem dedent_range_shape : dedentRangeCode.loop = dedentLoop := rfl
theorem clear_range_shape : clearRangeCode.loop = clearLoop := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
