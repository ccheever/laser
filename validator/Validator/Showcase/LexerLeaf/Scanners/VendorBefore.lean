import Validator.Showcase.LexerLeaf.Scanners.VendorBefore0
import Validator.Showcase.LexerLeaf.Scanners.VendorBefore7
import Validator.Showcase.LexerLeaf.Scanners.VendorBefore8

/-!
[inferred] The size cases cover every bounded vendor start without a syntax premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — total prefix preparation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple

theorem vendor_before (a : EntryInput) (m : Mem) (start limit : Nat)
    (hn : a.n ≤ 16777214) (hs : start ≤ limit) (hl : limit ≤ a.n) :
    ∃ env flow, vendorBeforeExec a m [("start@3890",u64 start),("limit@3903",u64 limit)] vendorBeforeCode =
      .ok (env,flow) ∧ VendorBeforeResult a m start limit env flow := by
  by_cases h8 : start+8 < limit
  · exact vendor_before8 a m start limit hn hs hl h8 (by omega)
  · by_cases h7 : start+7 < limit
    · exact vendor_before7 a m start limit hn hs hl h8 h7
    · exact vendor_before0 a m start limit hn hs hl h8 h7

end Validator.Showcase.FragmentV1.Lexer.Scanners
