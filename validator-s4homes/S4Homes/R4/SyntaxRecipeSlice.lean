import S4Homes.R4.SyntaxExpressionScope
import S4Homes.R4.SyntaxLabelSubset

/-!
[observed] Adapted from S3's `Simulation/Boundary/RecipeSlice.lean`.
[inferred] Transport its syntax argument to the actual S4 builder; S3's
certificate accumulator is a distinct type from the allocator accumulator.
-- @ref LLP 0002.003#118-s4-the-route — extract syntax from configured compilation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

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
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
