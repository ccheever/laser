import S4Homes.R3.ResolverTransport
import Validator.Lower.FragmentV1.Simulation.Statements.Labels

/-!
[observed] Adapted from S3 Simulation.Statements builder proofs, using the
configured S4 recipes and executable allocator item representation.
-- @ref LLP 0002.003#118-s4-the-route — reuse control structure while changing home recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements

set_option backward.isDefEq.respectTransparency false

theorem gatherLabels_append (head tail : List Item) (pc : Nat) (labels : Labels) :
    gatherLabels (head++tail) pc labels = (do
      let (next,finish) ← gatherLabels head pc labels
      gatherLabels tail finish next) := by
  simpa only [← gatherLabels_transport, List.map_append] using
    Certificate.gatherLabels_append (head.map toS3Item) (tail.map toS3Item) pc labels

def LabelsExtend (older newer : Labels) : Prop :=
  ∀ (name : Label) (value : Nat), older[name]? = some value → newer[name]? = some value

theorem labelsExtend_refl (labels : Labels) : LabelsExtend labels labels := by
  intro name value h
  exact h

theorem labelsExtend_trans {a b c : Labels} (h : LabelsExtend a b) (g : LabelsExtend b c) :
    LabelsExtend a c := by intro name value hv; exact g name value (h name value hv)

theorem labelsExtend_insert {labels : Labels} {name : Label} {value : Nat}
    (hw : labels.WF) (hfresh : labels.contains name = false) :
    LabelsExtend labels (labels.insert name value) := by
  intro other old h
  rw [Std.TreeMap.Raw.getElem?_insert hw]
  split
  · rename_i same
    have he : name = other := by simpa using same
    subst other
    have hc := Std.TreeMap.Raw.contains_eq_isSome_getElem? hw (a := name)
    rw [h, hfresh] at hc
    contradiction
  · exact h

