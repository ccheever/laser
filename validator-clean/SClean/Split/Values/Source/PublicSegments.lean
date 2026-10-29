/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/PublicSegments.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicScope
import SPromote.ScopeTrace

/-!
[inferred] Source lowering segments retain public byte provenance as well as
fetch locations and ordinary memory safety.
-- @ref LLP 0002.003#118-s4-the-route — preserve the stronger source monitor through finite lowering composition.
-/
namespace SClean.Split.Values.Source.PublicSegments
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def Segment (image : Image) (frame code : Addr) (source target : FragmentV1Machine.State) : Prop :=
  ∃ instructions, target = Word.execute instructions source ∧ Word.Located image instructions source ∧
    Word.Safe instructions source ∧ PublicScope.Path frame code instructions source

theorem refl (image : Image) (frame code : Addr) (source : FragmentV1Machine.State) :
    Segment image frame code source source := ⟨[],rfl,trivial,trivial,trivial⟩

theorem erase {image : Image} {frame code : Addr} {source target : FragmentV1Machine.State}
    (segment : Segment image frame code source target) : Word.Segment image source target := by
  obtain ⟨instructions,equal,located,safe,_scope⟩ := segment
  exact ⟨instructions,equal,located,safe⟩

theorem append (frame code : Addr) (left right : List Arm64.Instr) (source : FragmentV1Machine.State) :
    PublicScope.Path frame code (left++right) source ↔
      PublicScope.Path frame code left source ∧ PublicScope.Path frame code right (Word.execute left source) := by
  induction left generalizing source with
  | nil => simp [PublicScope.Path,Word.execute]
  | cons instruction rest ih => simp [PublicScope.Path,Word.execute,ih,and_assoc]

theorem trans {image : Image} {frame code : Addr} {source middle target : FragmentV1Machine.State}
    (left : Segment image frame code source middle) (right : Segment image frame code middle target) : Segment image frame code source target := by
  obtain ⟨xs,rfl,locatedX,safeX,scopeX⟩ := left
  obtain ⟨ys,rfl,locatedY,safeY,scopeY⟩ := right
  exact ⟨xs++ys,(Word.execute_append xs ys source).symm,
    (Word.located_append image xs ys source).mpr ⟨locatedX,locatedY⟩,
    (Word.safe_append xs ys source).mpr ⟨safeX,safeY⟩,
    (append frame code xs ys source).mpr ⟨scopeX,scopeY⟩⟩

theorem of_path (frame code : Addr) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (decoded : Word.Decodes instructions source) (path : PublicScope.Path frame code instructions source) :
    PublicScope.Scoped frame code instructions.length source := by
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

#print axioms trans
#print axioms of_path
end SClean.Split.Values.Source.PublicSegments
