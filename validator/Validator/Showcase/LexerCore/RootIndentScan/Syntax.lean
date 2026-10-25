import Validator.Showcase.LexerCore.RootSplit.Contracts

/-!
[observed] Exact projections of the frozen indentation and scan continuation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the frozen sequence grouping.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

def indentationAndSeen : Stmt := left afterSnapshot
def classificationReset : Stmt := left (right afterSnapshot)
def scanConditional : Stmt := left (left (right (right afterSnapshot)))

end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