theorem gatherLabels_properties (items : List Item) (pc : Nat) (labels out : Labels)
    (finish : Nat) (hw : labels.WF)
    (h : gatherLabels items pc labels = .ok (out, finish)) :
    out.WF ∧ finish = pc + itemBytes items ∧ LabelsExtend labels out := by
  induction items generalizing pc labels with
  | nil =>
    cases h
    exact ⟨hw, by simp [itemBytes], labelsExtend_refl _⟩
  | cons item rest ih =>
    cases item with
    | label name =>
      simp only [gatherLabels] at h
      split at h
      · contradiction
      · rename_i hfresh
        have hfresh' : labels.contains name = false := Bool.eq_false_iff.mpr hfresh
        have hr := ih pc (labels.insert name pc) hw.insert h
        exact ⟨hr.1, hr.2.1,
          labelsExtend_trans (labelsExtend_insert hw hfresh') hr.2.2⟩
    | instruction instruction | branch link target | branchCond condition target
    | compareBranch width nonzero reg target | adr reg target =>
      all_goals simp only [gatherLabels] at h
      all_goals split at h
      all_goals try contradiction
      all_goals have hr := ih (pc+4) labels hw h
      all_goals exact ⟨hr.1, by simpa [itemBytes, Nat.add_assoc] using hr.2.1, hr.2.2⟩

theorem gatherLabels_mark {name : Label} {rest : List Item} {pc finish : Nat}
    {labels out : Labels} (hw : labels.WF)
    (h : gatherLabels (.label name :: rest) pc labels = .ok (out, finish)) :
    out[name]? = some pc := by
  simp only [gatherLabels] at h
  split at h
  · contradiction
  · have hr := gatherLabels_properties rest pc (labels.insert name pc) out finish hw.insert h
    exact hr.2.2 name pc (Std.TreeMap.Raw.getElem?_insert_self hw)

theorem gatherLabels_split {head tail : List Item} {pc finish : Nat} {labels out : Labels}
    (h : gatherLabels (head++tail) pc labels = .ok (out, finish)) :
    ∃ middle nextByte, gatherLabels head pc labels = .ok (middle, nextByte) ∧
      gatherLabels tail nextByte middle = .ok (out, finish) := by
  rw [gatherLabels_append] at h
  cases hh : gatherLabels head pc labels with
  | error e => simp [hh, bind, Except.bind] at h
  | ok result =>
    rcases result with ⟨middle, nextByte⟩
    exact ⟨middle, nextByte, rfl, by simpa [hh, bind, Except.bind] using h⟩

theorem gatherLabels_locates {head tail : List Item} {name : Label} {pc finish : Nat}
    {labels out : Labels} (hw : labels.WF)
    (h : gatherLabels (head ++ .label name :: tail) pc labels = .ok (out, finish)) :
    out[name]? = some (pc + itemBytes head) := by
  obtain ⟨middle, nextByte, hh, ht⟩ := gatherLabels_split h
  have hr := gatherLabels_properties head pc labels middle nextByte hw hh
  simpa only [hr.2.1] using gatherLabels_mark hr.1 ht

theorem gatherLabels_consecutive {first second : Label} {rest : List Item} {pc finish : Nat}
    {labels out : Labels} (hw : labels.WF)
    (h : gatherLabels (.label first :: .label second :: rest) pc labels = .ok (out, finish)) :
    out[first]? = out[second]? := by
  have hf := gatherLabels_mark hw h
  have hs := gatherLabels_locates (head := [.label first]) (tail := rest) hw h
  simp only [itemBytes, Nat.add_zero] at hs
  exact hf.trans hs.symm

theorem labelsExtend_insert_both {a b : Labels} (ha : a.WF) (hb : b.WF)
    (h : LabelsExtend a b) (name : Label) (value : Nat) :
    LabelsExtend (a.insert name value) (b.insert name value) := by
  intro other old hold
  rw [Std.TreeMap.Raw.getElem?_insert ha] at hold
  rw [Std.TreeMap.Raw.getElem?_insert hb]
  split at hold
  · simpa only [‹Ord.compare name other = .eq›, ite_true] using hold
  · simpa only [‹¬Ord.compare name other = .eq›, ite_false] using h other old hold

/-- Removing earlier labels cannot introduce a duplicate into a successful
gather. This constructs the S4Homes.expression-local table required by ExpressionSlice. -/
theorem gatherLabels_weaken (items : List Item) (pc finish : Nat) (a b out : Labels)
    (ha : a.WF) (hb : b.WF) (hab : LabelsExtend a b)
    (h : gatherLabels items pc b = .ok (out, finish)) :
    ∃ localLabels, gatherLabels items pc a = .ok (localLabels, finish) ∧
      localLabels.WF ∧ LabelsExtend localLabels out := by
  induction items generalizing pc a b with
  | nil =>
    cases h
    exact ⟨a, rfl, ha, hab⟩
  | cons item rest ih =>
    cases item with
    | label name =>
      simp only [gatherLabels] at h
      split at h
      · contradiction
      · rename_i hfresh
        have hfreshB : b.contains name = false := Bool.eq_false_iff.mpr hfresh
        have hfreshA : a.contains name = false := by
          rw [Std.TreeMap.Raw.contains_eq_isSome_getElem? ha]
          cases hv : a[name]? with
          | none => rfl
          | some value =>
            have hc := Std.TreeMap.Raw.contains_eq_isSome_getElem? hb (a := name)
            rw [hab name value hv, hfreshB] at hc
            contradiction
        obtain ⟨localLabels, hg, hw, he⟩ := ih pc (a.insert name pc) (b.insert name pc)
          ha.insert hb.insert (labelsExtend_insert_both ha hb hab name pc) h
        exact ⟨localLabels, by simpa only [gatherLabels, hfreshA, Bool.false_eq_true, ite_false] using hg,
          hw, he⟩
    | instruction instruction | branch link target | branchCond condition target
    | compareBranch width nonzero reg target | adr reg target =>
      all_goals simp only [gatherLabels] at h
      all_goals split at h
      all_goals try contradiction
      all_goals obtain ⟨localLabels, hg, hw, he⟩ := ih (pc+4) a b ha hb hab h
      all_goals exact ⟨localLabels, by simpa only [gatherLabels, ‹pc+4 ≤ 2^32›, ite_true] using hg,
        hw, he⟩

theorem gatherLabels_local {items : List Item} {pc finish : Nat} {labels out : Labels}
    (hw : labels.WF) (h : gatherLabels items pc labels = .ok (out, finish)) :
    ∃ localLabels, gatherLabels items pc {} = .ok (localLabels, finish) ∧
      localLabels.WF ∧ LabelsExtend localLabels out := by
  apply gatherLabels_weaken items pc finish {} labels out Std.TreeMap.Raw.WF.empty hw
    (by intro name value hv; simp at hv) h

theorem withPools_cons (labels : Labels) (pool : FragmentV1Machine.PoolOffset)
    (pools : List FragmentV1Machine.PoolOffset) :
    withPools labels (pool::pools) =
      if labels.contains pool.name then .error (.layout ("duplicate pool label: " ++ pool.name))
      else withPools (labels.insert pool.name pool.offset) pools := by
  simp [withPools, List.forIn_cons]
  split <;> rfl

theorem withPools_properties (pools : List FragmentV1Machine.PoolOffset) (labels all : Labels)
    (hw : labels.WF) (h : withPools labels pools = .ok all) :
    all.WF ∧ LabelsExtend labels all ∧
      ∀ pool ∈ pools, all[pool.name]? = some pool.offset := by
  induction pools generalizing labels with
  | nil =>
    cases h
    exact ⟨hw, labelsExtend_refl _, by simp⟩
  | cons pool pools ih =>
    rw [withPools_cons] at h
    split at h
    · contradiction
    · rename_i hfresh
      have hfresh' : labels.contains pool.name = false := Bool.eq_false_iff.mpr hfresh
      obtain ⟨hw', he, hp⟩ := ih (labels.insert pool.name pool.offset) hw.insert h
      refine ⟨hw', labelsExtend_trans (labelsExtend_insert hw hfresh') he, ?_⟩
      intro actual hm
      rcases List.mem_cons.mp hm with rfl | hm
      · exact he actual.name actual.offset (Std.TreeMap.Raw.getElem?_insert_self hw)
      · exact hp actual hm

