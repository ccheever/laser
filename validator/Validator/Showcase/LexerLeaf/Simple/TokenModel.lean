import Validator.Showcase.LexerLeaf.Simple.TokenStores

/-!
[inferred] A four-field Token write model shared by frame and emit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — complete initialized records and confined writes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
open Validator.Lower
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def storeToken (a : EntryInput) (s : State) (i : Nat) (token : Token)
    (site0 site1 site2 site3 : Site) : State :=
  let s := storedState s (tokenBuffer a) (tokenField "start" 0) (tokenAddress a i 0) (.bits .w32 token.start) site0
  let s := storedState s (tokenBuffer a) (tokenField "end" 4) (tokenAddress a i 4) (.bits .w32 token.finish) site1
  let s := storedState s (tokenBuffer a) (tokenField "line" 8) (tokenAddress a i 8) (.bits .w32 token.line) site2
  storedState s (tokenBuffer a) (tokenField "col_kind" 12) (tokenAddress a i 12) (.bits .w32 token.colKind) site3

theorem token_address_nat (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (hi : i < a.tokenCapacity) (hoff : off ≤ 15) :
    (tokenAddress a i off).toNat = a.tokens.toNat+i*16+off := by
  have hb : a.tokens.toNat+i*16+off < 2^64 := by omega
  exact Nat.mod_eq_of_lt hb

theorem storeToken_effect (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hi : i < a.tokenCapacity) :
    ByteEffect (TokenRange a i 1) s (storeToken a s i token site0 site1 site2 site3) := by
  have one : ∀ (s : State) name off (v : BitVec 32) site, off ≤ 12 →
      ByteEffect (TokenRange a i 1) s
        (storedState s (tokenBuffer a) (tokenField name off) (tokenAddress a i off) (.bits .w32 v) site) := by
    intro s name off v site hoff
    have ha := token_address_nat hn hi (by omega : off ≤ 15)
    apply ByteEffect.store s (tokenBuffer a) (tokenField name off) (tokenAddress a i off) (.bits .w32 v) site rfl
    · simp only [tokenField,Ty.bytes,Width.bits,ha]; omega
    · intro x hl hu
      simp only [tokenField,Ty.bytes,Width.bits,ha] at hl hu
      exact ⟨by omega,by omega⟩
  exact (one s "start" 0 token.start site0 (by omega)).trans
    ((one _ "end" 4 token.finish site1 (by omega)).trans
      ((one _ "line" 8 token.line site2 (by omega)).trans
        (one _ "col_kind" 12 token.colKind site3 (by omega))))

theorem storeToken_initialized (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hi : i < a.tokenCapacity)
    (j : Nat) (hj : j < 16) :
    (storeToken a s i token site0 site1 site2 site3).initialized (a.tokens+BitVec.ofNat 64 (16*i+j)) = true := by
  have ha0 := token_address_nat hn hi (by omega : 0 ≤ 15)
  have ha4 := token_address_nat hn hi (by omega : 4 ≤ 15)
  have ha8 := token_address_nat hn hi (by omega : 8 ≤ 15)
  have ha12 := token_address_nat hn hi (by omega : 12 ≤ 15)
  have hx : (a.tokens+BitVec.ofNat 64 (16*i+j)).toNat = a.tokens.toNat+16*i+j :=
    by simpa only [Nat.add_assoc] using add_toNat a.tokens (16*i+j) (by omega)
  simp only [storeToken,storedState,recordAccess,State.markInitialized,tokenField,Ty.bytes,Width.bits,
    ha0,ha4,ha8,ha12,hx,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq]
  omega

#print axioms storeToken_effect
#print axioms storeToken_initialized
end Validator.Showcase.FragmentV1.Lexer.Simple
