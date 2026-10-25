import Validator.Showcase.LexerCore.RootInit.LevelStores

/-!
[inferred] Exactly nine field bytes of Level[0] are initialized; padding is untouched.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized indentation stack at the first header.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
open Hoare Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def model (a : EntryInput) (s : State) : State :=
  let s := storedState s (levelBuffer a) (levelField "indent" 0)
    (levelAddress a 0 0) (u64 0) ⟨"lexer.lsr",201,3,[]⟩
  storedState s (levelBuffer a) (levelField "attributes" 8)
    (levelAddress a 0 8) (.bool true) ⟨"lexer.lsr",202,3,[]⟩

theorem address_nat (hn : a.scratch.toNat+5793*16 ≤ 2^64) (off : Nat) (ho : off ≤ 8) :
    (levelAddress a 0 off).toNat = a.scratch.toNat+off := by
  exact Nat.mod_eq_of_lt (by omega)

theorem model_effect (hn : a.scratch.toNat+5793*16 ≤ 2^64) :
    ByteEffect (rootWrites a) s (model a s) := by
  have one : ∀ (s : State) name off v site, off ≤ 8 →
      (levelField name off).ty.accepts v = true →
      ByteEffect (rootWrites a) s
        (storedState s (levelBuffer a) (levelField name off) (levelAddress a 0 off) v site) := by
    intro s name off v site hoff ht
    have ha := address_nat hn off hoff
    have hb : (levelField name off).ty.bytes ≤ 8 := by
      simp only [levelField]; split <;> decide
    apply ByteEffect.store _ _ _ _ _ _ ht
    · rw [ha]; omega
    · intro x hl hu
      apply Or.inr (Or.inr (Or.inl _))
      refine ⟨0,by decide,?_,?_⟩
      · rw [ha] at hl; simpa only [Nat.mul_zero,Nat.add_zero] using (show a.scratch.toNat ≤ x.toNat by omega)
      · rw [ha] at hu
        by_cases he : off = 0
        · subst off; change x.toNat < a.scratch.toNat+0+8 at hu
          change x.toNat < a.scratch.toNat+16*0+9
          omega
        · have bytes : (levelField name off).ty.bytes = 1 := by simp [levelField,he,Ty.bytes]
          rw [bytes] at hu
          change x.toNat < a.scratch.toNat+16*0+9
          omega
  exact (one s "indent" 0 (u64 0) _ (by decide) rfl).trans
    (one _ "attributes" 8 (.bool true) _ (by decide) rfl)

theorem model_initialized (hn : a.scratch.toNat+5793*16 ≤ 2^64)
    (j : Nat) (hj : j < 9) :
    (model a s).initialized (a.scratch+BitVec.ofNat 64 j) = true := by
  have ha0 := address_nat hn 0 (by decide)
  have ha8 := address_nat hn 8 (by decide)
  have hx := add_toNat a.scratch j (by omega)
  simp only [model,storedState,recordAccess,State.markInitialized,levelField,Ty.bytes,Width.bits,
    ha0,ha8,hx,↓reduceIte,Nat.add_zero,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq]
  change (a.scratch.toNat+8 ≤ a.scratch.toNat+j ∧ a.scratch.toNat+j < a.scratch.toNat+8+1) ∨
    (a.scratch.toNat ≤ a.scratch.toNat+j ∧ a.scratch.toNat+j < a.scratch.toNat+8) ∨
    s.initialized (a.scratch+BitVec.ofNat 64 j) = true
  omega

theorem model_indent (hn : a.scratch.toNat+5793*16 ≤ 2^64) :
    ((model a s).mem.readLE a.scratch 8 : BitVec 64).toNat = 0 := by
  have ha0 : levelAddress a 0 0 = a.scratch := by simp [levelAddress]
  have ha8 : levelAddress a 0 8 = a.scratch+BitVec.ofNat 64 8 := by
    apply BitVec.eq_of_toNat_eq
    rw [address_nat hn 8 (by decide), add_toNat _ _ (by omega)]
  change (((s.mem.writeLE (levelAddress a 0 0) 8 (0 : BitVec 64)).writeLE
    (levelAddress a 0 8) 1 (1 : BitVec 8)).readLE a.scratch 8 : BitVec 64).toNat = 0
  rw [ha0,ha8]
  rw [Validator.Lower.FragmentV1.readLE_writeLE_frame]
  · rw [Validator.Lower.FragmentV1.readLE_writeLE _ _ _ _ (by decide)]
    rfl
  · intro i hi j hj same
    have hi' := congrArg BitVec.toNat same
    have ha8n := add_toNat a.scratch 8 (by omega)
    rw [add_toNat a.scratch i (by omega),
      add_toNat (a.scratch+BitVec.ofNat 64 8) j (by rw [ha8n]; omega),ha8n] at hi'
    omega

#print axioms model_effect
#print axioms model_initialized
#print axioms model_indent
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
