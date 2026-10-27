import SInline.Stores
import Validator.Showcase.LexerCore.LiveFrame
import Validator.Showcase.LexerLeaf.Simple.StoreEffects

-- @ref LLP 0002.003#118-s4-the-route — derive a caller effect from the same tracked execution without requiring fresh temporaries at every inlined site.
namespace SInline.StoreEffects
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {fn : Function} {before t : Config} {readonly mutable : List Name}
  {model : State} {writes : Addr → Prop}

 theorem effect (live : LiveFrame fn before) (callers : t.callers = before.callers)
    (rel : StoreRelation before readonly t.frame t.state model)
    (byte : ByteEffect writes before.state model)
    (protected_ : ∀ n ∈ fn.params.flatMap paramNames, n ∉ mutable → n ∈ readonly) :
    Effect fn before t writes mutable := by
  have localEffect : LocalEffect before.frame readonly before.state
      {t.state with mem := before.state.mem,initialized := before.state.initialized,accesses := before.state.accesses} :=
    by simpa only [rel.1] using rel.2.1
  have actualBytes : ByteEffect writes before.state t.state := by
    simpa only [ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using byte
  refine ⟨rel.1,callers,Nat.le_of_eq localEffect.1.symm,?_,actualBytes.1,actualBytes.2.1,?_,?_,actualBytes.2.2⟩
  · intro cell future
    have sameCounter : t.state.nextCell = before.state.nextCell := localEffect.1
    have oldFuture : before.state.nextCell ≤ cell := by simpa only [sameCounter] using future
    rw [localEffect.2.2.2.2.1 cell (by
      intro binding member
      have before := (live.bounds binding member).1
      omega)]
    exact live.fresh cell oldFuture
  · intro cell _ outside
    exact localEffect.2.2.2.2.1 cell outside
  · intro name member immutable
    rw [rel.1]
    exact localEffect.2.2.2.2.2 name (protected_ name member immutable)

#print axioms effect
end SInline.StoreEffects
