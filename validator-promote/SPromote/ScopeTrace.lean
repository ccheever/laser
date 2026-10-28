import SPromote.SourceFootprint
import SPromote.CompletionUnique

/-!
[inferred] A scoped decoded witness proves scope for every prefix of the
actual machine run. Composition retains scope instead of erasing it to Safe.
-- @ref LLP 0002.003#118-s4-the-route — bridge strengthened lowering segments to the final source-scope condition.
-/
namespace SPromote.ScopeTrace
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem of_path (frame code : Addr) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (decoded : Word.Decodes instructions source)
    (path : AccessClass.Path frame code Context.proposal.taken instructions source) :
    SourceFootprint.Scoped frame code instructions.length source := by
  induction instructions generalizing source with
  | nil => intro k bound; simp at bound
  | cons instruction rest ih =>
    intro k bound state executed next nextDecoded
    cases k with
    | zero =>
      have same : source = state := Option.some.inj executed
      subst state
      have instructionEq : instruction = next := Option.some.inj (decoded.1.symm.trans nextDecoded)
      subst next
      exact path.1
    | succ k =>
      have remaining : FragmentV1Machine.run k (Word.exec instruction source) = some state := by
        change (FragmentV1Machine.step source).bind (FragmentV1Machine.run k) = some state at executed
        rw [Word.step_eq source instruction decoded.1] at executed
        exact executed
      exact ih (Word.exec instruction source) decoded.2 path.2 k (by simp only [List.length_cons] at bound; omega)
        state remaining next nextDecoded

def Segment (image : Image) (frame code : Addr) (source target : FragmentV1Machine.State) : Prop :=
  ∃ instructions, target = Word.execute instructions source ∧ Word.Located image instructions source ∧
    Word.Safe instructions source ∧ AccessClass.Path frame code Context.proposal.taken instructions source

theorem Segment.refl (image : Image) (frame code : Addr) (source : FragmentV1Machine.State) :
    Segment image frame code source source := ⟨[],rfl,trivial,trivial,trivial⟩

theorem Segment.erase {image : Image} {frame code : Addr} {source target : FragmentV1Machine.State}
    (segment : Segment image frame code source target) : Word.Segment image source target := by
  obtain ⟨instructions,equal,located,safe,_scope⟩ := segment
  exact ⟨instructions,equal,located,safe⟩

theorem Segment.trans {image : Image} {frame code : Addr} {source middle target : FragmentV1Machine.State}
    (left : Segment image frame code source middle) (right : Segment image frame code middle target) :
    Segment image frame code source target := by
  obtain ⟨xs,rfl,locatedX,safeX,scopeX⟩ := left
  obtain ⟨ys,rfl,locatedY,safeY,scopeY⟩ := right
  exact ⟨xs++ys,(Word.execute_append xs ys source).symm,
    (Word.located_append image xs ys source).mpr ⟨locatedX,locatedY⟩,
    (Word.safe_append xs ys source).mpr ⟨safeX,safeY⟩,
    (AccessClass.append frame code Context.proposal.taken xs ys source).mpr ⟨scopeX,scopeY⟩⟩

theorem completed (frame code : Addr) (source : FragmentV1Machine.State) (instructions : List Arm64.Instr)
    (decoded : Word.Decodes instructions source)
    (path : AccessClass.Path frame code Context.proposal.taken instructions source)
    (externalPath : ExternalReturnOnlyAtCompletion SInline.inlineRecipeImage.words instructions.length source)
    (fuel : Nat) (final : FragmentV1Machine.State) (executed : FragmentV1Machine.run fuel source = some final)
    (externalRun : ExternalReturnOnlyAtCompletion SInline.inlineRecipeImage.words fuel source) :
    SourceFootprint.Scoped frame code fuel source := by
  have pathRun := Word.run_of_decodes instructions source decoded
  have same := (CompletionUnique.equal SInline.inlineRecipeImage.words source instructions.length fuel
    (Word.execute instructions source) final pathRun executed externalPath externalRun).1
  rw [←same]
  exact of_path frame code instructions source decoded path

#print axioms of_path
#print axioms Segment.trans
#print axioms completed
end SPromote.ScopeTrace
