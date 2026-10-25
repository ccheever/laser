import Validator.Showcase.LexerLeaf.Simple.EmitExec
import Validator.Showcase.LexerLeaf.Simple.StoreEffects
import Validator.Showcase.LexerLeaf.Simple.TokenPrefix

/-!
[inferred] Complete frozen emit summary, including suppression, mutable ntok,
credit accounting, validity of the new token, and preservation of its prefix.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — emission contract and output effects.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem emittedToken_valid (hn : a.n ≤ 16777214) (bounded : s.Bounded a)
    (hk : kind ≤ 41) (hb : begin ≤ finish) (hf : finish ≤ a.n)
    (hc : 1 ≤ col) (hcol : col+(finish-begin) ≤ a.n+1) :
    TokenValid a (emittedToken s kind begin finish col) := by
  have hl := bounded.2.2.2.1
  have hbegin : begin < 2^32 := by omega
  have hfinish : finish < 2^32 := by omega
  have hline : s.line < 2^32 := by omega
  have hcolBound : col ≤ 16777215 := by omega
  have hp := packed32_toNat col kind hcolBound (by omega)
  simp only [TokenValid,emittedToken,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hbegin,
    Nat.mod_eq_of_lt hfinish,Nat.mod_eq_of_lt hline,hp]
  omega

theorem emit (a : EntryInput) : emit_contract a := by
  intro before s kind begin finish col available fn hfn
  have lookup : lexerS3.function "emit" = .ok LaserFragment.fn_933 := rfl
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,tokens,bounded,hpref,credit,hkind,hbegin,hfinish,hcol,hroom,havailable,inputs⟩
  have hn : a.n ≤ 16777214 := tokens.1.1.1
  have hcap : a.tokenCapacity < 2^53 := tokens.1.1.2.2.1
  have nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64 := token_nowrap tokens
  have indexIf : s.nref = 0 → s.ntok < a.tokenCapacity := by
    intro hz
    have ha := havailable hz
    have hc := credit.1
    have hb := credit.2
    omega
  obtain ⟨env,run,envInputs⟩ := emit_exec a c.state s kind begin finish col available hn hcap bounded credit
    hkind hbegin hfinish hcol hroom havailable
  rw [← emit_code] at run
  obtain ⟨t,path,hframe,rel,agree⟩ := execStores_sound lexerS3 a c (tokenLookup a)
    (token_lookup_sound tokens) c ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (token_lengths tokens) run
  have byte : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state
      (emitModel a c.state s kind begin finish col) := by
    by_cases hz : s.nref = 0
    · simp only [hz,ite_true,emitModel]
      exact storeToken_effect nowrap (indexIf hz)
    · simp only [hz,ite_false,emitModel]
      exact ByteEffect.refl _ _
  have effect : Effect LaserFragment.fn_933 c t
      (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@989.ntok"] := by
    apply effect_of_store ready (segment_callers path.segment) rel byte
    intro name hn hm
    have ne : name ≠ "s@989.ntok" := by simpa only [List.mem_singleton] using hm
    simpa [LaserFragment.fn_933,paramNames,emitProtected,ne] using hn
  have stateInputs : Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989") := by
    intro pair hp
    exact agree _ _ (envInputs pair hp)
  have prefixAfter : TokenPrefix a t (s.ntok+(if s.nref = 0 then 1 else 0)) := by
    by_cases hz : s.nref = 0
    · simp only [hz,ite_true]
      have hi := indexIf hz
      have modelBytes : ByteEffect (TokenRange a s.ntok 1) c.state (emitModel a c.state s kind begin finish col) := by
        simpa only [hz,ite_true] using byte
      have actualBytes : ByteEffect (TokenRange a s.ntok 1) c.state t.state := by
        simpa only [ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using modelBytes
      have old := tokenPrefix_preserved nowrap hi (Nat.le_refl s.ntok) hpref actualBytes
      have lastInit : Initialized t a.tokens (16*s.ntok) 16 := by
        intro j hj
        rw [rel.2.2.2.1]
        simp only [emitModel,hz,ite_true]
        exact storeToken_initialized nowrap hi j hj
      have lastRead : readToken t.state.mem a.tokens s.ntok = emittedToken s kind begin finish col := by
        rw [rel.2.2.1]
        simp only [emitModel,hz,ite_true]
        exact storeToken_read nowrap hi
      apply tokenPrefix_extend old (by omega) lastInit
      rw [lastRead]
      exact emittedToken_valid hn bounded hkind hbegin hfinish hcol hroom
    · have hm : t.state.mem = c.state.mem := by simpa only [emitModel,hz,ite_false] using rel.2.2.1
      have hi : t.state.initialized = c.state.initialized := by simpa only [emitModel,hz,ite_false] using rel.2.2.2.1
      simpa only [hz,ite_false,Nat.add_zero,TokenPrefix,Initialized,hm,hi] using hpref
  have creditAfter : Credit a (s.ntok+(if s.nref = 0 then 1 else 0)) (available-(if s.nref = 0 then 1 else 0)) := by
    rcases credit with ⟨h0,h1⟩
    by_cases hz : s.nref = 0
    · have ha := havailable hz
      simp only [hz,ite_true,Credit]
      exact ⟨by omega,h1⟩
    · simpa only [hz,ite_false,Nat.add_zero,Nat.sub_zero,Credit] using (show Credit a s.ntok available from ⟨h0,h1⟩)
  refine ⟨.returned,[],t,path,rfl,effect,stateInputs,prefixAfter,creditAfter,?_⟩
  intro hz
  rw [rel.2.2.1]
  simp only [emitModel,hz,ite_true]
  exact storeToken_read nowrap (indexIf hz)

#print axioms emit
end Validator.Showcase.FragmentV1.Lexer.Simple
