import S4Shape.EmitExec
import S4Shape.Local
import Validator.Lower.FragmentV1.Simulation.Statements.Memory

-- @ref LLP 0002.003#118-s4-the-route — identical public bytes and initialization, allowing private memories and access sites to differ.
namespace S4Shape.EmitProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Showcase.FragmentV1.Lexer.Simple Lower.FragmentV1.Simulation.Statements

private theorem token_data (a : EntryInput) (s t : State) (i : Nat) (token : Token)
    (s0 s1 s2 s3 t0 t1 t2 t3 : Site) (x : Addr)
    (memory : s.mem x = t.mem x) (initialized : s.initialized x = t.initialized x) :
    (storeToken a s i token s0 s1 s2 s3).mem x = (storeToken a t i token t0 t1 t2 t3).mem x ∧
    (storeToken a s i token s0 s1 s2 s3).initialized x =
      (storeToken a t i token t0 t1 t2 t3).initialized x := by
  constructor
  · simp only [storeToken, storedState, recordAccess, State.markInitialized]
    apply value_write_congr_at
    apply value_write_congr_at
    apply value_write_congr_at
    apply value_write_congr_at
    exact memory
  · simp only [storeToken, storedState, recordAccess, State.markInitialized, initialized]

theorem emit_models_agree (af av : EntryInput) (c d : Config) (s : LexState)
    (kind begin finish col : Nat) (tokens : af.tokens = av.tokens)
    (same : PublicEqual (Public af) c d) :
    ∀ x, Public af x →
      (emitModel af c.state s kind begin finish col).mem x =
        (flatModel av d.state s kind begin finish col).mem x ∧
      (emitModel af c.state s kind begin finish col).initialized x =
        (flatModel av d.state s kind begin finish col).initialized x := by
  intro x hx
  obtain ⟨hm, hi⟩ := same x hx
  unfold emitModel flatModel
  split
  · have base : ∀ (before : State) site0 site1 site2 site3,
        (storeToken av before s.ntok (emittedToken s kind begin finish col) site0 site1 site2 site3).mem =
          (storeToken af before s.ntok (emittedToken s kind begin finish col) site0 site1 site2 site3).mem ∧
        (storeToken av before s.ntok (emittedToken s kind begin finish col) site0 site1 site2 site3).initialized =
          (storeToken af before s.ntok (emittedToken s kind begin finish col) site0 site1 site2 site3).initialized := by
      intros
      simp only [storeToken, storedState, recordAccess, State.markInitialized, tokenAddress, ← tokens]
      trivial
    obtain ⟨bm, bi⟩ := base d.state _ _ _ _
    rw [bm, bi]
    exact token_data af c.state d.state s.ntok _ _ _ _ _ _ _ _ _ x hm hi
  · exact ⟨hm, hi⟩

#print axioms emit_models_agree
end S4Shape.EmitProof
