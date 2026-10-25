import Validator.Showcase.LexerCore.RootSnapshot.CopyFacts
import Validator.Showcase.LexerCore.RootStructural.Preservation

/-! [inferred] Saved-partition writes leave the charged live stack unchanged.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — disjoint live and saved resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {c t : Config}
abbrev SavedWrites (a : EntryInput) := levelWrites (savedBase a)

theorem copy_writes_saved (inside : i < 5793) (wrote : CopyWrites a i x) : SavedWrites a x :=
  ⟨i,inside,wrote⟩

theorem saved_contains (wrote : SavedWrites a x) : (levelRegion a true).Contains x := by
  rcases wrote with ⟨i,hi,lower,upper⟩
  change (savedBase a).toNat ≤ x.toNat ∧ x.toNat < (savedBase a).toNat+5793*16
  constructor <;> omega

theorem saved_outside_region (buffers : RootBuffers a c) (member : r ∈ entryRegions lexerS3 a)
    (other : r.role ≠ .saved) (hx : r.Contains x) : ¬SavedWrites a x := by
  intro wrote
  have inside := saved_contains wrote
  have ne : levelRegion a true ≠ r := by
    intro eq
    exact other (congrArg Region.role eq.symm)
  have compat := buffers.1.1.2.2.2.2.2.2.2.1 _ (levelRegion_member a true) r member ne
  rcases compat with disjoint | image | image
  · unfold Region.Disjoint Region.Contains at *
    rcases disjoint with h | h <;> omega
  · have bad := image.2.2.2.1
    change true = false at bad
    contradiction
  · have bad := image.2.2.2.2.1
    change true = false at bad
    contradiction

theorem live_indent_after_saved (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (SavedWrites a)) (inside : i < 5793) :
    levelIndent t a.scratch i = levelIndent c a.scratch i := by
  unfold levelIndent
  congr 1
  apply readLE_congr
  intro j hj
  apply (effect.2.2.2.2.1 _ ?_).1
  apply saved_outside_region buffers (levelRegion_member a false)
    (by change BufferRole.levels ≠ .saved; decide)
  have hx : (levelRegion a false).Contains (a.scratch+BitVec.ofNat 64 (16*i+j)) := by
    apply CoreRules.region_offset_contains _ (level_nowrap buffers false)
    change 16*i+j < 5793*16
    omega
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using hx

theorem live_stack_after_saved (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (SavedWrites a))
    (stack : IndentStack a c a.scratch count paid) : IndentStack a t a.scratch count paid := by
  rcases stack with ⟨lower,cap,paidBound,initialized,zero,increasing,charge,triangle⟩
  have same : ∀ i, i < count → levelIndent t a.scratch i = levelIndent c a.scratch i :=
    fun i hi => live_indent_after_saved buffers effect (by omega)
  refine ⟨lower,cap,paidBound,?_,by rw [same 0 lower]; exact zero,?_,?_,triangle⟩
  · intro i hi j hj
    exact effect.2.2.2.2.2.1 _ (initialized i hi j hj)
  · intro i j hij hj
    rw [same i (by omega),same j hj]
    exact increasing i j hij hj
  · have eq : (List.range count).map (levelIndent t a.scratch) =
        (List.range count).map (levelIndent c a.scratch) := by
      apply List.map_congr_left
      intro i hi
      exact same i (List.mem_range.mp hi)
    rwa [eq]

theorem saved_writes_root (wrote : SavedWrites a x) : rootWrites a x := Or.inr (Or.inr (Or.inr wrote))

#print axioms live_stack_after_saved
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
