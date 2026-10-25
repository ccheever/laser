import Validator.Showcase.LexerCore.ScanState
import Validator.Showcase.LexerCore.Rules.Paths

/-!
[inferred] Contract assembly at the actual pending scalar returns. Failure
returns use the current token cursor; success requires the stronger header
flags to rule out returning zero without a completed token.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized return values and refusal recovery.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules

 theorem returned_checked (a : EntryInput) (before c : Config) (initial current : LexState)
    (start finish cursor available code : Nat)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (legal : code = 0 ∨ (3 ≤ code ∧ code ≤ 7))
    (success : code = 0 → 1 ≤ current.seen)
    (effect : Effect LaserFragment.fn_934 before c (scanWrites a initial start finish) scanMutable) :
    Checked lexerS3 a (.ret [.lit (u32 code)]) c .returned [u32 code]
      { c with todo := .stmt (.ret [.lit (u32 code)]) :: c.todo } ∧
    ScanReturned a before initial start finish available [u32 code]
      { c with todo := .stmt (.ret [.lit (u32 code)]) :: c.todo } := by
  refine ⟨checked_return lexerS3 a c (by rfl),?_⟩
  exact scan_returned_of_invariant a before c initial current start finish cursor available code
    inv flags legal success effect

 theorem success_return_checked (a : EntryInput) (before c : Config) (initial current : LexState)
    (start finish cursor available : Nat)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanHeaderFlags initial current start cursor) (nonempty : start < finish)
    (noncomment : ¬(byteAt a c.state.mem start = 47 ∧ byteAt a c.state.mem (start+1) = 47))
    (exit : cursor = finish ∨ (byteAt a c.state.mem cursor = 47 ∧ byteAt a c.state.mem (cursor+1) = 47))
    (effect : Effect LaserFragment.fn_934 before c (scanWrites a initial start finish) scanMutable) :
    Checked lexerS3 a (.ret [.lit (u32 0)]) c .returned [u32 0]
      { c with todo := .stmt (.ret [.lit (u32 0)]) :: c.todo } ∧
    ScanReturned a before initial start finish available [u32 0]
      { c with todo := .stmt (.ret [.lit (u32 0)]) :: c.todo } := by
  apply returned_checked a before c initial current start finish cursor available 0 inv flags.1 (Or.inl rfl)
  · intro _
    exact scan_success_has_token a c initial current start finish cursor flags nonempty noncomment exit
  · exact effect

#print axioms returned_checked
#print axioms success_return_checked
end Validator.Showcase.FragmentV1.Lexer.Scan
