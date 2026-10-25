import Validator.Showcase.LexerLeaf.Scanners.TemplateCommon

/-!
[inferred] Single-record effects preserve every other frame, in either direction.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — disjoint active scratch records.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
open Validator.Lower
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before after : Config}

theorem token_other_written (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (hi : i < a.tokenCapacity) (hj : j < a.tokenCapacity) (ne : j ≠ i) (hoff : off < 16) :
    ¬ TokenRange a i 1 (a.tokens+BitVec.ofNat 64 (16*j+off)) := by
  have hx := add_toNat a.tokens (16*j+off) (by omega)
  simp only [TokenRange,ByteRange,hx]
  omega

theorem readToken_of_byteEffect (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (hi : i < a.tokenCapacity) (hj : j < a.tokenCapacity) (ne : j ≠ i)
    (byte : ByteEffect (TokenRange a i 1) before.state after.state) :
    readToken after.state.mem a.tokens j = readToken before.state.mem a.tokens j := by
  have one : ∀ off, off ≤ 12 → after.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off) 4 =
      before.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off) 4 := by
    intro off hoff
    apply readLE_congr
    intro k hk
    have he : a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off+BitVec.ofNat 64 k =
        a.tokens+BitVec.ofNat 64 (16*j+(off+k)) := by simp only [BitVec.ofNat_add,BitVec.add_assoc]
    rw [he]
    exact (byte.1 _ (token_other_written hn hi hj ne (by omega))).1
  dsimp only [readToken]
  congr 1
  · simpa only [BitVec.add_zero] using one 0 (by omega)
  · exact one 4 (by omega)
  · exact one 8 (by omega)
  · exact one 12 (by omega)

#print axioms readToken_of_byteEffect
end Validator.Showcase.FragmentV1.Lexer.Scanners
