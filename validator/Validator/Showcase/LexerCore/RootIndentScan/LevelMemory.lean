import Validator.Showcase.LexerCore.RootIndentScan.LevelLookup

/-!
[inferred] The two actual field writes initialize a Level's nine field bytes
and change exactly its indentation. Padding remains outside the footprint.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized charged stack after a push.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare
set_option maxRecDepth 8192

def levelByte (a : EntryInput) (i off : Nat) : Addr :=
  BitVec.ofNat 64 (a.scratch.toNat+16*i+off)

def levelBuffer (a : EntryInput) : Buffer := ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩

 def putLevel (a : EntryInput) (s : State) (i indent : Nat) (attributes : Bool) (site : Site) : State :=
  storedState (storedState s (levelBuffer a) LevelField.indent.field (levelByte a i 0) (u64 indent) site)
    (levelBuffer a) LevelField.attributes.field (levelByte a i 8) (.bool attributes) site

 theorem level_byte_base (a : EntryInput) (i off : Nat) :
    levelByte a i off = a.scratch+BitVec.ofNat 64 (16*i+off) := by
  simp [levelByte,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.add_assoc]

 theorem level_byte_nat (a : EntryInput) (i off : Nat)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (index : i < 5793) (offset : off < 16) :
    (levelByte a i off).toNat = a.scratch.toNat+16*i+off := by
  exact Nat.mod_eq_of_lt (by omega)

 theorem level_byte_add_nat (a : EntryInput) (i off j : Nat)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (index : i < 5793) (offset : off+j < 16) :
    (levelByte a i off+BitVec.ofNat 64 j).toNat = a.scratch.toNat+16*i+off+j := by
  have first := level_byte_nat a i off nowrap index (by omega)
  have jBound : j < 2^64 := by omega
  simp only [BitVec.toNat_add,BitVec.toNat_ofNat,first,Nat.mod_eq_of_lt jBound,
    Nat.mod_eq_of_lt (show a.scratch.toNat+16*i+off+j < 2^64 from by omega)]

 theorem level_bytes_ne (a : EntryInput) (i j x y k l : Nat)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (left : i < 5793) (right : j < 5793)
    (leftOffset : x+k < 16) (rightOffset : y+l < 16)
    (different : 16*i+x+k ≠ 16*j+y+l) :
    levelByte a i x+BitVec.ofNat 64 k ≠ levelByte a j y+BitVec.ofNat 64 l := by
  intro eq
  have natEq := congrArg BitVec.toNat eq
  rw [level_byte_add_nat a i x k nowrap left leftOffset,
    level_byte_add_nat a j y l nowrap right rightOffset] at natEq
  omega

 theorem put_level_bytes (a : EntryInput) (s : State) (i indent : Nat) (attributes : Bool) (site : Site)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (inside : i < 5793) :
    ByteEffect (ByteRange a.scratch (16*i) 9) s (putLevel a s i indent attributes site) := by
  have addr0 := level_byte_nat a i 0 nowrap inside (by decide)
  have addr8 := level_byte_nat a i 8 nowrap inside (by decide)
  have first : ByteEffect (ByteRange a.scratch (16*i) 9) s
      (storedState s (levelBuffer a) LevelField.indent.field (levelByte a i 0) (u64 indent) site) := by
    apply ByteEffect.store _ _ _ _ _ _ rfl
    · simp only [LevelField.field,Ty.bytes,Width.bits,addr0]
      omega
    · intro x lower upper
      exact ⟨by simp only [addr0,LevelField.field,Ty.bytes,Width.bits] at lower upper; omega,
        by simp only [addr0,LevelField.field,Ty.bytes,Width.bits] at lower upper; omega⟩
  apply first.trans
  apply ByteEffect.store _ _ _ _ _ _ rfl
  · simp only [LevelField.field,Ty.bytes,addr8]
    omega
  · intro x lower upper
    exact ⟨by simp only [addr8,LevelField.field,Ty.bytes] at lower upper; omega,
      by simp only [addr8,LevelField.field,Ty.bytes] at lower upper; omega⟩

 theorem put_level_initialized (a : EntryInput) (s : State) (i indent : Nat)
    (attributes : Bool) (site : Site)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (inside : i < 5793) :
    ∀ j, j < 9 → (putLevel a s i indent attributes site).initialized
      (a.scratch+BitVec.ofNat 64 (16*i+j)) = true := by
  intro j bound
  rw [← level_byte_base a i j]
  have addr0 := level_byte_nat a i 0 nowrap inside (by decide)
  have addr8 := level_byte_nat a i 8 nowrap inside (by decide)
  have addrJ := level_byte_nat a i j nowrap inside (by omega)
  simp only [putLevel,storedState,recordAccess,State.markInitialized,LevelField.field,
    Ty.bytes,Width.bits,addr0,addr8,addrJ,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq]
  omega

 theorem put_level_read (a : EntryInput) (c : Config) (i j indent : Nat) (attributes : Bool) (site : Site)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (written : i < 5793) (read : j < 5793)
    (valueBound : indent < 2^64) :
    levelIndent {c with state := putLevel a c.state i indent attributes site} a.scratch j =
      if j = i then indent else levelIndent c a.scratch j := by
  have base : a.scratch+BitVec.ofNat 64 (16*j) = levelByte a j 0 := by
    simpa only [Nat.add_zero] using (level_byte_base a j 0).symm
  have foreign : ∀ (m : Mem) (value : BitVec 8),
      (m.writeLE (levelByte a i 8) 1 value).readLE (levelByte a j 0) 8 =
        m.readLE (levelByte a j 0) 8 := by
    intro m value
    apply Validator.Lower.FragmentV1.readLE_writeLE_frame
    intro x hx y hy
    apply level_bytes_ne a j i 0 8 x y nowrap read written (by omega) (by omega)
    omega
  simp only [levelIndent,base,putLevel,storedState,recordAccess,State.markInitialized,
    Value.write,Width.bits,BitVec.setWidth_eq,foreign,u64]
  by_cases eq : j = i
  · subst j
    rw [Validator.Lower.FragmentV1.readLE_writeLE _ _ 8 _ (by decide)]
    simp only [↓reduceIte,BitVec.toNat_ofNat,Nat.mod_eq_of_lt valueBound]
  · have unchanged : (c.state.mem.writeLE (levelByte a i 0) 8 (BitVec.ofNat 64 indent)).readLE
        (levelByte a j 0) 8 = c.state.mem.readLE (levelByte a j 0) 8 := by
      apply Validator.Lower.FragmentV1.readLE_writeLE_frame
      intro x hx y hy
      apply level_bytes_ne a j i 0 0 x y nowrap read written (by omega) (by omega)
      omega
    rw [unchanged]
    simp only [eq,↓reduceIte]

#print axioms put_level_bytes
#print axioms put_level_initialized
#print axioms put_level_read
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
