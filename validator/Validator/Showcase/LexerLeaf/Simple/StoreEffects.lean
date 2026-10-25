import Validator.Showcase.LexerLeaf.Simple.TokenModel

/-!
[inferred] Tracked byte-state effects imply the complete frozen helper footprint.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — caller cells and mutable parameters.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare

theorem effect_of_store (ready : FrameReady fn before) (callers : t.callers = before.callers)
    (rel : StoreRelation before readonly t.frame t.state model)
    (byte : ByteEffect writes before.state model)
    (hprotected : ∀ n ∈ fn.params.flatMap paramNames, n ∉ mutable → n ∈ readonly) :
    Effect fn before t writes mutable := by
  have h : LocalEffect before.frame readonly before.state
      {t.state with mem := before.state.mem,initialized := before.state.initialized,accesses := before.state.accesses} :=
    by simpa only [rel.1] using rel.2.1
  have byte' : ByteEffect writes before.state t.state := by
    simpa only [ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using byte
  refine ⟨rel.1,callers,Nat.le_of_eq h.1.symm,?_,byte'.1,byte'.2.1,?_,?_,byte'.2.2⟩
  · intro cell hc
    have hcell : t.state.nextCell = before.state.nextCell := h.1
    have hc' : before.state.nextCell ≤ cell := by simpa only [hcell] using hc
    rw [h.2.2.2.2.1 cell (by
      intro b hb
      have bound := (ready.2.2.2.2.1 b hb).1
      omega)]
    exact ready.2.2.2.2.2.2.2.2.1 cell hc'
  · intro cell _ outside
    exact h.2.2.2.2.1 cell outside
  · intro name hn hm
    rw [rel.1]
    exact h.2.2.2.2.2 name (hprotected name hn hm)

#print axioms effect_of_store
end Validator.Showcase.FragmentV1.Lexer.Simple
