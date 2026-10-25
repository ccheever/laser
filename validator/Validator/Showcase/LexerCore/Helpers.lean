import Validator.Showcase.LexerLeaf.Simple.All
import Validator.Showcase.LexerLeaf.Scanners.All

/-!
[observed] The sixteen helper contracts are supplied by the proved leaf modules.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the helper premises of the lexer composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer

theorem helper_summaries (a : EntryInput) : HelperSummaries a where
  space := Simple.space a
  letter := Simple.letter a
  digit := Simple.digit a
  word := Simple.word a
  hex := Simple.hex a
  punct := Simple.punct a
  «at» := Simple.«at» a
  threshold_digit := Simple.threshold_digit a
  trimmed_end := Simple.trimmed_end a
  declaration := Simple.declaration a
  ident_end := Scanners.ident_end a
  vendor_end := Scanners.vendor_end a
  number_overflows := Scanners.number_overflows a
  frame := Simple.frame a
  emit := Simple.emit a
  template_end := Scanners.template_end a

end Validator.Showcase.FragmentV1.Lexer
