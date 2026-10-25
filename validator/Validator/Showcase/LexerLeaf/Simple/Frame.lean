import Validator.Showcase.LexerLeaf.Simple.FrameExec
import Validator.Showcase.LexerLeaf.Simple.StoreEffects
import Validator.Showcase.LexerLeaf.Simple.TokenPrefix

/-!
[inferred] Complete frozen frame summary: four stores, initialization, readback,
and preservation of every committed token.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frame scratch allocation contract.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

theorem frame (a : EntryInput) : frame_contract a := by
  intro before committed scratch slots index depth fn hfn
  have lookup : lexerS3.function "frame" = .ok LaserFragment.fn_946 := rfl
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,tokens,tail,hlo,hhi,hpref,inputs⟩
  have hi : index < a.tokenCapacity := by have ht := tail.2.1; omega
  have hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64 := token_nowrap tokens
  obtain ⟨env,run⟩ := frame_exec a c.state index depth tail.2.2 hi
  rw [← frame_code] at run
  obtain ⟨t,path,hframe,rel,agree⟩ := execStores_sound lexerS3 a c (tokenLookup a)
    (token_lookup_sound tokens) c ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs)
    (storeRelation_refl c _) (token_lengths tokens) run
  have bytes : ByteEffect (TokenRange a index 1) c.state (frameModel a c.state index depth) :=
    storeToken_effect hn hi
  have actualBytes : ByteEffect (TokenRange a index 1) c.state t.state := by
    simpa only [ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using bytes
  refine ⟨.returned,[],t,path,rfl,?_,?_,?_,?_⟩
  · exact effect_of_store ready (segment_callers path.segment) rel bytes (by intro n hn _; exact hn)
  · intro j hj
    rw [rel.2.2.2.1]
    exact storeToken_initialized hn hi j hj
  · rw [rel.2.2.1]
    exact storeToken_read hn hi
  · exact tokenPrefix_preserved hn hi (by have ht := tail.1; omega) hpref actualBytes

#print axioms frame
end Validator.Showcase.FragmentV1.Lexer.Simple
