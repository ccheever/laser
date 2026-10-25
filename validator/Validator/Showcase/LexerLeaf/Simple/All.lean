import Validator.Showcase.LexerLeaf.Simple.Space
import Validator.Showcase.LexerLeaf.Simple.Letter
import Validator.Showcase.LexerLeaf.Simple.Digit
import Validator.Showcase.LexerLeaf.Simple.Word
import Validator.Showcase.LexerLeaf.Simple.Hex
import Validator.Showcase.LexerLeaf.Simple.Punct
import Validator.Showcase.LexerLeaf.Simple.At
import Validator.Showcase.LexerLeaf.Simple.ThresholdDigit
import Validator.Showcase.LexerLeaf.Simple.TrimmedEnd
import Validator.Showcase.LexerLeaf.Simple.Declaration
import Validator.Showcase.LexerLeaf.Simple.Frame
import Validator.Showcase.LexerLeaf.Simple.Emit

/-!
[inferred] C1's twelve exact frozen helper contracts. Import this module for
all C1 summaries, or import an individual helper to keep dependencies narrow.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — audited scalar-helper boundary.
-/
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.space
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.letter
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.digit
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.word
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.hex
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.punct
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.«at»
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.threshold_digit
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.trimmed_end
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.declaration
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.frame
#print axioms Validator.Showcase.FragmentV1.Lexer.Simple.emit
