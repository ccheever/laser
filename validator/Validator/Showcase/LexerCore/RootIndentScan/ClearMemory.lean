import Validator.Showcase.LexerCore.RootIndentScan.LevelMemory

/-!
[inferred] Clearing an attribute flag preserves every indentation word and
all initialized bytes, including the saved partition by region disjointness.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — attribute writes do not alter stack charge.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def clearModel (a : EntryInput) (s : State) (i : Nat) : State :=
  Hoare.storedState s (levelBuffer a) LevelField.attributes.field (levelByte a i 8) (.bool false)
    ⟨"lexer.lsr",275,13,[]⟩

theorem clear_model_bytes (a : EntryInput) (s : State) (i : Nat)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (inside : i < 5793) :
    Hoare.ByteEffect (ByteRange a.scratch (16*i) 9) s (clearModel a s i) := by
  apply Hoare.ByteEffect.store _ _ _ _ _ _ rfl
  · simp only [LevelField.field,Ty.bytes,level_byte_nat a i 8 nowrap inside (by decide)]; omega
  · intro x lower upper
    simp only [LevelField.field,Ty.bytes,level_byte_nat a i 8 nowrap inside (by decide)] at lower upper
    constructor <;> omega

theorem clear_model_indent (a : EntryInput) (c : Config) (i j : Nat)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (inside : i < 5793) (read : j < 5793) :
    levelIndent {c with state := clearModel a c.state i} a.scratch j = levelIndent c a.scratch j := by
  have base : a.scratch+BitVec.ofNat 64 (16*j) = levelByte a j 0 := by
    simpa only [Nat.add_zero] using (level_byte_base a j 0).symm
  have foreign : (c.state.mem.writeLE (levelByte a i 8) 1 (0 : BitVec 8)).readLE (levelByte a j 0) 8 =
      c.state.mem.readLE (levelByte a j 0) 8 := by
    apply Validator.Lower.FragmentV1.readLE_writeLE_frame
    intro x hx y hy
    apply level_bytes_ne a j i 0 8 x y nowrap read inside (by omega) (by omega)
    omega
  simp only [levelIndent,base,clearModel,Hoare.storedState,recordAccess,State.markInitialized,
    Value.write,Bool.false_eq_true,↓reduceIte,foreign]

#print axioms clear_model_indent
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
