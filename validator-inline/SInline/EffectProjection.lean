import SInline.PrivateProjection
import S4Shape.Effects

/-!
[inferred] An actual effect over the enlarged frame gives V2's original
private-cell effect after proof-side masking of the extra homes. Aliased
original fields and suspended callers retain their real cells. Public bytes,
ordered access deltas and mutable-parameter reads are unchanged by masking.
-- @ref LLP 0002.003#118-s4-the-route — reuse the scanner joint relation's effect component with shared cloned locals.
-/
namespace SInline.EffectProjection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

 theorem effect (old current : Function) (before after : Config) (writes : Addr → Prop) (mutable : List Name)
    (params : current.params = old.params)
    (prefixEq : current.locals.take old.locals.length = old.locals)
    (declared : ∀ n ∈ old.params.flatMap paramNames, n ∈ old.locals.map (·.name))
    (live : LiveFrame current before)
    (actual : Effect current before after writes mutable) :
    Effect old (Projection.config old.locals.length before)
      (PrivateProjection.config old.locals.length before.state after) writes mutable := by
   have afterShape : after.frame.bindings.map (·.decl) = current.locals := by rw [actual.1]; exact live.shape
   have afterDistinct : CellDistinct after.frame := by rw [actual.1]; exact live.distinct
   refine ⟨?_,actual.2.1,actual.2.2.1,?_,actual.2.2.2.2.1,actual.2.2.2.2.2.1,?_,?_,actual.2.2.2.2.2.2.2.2⟩
   · change Projection.frame old.locals.length after.frame = Projection.frame old.locals.length before.frame
     rw [actual.1]
   · intro cell future
     change after.state.nextCell ≤ cell at future
     change (if cell ∈ PrivateProjection.extra old.locals.length after.frame then before.state.cells cell else after.state.cells cell) = none
     have outside : cell ∉ PrivateProjection.extra old.locals.length after.frame := by
       rw [actual.1]
       intro member
       obtain ⟨binding,inDrop,equal⟩ := List.mem_map.mp member
       have lower := (live.bounds binding (List.mem_of_mem_drop inDrop)).1
       have grows := actual.2.2.1
       omega
     rw [if_neg outside]
     exact actual.2.2.2.1 cell future
   · intro cell oldCell outside
     change (if cell ∈ PrivateProjection.extra old.locals.length after.frame then before.state.cells cell else after.state.cells cell) = before.state.cells cell
     by_cases isExtra : cell ∈ PrivateProjection.extra old.locals.length after.frame
     · rw [if_pos isExtra]
     · rw [if_neg isExtra]
       apply actual.2.2.2.2.2.2.1 cell oldCell
       intro binding member same
       have pieces : binding ∈ before.frame.bindings.take old.locals.length ∨
           binding ∈ before.frame.bindings.drop old.locals.length := by
         apply List.mem_append.mp
         simpa only [List.take_append_drop] using member
       rcases pieces with prefixMember | extraMember
       · exact outside binding prefixMember same
       · apply isExtra
         rw [actual.1]
         exact List.mem_map.mpr ⟨binding,extraMember,same⟩
   · intro name member immutable
     have oldName := declared name member
     have masked := PrivateProjection.read old.locals.length after.frame before.state after.state afterDistinct name
     have projectedAfter := Projection.named_read old current after prefixEq afterShape name oldName
     have projectedBefore := Projection.named_read old current before prefixEq live.shape name oldName
     exact masked.trans (projectedAfter.trans
       ((actual.2.2.2.2.2.2.2.1 name (by simpa only [params] using member) immutable).trans projectedBefore.symm))

#print axioms effect
end SInline.EffectProjection