theorem withPools_weaken (pools : List FragmentV1Machine.PoolOffset) (a b out : Labels)
    (ha : a.WF) (hb : b.WF) (hab : LabelsExtend a b)
    (h : withPools b pools = .ok out) :
    ∃ localLabels, withPools a pools = .ok localLabels ∧
      localLabels.WF ∧ LabelsExtend localLabels out := by
  induction pools generalizing a b with
  | nil =>
    cases h
    exact ⟨a, rfl, ha, hab⟩
  | cons pool pools ih =>
    rw [withPools_cons] at h
    split at h
    · contradiction
    · rename_i hfresh
      have hfreshB : b.contains pool.name = false := Bool.eq_false_iff.mpr hfresh
      have hfreshA : a.contains pool.name = false := by
        rw [Std.TreeMap.Raw.contains_eq_isSome_getElem? ha]
        cases hv : a[pool.name]? with
        | none => rfl
        | some value =>
          have hc := Std.TreeMap.Raw.contains_eq_isSome_getElem? hb (a := pool.name)
          rw [hab pool.name value hv, hfreshB] at hc
          contradiction
      obtain ⟨localLabels, hg, hw, he⟩ := ih (a.insert pool.name pool.offset)
        (b.insert pool.name pool.offset) ha.insert hb.insert
        (labelsExtend_insert_both ha hb hab pool.name pool.offset) h
      exact ⟨localLabels, by simpa only [withPools_cons, hfreshA, Bool.false_eq_true, ite_false] using hg,
        hw, he⟩

theorem resolveItems_length (items : List Item) (pc : Nat) (code all : Labels)
    (instructions : List Arm64.Instr) (h : resolveItems code all items pc = .ok instructions) :
    itemBytes items = 4 * instructions.length := by
  induction items generalizing pc instructions with
  | nil => cases h; rfl
  | cons item rest ih =>
    have after (instruction : Arm64.Instr)
        (h : (do
          let output ← resolveItems code all rest (pc+4)
          pure (instruction :: output)) = .ok instructions) :
        4+itemBytes rest = 4*instructions.length := by
      cases hr : resolveItems code all rest (pc+4) with
      | error e => simp [hr, bind, Except.bind] at h
      | ok output =>
        have he : instruction::output = instructions := by
          simpa only [hr, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
        rw [← he, List.length_cons, Nat.mul_add, Nat.mul_one, ih _ _ hr]
        omega
    cases item with
    | label name => exact ih pc instructions h
    | instruction instruction => exact after instruction h
    | branch link target =>
      cases hr : relativeLabel code pc target with
      | error e => simp [resolveItems, resolveItem, hr, bind, Except.bind] at h
      | ok offset => exact after (.branch link offset) (by
          simpa only [resolveItems, resolveItem, hr, pure, Except.pure, bind, Except.bind] using h)
    | branchCond condition target =>
      cases hr : relativeLabel code pc target with
      | error e => simp [resolveItems, resolveItem, hr, bind, Except.bind] at h
      | ok offset => exact after (.branchCond condition offset) (by
          simpa only [resolveItems, resolveItem, hr, pure, Except.pure, bind, Except.bind] using h)
    | compareBranch width nonzero reg target =>
      cases hr : relativeLabel code pc target with
      | error e => simp [resolveItems, resolveItem, hr, bind, Except.bind] at h
      | ok offset => exact after (.compareBranch width nonzero reg offset) (by
          simpa only [resolveItems, resolveItem, hr, pure, Except.pure, bind, Except.bind] using h)
    | adr reg target =>
      cases hr : relativeLabel all pc target with
      | error e => simp [resolveItems, resolveItem, hr, bind, Except.bind] at h
      | ok offset => exact after (.adr false reg offset) (by
          simpa only [resolveItems, resolveItem, hr, pure, Except.pure, bind, Except.bind] using h)

#print axioms gatherLabels_locates
#print axioms resolveItems_length
end Validator.Lower.FragmentV1.S4Homes.R3.Control
