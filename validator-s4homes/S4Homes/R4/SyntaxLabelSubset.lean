import S4Homes.R4.SyntaxResolution

/-!
[observed] Adapted from S3's `Simulation/Boundary/LabelSubset.lean`.
[inferred] Transport its syntax argument to the actual S4 builder; S3's
certificate accumulator is a distinct type from the allocator accumulator.
-- @ref LLP 0002.003#118-s4-the-route — extract syntax from configured compilation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def LabelSubset (small big : Labels) : Prop :=
  ∀ name value, small.get? name = some value → big.get? name = some value

theorem labelSubset_empty (big : Labels) : LabelSubset {} big := by
  intro name value h
  change ({} : Labels)[name]? = some value at h
  rw [Std.TreeMap.Raw.getElem?_emptyc] at h
  contradiction

theorem labelSubset_insert (small big : Labels) (hs : small.WF) (hb : big.WF)
    (h : LabelSubset small big) (name : Label) (value : Nat) :
    LabelSubset (small.insert name value) (big.insert name value) := by
  intro key v hg
  change (big.insert name value)[key]? = some v
  change (small.insert name value)[key]? = some v at hg
  rw [Std.TreeMap.Raw.getElem?_insert hs] at hg
  rw [Std.TreeMap.Raw.getElem?_insert hb]
  split <;> rename_i hc
  · simpa only [if_pos hc] using hg
  · rw [if_neg hc] at hg
    exact h key v hg

theorem labelSubset_absent (small big : Labels) (hs : small.WF)
    (hb : big.WF) (h : LabelSubset small big) (name : Label) (hn : big.contains name = false) :
    small.contains name = false := by
  have he := Std.TreeMap.Raw.contains_eq_isSome_getElem? hs (a := name)
  change small.contains name = (small.get? name).isSome at he
  rw [he]
  cases hg : small.get? name with
  | none => rfl
  | some value =>
    have hc : big.contains name = true := by
      have he := Std.TreeMap.Raw.contains_eq_isSome_getElem? hb (a := name)
      change big.contains name = (big.get? name).isSome at he
      simpa only [h name value hg,Option.isSome_some] using he
    simp [hn] at hc

theorem gather_subset (items : List Item) (pc : Nat) (small big output : Labels)
    (finish : Nat) (hs : small.WF) (hb : big.WF) (hsub : LabelSubset small big)
    (hg : gatherLabels items pc big = .ok (output,finish)) :
    ∃ localLabels, gatherLabels items pc small = .ok (localLabels,finish) ∧
      localLabels.WF ∧ LabelSubset localLabels output := by
  induction items generalizing pc small big with
  | nil =>
    obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj hg)
    exact ⟨small,rfl,hs,hsub⟩
  | cons item items ih =>
    cases item with
    | label name =>
      simp only [gatherLabels] at hg
      split at hg
      · contradiction
      next hn =>
        have hfalse : big.contains name = false := Bool.eq_false_iff.mpr hn
        have hsmall := labelSubset_absent small big hs hb hsub name hfalse
        obtain ⟨localLabels,hl,hw,hm⟩ := ih pc (small.insert name pc) (big.insert name pc)
          hs.insert hb.insert (labelSubset_insert small big hs hb hsub name pc) hg
        exact ⟨localLabels,by simp only [gatherLabels,hsmall,Bool.false_eq_true,ite_false]; exact hl,hw,hm⟩
    | _ =>
      simp only [gatherLabels] at hg
      split at hg
      next hn =>
        obtain ⟨localLabels,hl,hw,hm⟩ := ih (pc+4) small big hs hb hsub hg
        exact ⟨localLabels,by simp only [gatherLabels,if_pos hn]; exact hl,hw,hm⟩
      next => contradiction

theorem labelSubset_insert_fresh (labels : Labels) (hw : labels.WF) (name : Label) (value : Nat)
    (hn : labels.contains name = false) : LabelSubset labels (labels.insert name value) := by
  intro key v hg
  change (labels.insert name value)[key]? = some v
  rw [Std.TreeMap.Raw.getElem?_insert hw]
  split
  next he =>
    have eq : name = key := Std.compare_eq_eq_iff_eq.mp he
    subst key
    have hc := Std.TreeMap.Raw.contains_eq_isSome_getElem? hw (a := name)
    change labels.contains name = (labels.get? name).isSome at hc
    simp only [hg,Option.isSome_some,hn] at hc
    contradiction
  next => exact hg

theorem withPools_nil (labels : Labels) : withPools labels [] = .ok labels := rfl

theorem withPools_cons (labels : Labels) (pool : FragmentV1Machine.PoolOffset)
    (rest : List FragmentV1Machine.PoolOffset) :
    withPools labels (pool::rest) =
      if labels.contains pool.name then .error (.layout ("duplicate pool label: "++pool.name))
      else withPools (labels.insert pool.name pool.offset) rest := by
  simp only [withPools,List.forIn_cons]
  split <;> rfl

theorem pools_properties (labels output : Labels) (pools : List FragmentV1Machine.PoolOffset)
    (hw : labels.WF) (h : withPools labels pools = .ok output) :
    output.WF ∧ LabelSubset labels output := by
  induction pools generalizing labels with
  | nil =>
    have he : labels = output := Except.ok.inj h
    subst output
    exact ⟨hw,fun _ _ h => h⟩
  | cons pool pools ih =>
    rw [withPools_cons] at h
    split at h
    · contradiction
    next hn =>
      obtain ⟨hwo,hs⟩ := ih (labels.insert pool.name pool.offset) hw.insert h
      exact ⟨hwo,fun name value hg => hs name value
        (labelSubset_insert_fresh labels hw pool.name pool.offset (Bool.eq_false_iff.mpr hn) name value hg)⟩

theorem pools_subset (small big output : Labels) (pools : List FragmentV1Machine.PoolOffset)
    (hs : small.WF) (hb : big.WF) (hsub : LabelSubset small big)
    (hg : withPools big pools = .ok output) :
    ∃ localLabels, withPools small pools = .ok localLabels ∧ localLabels.WF ∧
      LabelSubset localLabels output := by
  induction pools generalizing small big with
  | nil =>
    have he : big = output := Except.ok.inj hg
    subst output
    exact ⟨small,rfl,hs,hsub⟩
  | cons pool pools ih =>
    rw [withPools_cons] at hg
    split at hg
    · contradiction
    next hn =>
      have hn' := labelSubset_absent small big hs hb hsub pool.name (Bool.eq_false_iff.mpr hn)
      obtain ⟨localLabels,hl,hw,hm⟩ := ih (small.insert pool.name pool.offset)
        (big.insert pool.name pool.offset) hs.insert hb.insert
        (labelSubset_insert small big hs hb hsub pool.name pool.offset) hg
      exact ⟨localLabels,by rw [withPools_cons]; simp only [hn',Bool.false_eq_true,ite_false]; exact hl,hw,hm⟩

#print axioms gather_subset
#print axioms pools_subset
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
