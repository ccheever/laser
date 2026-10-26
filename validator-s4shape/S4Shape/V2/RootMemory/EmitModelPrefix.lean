import S4Shape.V2.RootMemory.FrozenEmit
import Validator.Showcase.LexerLeaf.Simple.Emit

-- @ref LLP 0002.003#118-s4-the-route — reuse S3 token validity and prefix preservation at the direct emit adapter's exact byte model.
namespace S4Shape.V2.RootMemory.EmitModelPrefix
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000

theorem token_prefix (tokens : Tokens a c) (bounds : EmitBounds a s kind begin finish col available)
    (before : TokenPrefix a c s.ntok)
    (bytes : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state t.state)
    (memory : t.state.mem = (emitModel a c.state s kind begin finish col).mem)
    (initialized : t.state.initialized = (emitModel a c.state s kind begin finish col).initialized) :
    TokenPrefix a t (s.ntok+(if s.nref = 0 then 1 else 0)) := by
  obtain ⟨hn,hcap,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩ := bounds
  have nowrap := token_nowrap tokens
  by_cases zero : s.nref = 0
  · have index : s.ntok < a.tokenCapacity := by have := havailable zero; have := credit.1; have := credit.2; omega
    have actual : ByteEffect (TokenRange a s.ntok 1) c.state t.state := by simpa only [zero,ite_true] using bytes
    have old := tokenPrefix_preserved nowrap index (Nat.le_refl s.ntok) before actual
    have lastInit : Initialized t a.tokens (16*s.ntok) 16 := by
      intro j hj
      rw [initialized]
      simp only [emitModel,zero,ite_true]
      exact storeToken_initialized nowrap index j hj
    have lastRead : readToken t.state.mem a.tokens s.ntok = emittedToken s kind begin finish col := by
      rw [memory]
      simp only [emitModel,zero,ite_true]
      exact storeToken_read nowrap index
    simp only [zero,ite_true]
    apply tokenPrefix_extend old (by omega) lastInit
    rw [lastRead]
    exact emittedToken_valid hn bounded hkind hbegin hfinish hcol hroom
  · have mem : t.state.mem = c.state.mem := by simpa only [emitModel,zero,ite_false] using memory
    have init : t.state.initialized = c.state.initialized := by simpa only [emitModel,zero,ite_false] using initialized
    simpa only [zero,ite_false,Nat.add_zero,TokenPrefix,Initialized,mem,init] using before

#print axioms token_prefix
end S4Shape.V2.RootMemory.EmitModelPrefix
