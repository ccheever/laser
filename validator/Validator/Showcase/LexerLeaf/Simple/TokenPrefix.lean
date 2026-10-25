import Validator.Showcase.LexerLeaf.Simple.TokenReadback

/-!
[inferred] A write to an uncommitted token preserves the committed hpref.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — scratch and committed tokens stay separate.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare
open Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem token_before_written (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hi : i < a.tokenCapacity)
    (hj : j < i) (hoff : off < 16) :
    ¬ TokenRange a i 1 (a.tokens+BitVec.ofNat 64 (16*j+off)) := by
  have hx := add_toNat a.tokens (16*j+off) (by omega)
  simp only [TokenRange,ByteRange,hx]
  omega

theorem tokenPrefix_preserved (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hi : i < a.tokenCapacity)
    (hc : count ≤ i) (hpref : TokenPrefix a before count)
    (byte : ByteEffect (TokenRange a i 1) before.state after.state) : TokenPrefix a after count := by
  refine ⟨hpref.1,?_,?_⟩
  · intro j hj
    exact byte.2.1 _ (hpref.2.1 j hj)
  · intro j hj
    have same : readToken after.state.mem a.tokens j = readToken before.state.mem a.tokens j := by
      have one : ∀ off, off ≤ 12 → after.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off) 4 =
          before.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off) 4 := by
        intro off hoff
        apply readLE_congr
        intro k hk
        have he : a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off+BitVec.ofNat 64 k =
            a.tokens+BitVec.ofNat 64 (16*j+(off+k)) := by
          simp only [BitVec.ofNat_add,BitVec.add_assoc]
        rw [he]
        exact (byte.1 _ (token_before_written hn hi (by omega) (by omega))).1
      dsimp only [readToken]
      congr 1
      · simpa only [BitVec.add_zero] using one 0 (by omega)
      · exact one 4 (by omega)
      · exact one 8 (by omega)
      · exact one 12 (by omega)
    rw [same]
    exact hpref.2.2 j hj

theorem tokenPrefix_extend (hpref : TokenPrefix a c count)
    (capacity : count+1 ≤ a.tokenCapacity) (last : Initialized c a.tokens (16*count) 16)
    (valid : TokenValid a (readToken c.state.mem a.tokens count)) : TokenPrefix a c (count+1) := by
  refine ⟨capacity,?_,?_⟩
  · intro j hj
    by_cases h : j < 16*count
    · exact hpref.2.1 j h
    · have hj' : j-16*count < 16 := by omega
      have hl := last (j-16*count) hj'
      have he : 16*count+(j-16*count) = j := by omega
      simpa only [he,Nat.zero_add] using hl
  · intro i hi
    by_cases h : i < count
    · exact hpref.2.2 i h
    · have he : i = count := by omega
      simpa only [he] using valid

#print axioms tokenPrefix_preserved
end Validator.Showcase.FragmentV1.Lexer.Simple
