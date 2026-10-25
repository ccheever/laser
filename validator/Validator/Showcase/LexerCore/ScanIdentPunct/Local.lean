import Validator.Showcase.LexerCore.ScanSplit.Contracts
import Validator.Showcase.LexerCore.ScanLocal
import Validator.Showcase.LexerCore.SourceFacts
import Validator.Showcase.LexerCore.MutableEffect

/-!
[inferred] Routing protects the nonmutable scan fields. Cursor and bracket
updates establish their own precise reads at the Candidate join.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — explicit route-local preservation footprint.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Scan
abbrev Env := Hoare.CoreRules.Symbolic.Env
def keep : List Name := scanReadonly.filter (fun n => n != "s@1319.depth" && n != "bad_col@1360")
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
