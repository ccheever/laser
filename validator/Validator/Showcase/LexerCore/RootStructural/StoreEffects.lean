import Validator.Showcase.LexerCore.RootStructural.Memory
import Validator.Showcase.LexerCore.MutableEffect

/-! [inferred] Store-model footprints are transported to the complete root effect.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve initialized prefixes across attribute clearing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def AttrWrites (a : EntryInput) (x : Addr) : Prop := ∃ i, i < 5793 ∧ x = levelAddress a i 8

theorem attr_byteEffect (a : EntryInput) (s : State) (i : Nat) (inside : i < 5793)
    (nowrap : (levelRegion a).NoWrap) (site : Site) :
    ByteEffect (AttrWrites a) s (storedState s (levelBuffer a) attrField
      (levelAddress a i 8) (.bool false) site) := by
  have bound : a.scratch.toNat+5793*16 ≤ 2^64 := nowrap
  have addr : (levelAddress a i 8).toNat = a.scratch.toNat+i*16+8 := by
    simp [levelAddress,Nat.mod_eq_of_lt (show a.scratch.toNat+i*16+8 < 2^64 by omega)]
  apply ByteEffect.store _ _ _ _ _ _ rfl
  · change (levelAddress a i 8).toNat+1 ≤ 2^64; rw [addr]; omega
  · intro x lo hi
    change x.toNat < (levelAddress a i 8).toNat+1 at hi
    refine ⟨i,inside,?_⟩
    apply BitVec.eq_of_toNat_eq
    omega

/-- The model carries only bytes/initialization/accesses. The local-cell
footprint still comes from the checked symbolic store rule. -/
theorem effect_of_storeRelation (live : LiveFrame LaserFragment.fn_935 c)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (rel : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state model)
    (bytes : ByteEffect writes c.state model) :
    Effect LaserFragment.fn_935 c t writes := by
  have localEffect : CoreRules.LocalEffect c.frame (LaserFragment.fn_935.params.flatMap paramNames)
      c.state {t.state with mem := c.state.mem,initialized := c.state.initialized,accesses := c.state.accesses} := by
    simpa only [CoreRules.LocalEffect,Hoare.LocalEffect,frame] using rel.2.1
  let masked : Config := { t with state := { t.state with mem := c.state.mem, initialized := c.state.initialized, accesses := c.state.accesses } }
  have afterLive := live.local (t := masked) frame callers localEffect
  rcases bytes with ⟨outside,initialized,delta,log,stores⟩
  refine ⟨frame,callers,?_,afterLive.fresh,?_,?_,?_,?_,delta,?_,stores⟩
  · exact Nat.le_of_eq localEffect.1.symm
  · intro x hx
    simpa only [rel.2.2.1,rel.2.2.2.1] using outside x hx
  · intro x hx
    simpa only [rel.2.2.2.1] using initialized x hx
  · intro cell _ hx
    exact localEffect.2.2.2.2.1 cell hx
  · intro name hn _
    rw [frame]
    exact localEffect.2.2.2.2.2 name hn
  · exact rel.2.2.2.2.trans log

#print axioms attr_byteEffect
#print axioms effect_of_storeRelation
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
