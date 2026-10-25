import Validator.Lower.FragmentV1.Simulation.Boundary.ExpressionScope
import Validator.Lower.FragmentV1.Simulation.Boundary.LabelSubset

/-!
[inferred] A closed symbolic subrecipe resolves identically under its local
labels and the full image labels. The slice starts at the byte size of the
actual preceding items.
-- @ref LLP 0002.003#34-producers — establish the exact expression slice required by the shared interface.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate
set_option Elab.async false

theorem itemBytes_append (xs ys : List Item) : itemBytes (xs++ys) = itemBytes xs+itemBytes ys := by
  induction xs with
  | nil => simp [itemBytes]
  | cons item xs ih => cases item <;> simp [itemBytes,ih,Nat.add_assoc]

theorem itemBytes_aligned (items : List Item) : itemBytes items % 4 = 0 := by
  induction items with
  | nil => rfl
  | cons item items ih => cases item <;> simp [itemBytes,Nat.add_mod,ih]

theorem resolveItem_size (code all : Labels) (item : Item) (pc : Nat)
    (value : Option Arm64.Instr) (items : List Item)
    (h : resolveItem code all pc item = .ok value) :
    itemBytes (item::items) = (if value.isSome then 4 else 0)+itemBytes items := by
  cases item with
  | label name => cases (Except.ok.inj h); simp [itemBytes]
  | instruction i => cases (Except.ok.inj h); rfl
  | branch link target =>
    cases hr : relativeLabel code pc target with
    | error e => simp [resolveItem,hr,bind,Except.bind] at h
    | ok off =>
      have he : some (.branch link off) = value := by simpa [resolveItem,hr,bind,Except.bind,pure,Except.pure] using h
      rw [← he]
      rfl
  | branchCond cond target =>
    cases hr : relativeLabel code pc target with
    | error e => simp [resolveItem,hr,bind,Except.bind] at h
    | ok off =>
      have he : some (.branchCond cond off) = value := by simpa [resolveItem,hr,bind,Except.bind,pure,Except.pure] using h
      rw [← he]
      rfl
  | compareBranch width nz reg target =>
    cases hr : relativeLabel code pc target with
    | error e => simp [resolveItem,hr,bind,Except.bind] at h
    | ok off =>
      have he : some (.compareBranch width nz reg off) = value := by simpa [resolveItem,hr,bind,Except.bind,pure,Except.pure] using h
      rw [← he]
      rfl
  | adr reg target =>
    cases hr : relativeLabel all pc target with
    | error e => simp [resolveItem,hr,bind,Except.bind] at h
    | ok off =>
      have he : some (.adr false reg off) = value := by simpa [resolveItem,hr,bind,Except.bind,pure,Except.pure] using h
      rw [← he]
      rfl

theorem resolveItems_size (code all : Labels) (items : List Item) (pc : Nat)
    (instructions : List Arm64.Instr) (h : resolveItems code all items pc = .ok instructions) :
    itemBytes items = 4*instructions.length := by
  induction items generalizing pc instructions with
  | nil =>
    have he : instructions = [] := (Except.ok.inj h).symm
    subst instructions
    rfl
  | cons item items ih =>
    rw [resolveItems] at h
    cases hi : resolveItem code all pc item with
    | error e => simp [hi,bind,Except.bind] at h
    | ok value =>
      have hs := resolveItem_size code all item pc value items hi
      cases value with
      | none =>
        simp only [hi,bind,Except.bind] at h
        simp only [Option.isSome_none,Bool.false_eq_true,ite_false,Nat.zero_add] at hs
        exact hs.trans (ih pc instructions h)
      | some i =>
        cases ht : resolveItems code all items (pc+4) with
        | error e => simp [hi,ht,bind,Except.bind] at h
        | ok rest =>
          have he : i::rest = instructions := by simpa [hi,ht,bind,Except.bind,pure,Except.pure] using h
          subst instructions
          simp only [Option.isSome_some,ite_true] at hs
          rw [hs,ih (pc+4) rest ht]
          simp [Nat.mul_add,Nat.add_comm]

theorem resolveItems_split (code all : Labels) (xs ys : List Item) (pc : Nat)
    (instructions : List Arm64.Instr) (h : resolveItems code all (xs++ys) pc = .ok instructions) :
    ∃ before after, resolveItems code all xs pc = .ok before ∧
      resolveItems code all ys (pc+itemBytes xs) = .ok after ∧ instructions = before++after := by
  rw [resolveItems_append] at h
  cases hx : resolveItems code all xs pc with
  | error e => simp [hx,bind,Except.bind] at h
  | ok before =>
    cases hy : resolveItems code all ys (pc+itemBytes xs) with
    | error e => simp [hx,hy,bind,Except.bind] at h
    | ok after =>
      exact ⟨before,after,rfl,rfl,by simpa [hx,hy,bind,Except.bind,pure,Except.pure] using h.symm⟩

theorem gathered_label (items : List Item) (pc : Nat) (labels output : Labels) (finish : Nat)
    (hw : labels.WF) (h : gatherLabels items pc labels = .ok (output,finish))
    (name : Label) (hm : .label name ∈ items) : ∃ off, output.get? name = some off := by
  obtain ⟨before,after,he,_⟩ := List.eq_append_cons_of_mem hm
  rw [he] at h
  have hl := gather_label_offset before after pc labels output name finish hw h
  unfold labelOffset at hl
  cases hg : output.get? name with
  | none => rw [hg] at hl; contradiction
  | some off => exact ⟨off,rfl⟩

theorem resolveItems_local (items : List Item) (localCode globalCode localAll globalAll : Labels)
    (hclosed : ClosedItems [] items)
    (hl : ∀ name, .label name ∈ items → ∃ off, localCode.get? name = some off)
    (hc : LabelSubset localCode globalCode)
    (hla : LabelSubset localCode localAll) (hga : LabelSubset globalCode globalAll)
    (pc : Nat) : resolveItems localCode localAll items pc = resolveItems globalCode globalAll items pc := by
  have eqTarget (item : Item) (hm : item ∈ items) (target : Label)
      (ht : branchTarget item = some target) :
      labelOffset localCode target = labelOffset globalCode target ∧
      labelOffset localAll target = labelOffset globalAll target := by
    have marked : .label target ∈ items := (hclosed item hm target ht).resolve_left (by simp)
    obtain ⟨off,hoff⟩ := hl target marked
    have global := hc target off hoff
    exact ⟨by unfold labelOffset; rw [hoff,global],
      by unfold labelOffset; rw [hla target off hoff,hga target off global]⟩
  have each : ∀ item ∈ items, ∀ pc, resolveItem localCode localAll pc item = resolveItem globalCode globalAll pc item := by
    intro item hm pc
    cases item with
    | label name | instruction i => rfl
    | branch link target | branchCond cond target | compareBranch width nz reg target | adr reg target =>
      all_goals
        have he := eqTarget _ hm target rfl
        simp only [resolveItem,relativeLabel,he.1,he.2]
  clear eqTarget hl hclosed hc hla hga
  induction items generalizing pc with
  | nil => rfl
  | cons item items ih =>
    simp only [resolveItems,each item (by simp) pc]
    cases hr : resolveItem globalCode globalAll pc item with
    | error e => rfl
    | ok value =>
      cases value <;> simp only [bind,Except.bind]
      · exact ih pc (fun i hi => each i (by simp [hi]))
      · rw [ih (pc+4) (fun i hi => each i (by simp [hi]))]

#print axioms resolveItems_local
end Validator.Lower.FragmentV1.Simulation.Boundary
