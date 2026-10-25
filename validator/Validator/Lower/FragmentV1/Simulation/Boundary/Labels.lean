import Validator.Lower.FragmentV1.Simulation.Boundary.Certificate
import Std.Data.TreeMap.Raw.Lemmas
import Std.Data.TreeMap.Raw.WF

/-!
[inferred] Successful label collection retains every previous binding and
records an emitted label at the byte extent of its preceding items.
-- @ref LLP 0002.003#34-producers — relate prologue and return labels to actual image offsets.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate
set_option Elab.async false

theorem gather_properties (items : List Item) (pc : Nat) (labels output : Labels) (finish : Nat)
    (hw : labels.WF) (h : gatherLabels items pc labels = .ok (output,finish)) :
    output.WF ∧ finish = pc+itemBytes items ∧
      ∀ name off, labels.get? name = some off → output.get? name = some off := by
  induction items generalizing pc labels with
  | nil =>
    have he : (labels,pc) = (output,finish) := Except.ok.inj h
    obtain ⟨rfl,rfl⟩ := Prod.mk.inj he
    exact ⟨hw,rfl,fun _ _ h => h⟩
  | cons item items ih =>
    cases item with
    | label label =>
      simp only [gatherLabels] at h
      split at h
      · contradiction
      next hn =>
        obtain ⟨hwo, hfinish, hp⟩ := ih pc (labels.insert label pc) hw.insert h
        refine ⟨hwo, hfinish, ?_⟩
        intro name off hget
        apply hp
        have hne : label ≠ name := by
          intro he
          subst label
          have hc := Std.TreeMap.Raw.contains_eq_isSome_getElem? hw (a := name)
          change labels.contains name = (labels.get? name).isSome at hc
          rw [hget] at hc
          exact hn hc
        change (labels.insert label pc)[name]? = some off
        rw [Std.TreeMap.Raw.getElem?_insert hw]
        have hcmp : Ord.compare label name ≠ .eq := fun h => hne (Std.compare_eq_eq_iff_eq.mp h)
        rw [if_neg hcmp]
        exact hget
    | _ =>
      simp only [gatherLabels] at h
      split at h
      next =>
        obtain ⟨hwo, hfinish, hp⟩ := ih (pc+4) labels hw h
        exact ⟨hwo, by simp only [itemBytes]; omega, hp⟩
      next => contradiction

theorem gather_label_offset (prefix_ suffix_ : List Item) (pc : Nat) (labels output : Labels)
    (name : Label) (finish : Nat) (hw : labels.WF)
    (h : gatherLabels (prefix_ ++ .label name :: suffix_) pc labels = .ok (output,finish)) :
    labelOffset output name = .ok (pc+itemBytes prefix_) := by
  rw [gatherLabels_append] at h
  cases hp : gatherLabels prefix_ pc labels with
  | error e => simp [hp, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨middle,position⟩
    have hg := gather_properties prefix_ pc labels middle position hw hp
    simp only [hp, bind, Except.bind, gatherLabels] at h
    split at h
    · contradiction
    next =>
      have htail := gather_properties suffix_ position (middle.insert name position)
        output finish hg.1.insert h
      have hget : output.get? name = some position := by
        apply htail.2.2
        exact Std.TreeMap.Raw.getElem?_insert_self hg.1
      simpa only [labelOffset, hget, requireSome, hg.2.1] using (rfl :
        Except.ok (pc+itemBytes prefix_) = Except.ok (pc+itemBytes prefix_))

#print axioms gather_properties
#print axioms gather_label_offset
end Validator.Lower.FragmentV1.Simulation.Boundary
