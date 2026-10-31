import Lz4W.Paths.E
import Lz4W.Paths.X
import Lz4W.Paths.S
import Lz4W.Paths.L
import Lz4W.Paths.O
import Lz4W.Paths.W
import Lz4W.Paths.P
import Lz4W.Paths.T
import Lz4W.Paths.R

/-! [observed] Slice I: the unconditional headline. Every field of the frozen
`Slices` is supplied by a proved path theorem, and the checked assembly
`headline_given_word_slices` turns them into `Headline`. Nothing here is a
hypothesis.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — the measured words are proved against the strict spec.
-/
namespace Lz4W
open Lz4W.Split

theorem slices : Slices where
  entry := Paths.E.entrySlice
  token := Paths.E.tokenParse
  shortcut := Paths.S.shortRunShortcut
  literalExtension := Paths.X.literalExtension
  literalWild := Paths.L.literalWildCopy
  literalTail := Paths.L.literalTailCopy
  offset := Paths.O.offsetCheck
  matchExtension := Paths.X.matchExtension
  matchWide := Paths.W.matchWideCopy
  matchSmall := Paths.P.matchSmallCopy
  matchTail := Paths.T.matchTailCopy
  ending := Paths.R.endChecks
  refusal := Machine.refusal_exit
  finalReturn := Paths.R.finalReturn

/-- [observed] The 250 hand-written words of `showcase/decomp/proto/decode.s`
decode every strict LZ4 block exactly as `Lz4Spec.decode` does, refuse exactly
what it refuses, touch only the source and destination buffers, preserve the
callee-saved state, and return through x30 within `stepBound`. -/
theorem headline : Headline := headline_given_word_slices slices

#print axioms headline

end Lz4W
