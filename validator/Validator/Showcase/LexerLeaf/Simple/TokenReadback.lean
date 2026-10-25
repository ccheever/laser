import Validator.Showcase.LexerLeaf.Simple.TokenModel

/-!
[inferred] Reading a completely written Token returns its four stored values.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — complete record readback.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare
open Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem token_address_base (a : EntryInput) (i : Nat) :
    tokenAddress a i 0 = a.tokens+BitVec.ofNat 64 (16*i) := by
  simp [tokenAddress,BitVec.ofNat_add,BitVec.ofNat_toNat,Nat.mul_comm]

theorem token_address_offset (a : EntryInput) (i off : Nat) :
    tokenAddress a i off = tokenAddress a i 0+BitVec.ofNat 64 off := by
  simp [tokenAddress,BitVec.ofNat_add,BitVec.ofNat_toNat]

theorem token_fields_disjoint (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hi : i < a.tokenCapacity)
    (hx : x ≤ 12) (hy : y ≤ 12) (sep : x+4 ≤ y ∨ y+4 ≤ x)
    (j k : Nat) (hj : j < 4) (hk : k < 4) :
    tokenAddress a i x+BitVec.ofNat 64 j ≠ tokenAddress a i y+BitVec.ofNat 64 k := by
  have ha := token_address_nat hn hi (by omega : x ≤ 15)
  have hb := token_address_nat hn hi (by omega : y ≤ 15)
  intro he
  have he := congrArg BitVec.toNat he
  rw [add_toNat (tokenAddress a i x) j (by rw [ha]; omega),
    add_toNat (tokenAddress a i y) k (by rw [hb]; omega),ha,hb] at he
  rcases sep with sep | sep <;> omega

theorem storeToken_read (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hi : i < a.tokenCapacity) :
    readToken (storeToken a s i token site0 site1 site2 site3).mem a.tokens i = token := by
  have foreign : ∀ (m : Mem) (x y : Nat) (v : BitVec 32), x ≤ 12 → y ≤ 12 →
      (x+4 ≤ y ∨ y+4 ≤ x) →
      (m.writeLE (tokenAddress a i y) 4 v).readLE (tokenAddress a i x) 4 =
        m.readLE (tokenAddress a i x) 4 := by
    intro m x y v hx hy sep
    apply Validator.Lower.FragmentV1.readLE_writeLE_frame
    exact fun j hj k hk => token_fields_disjoint hn hi hx hy sep j k hj hk
  have base := token_address_base a i
  have off4 : tokenAddress a i 4 = tokenAddress a i 0+(4 : Addr) := token_address_offset a i 4
  have off8 : tokenAddress a i 8 = tokenAddress a i 0+(8 : Addr) := token_address_offset a i 8
  have off12 : tokenAddress a i 12 = tokenAddress a i 0+(12 : Addr) := token_address_offset a i 12
  simp only [storeToken,storedState,recordAccess,State.markInitialized,Value.write,Width.bits,
    BitVec.setWidth_eq,readToken,← base,← off4,← off8,← off12]
  simp (disch := omega) only [foreign,Validator.Lower.FragmentV1.readLE_writeLE]

#print axioms storeToken_read
end Validator.Showcase.FragmentV1.Lexer.Simple
