import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Slices
import Validator.Lower.FragmentV1.CertificateParts

/-!
[observed] Adapted from `Simulation/Expressions/Split.lean`; S3 remains unchanged.
[inferred] A trailing straight-line recipe adds no labels. Consequently the
child's local label map is exactly the parent's, including for branchy children.
-- @ref LLP 0002.003#34-producers — split actual expression slices for recursive simulation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem depth_bound (image : Image) (ctx : Context) (depth : Nat) (expr : Expr)
    (start finish : Nat) (hs : Slice image ctx depth expr start finish) : depth < 64 := by
  by_cases hdepth : depth < 64
  · exact hdepth
  have hn : ¬ depth < 64 := hdepth
  obtain ⟨fresh, output, labels, all, instructions, hb, _⟩ := hs
  have fail : ExpressionProof.expression ctx depth expr = throw (.unsupported "expression nesting exceeds 64 temporaries") := by
    rw [ExpressionProof.expression.eq_def]
    simp only [show depth ≥ 64 by omega, ite_true]
    rfl
  rw [fail] at hb
  cases hb

theorem builder_type (prefix_ : Build Unit) (lookup : LowerM Ty) (suffix : Ty → Build Unit)
    (initial output : BuildState)
    (h : (do prefix_; let ty ← lookup; suffix ty).run initial = .ok ((), output)) :
    ∃ ty, lookup = .ok ty := by
  cases ht : lookup with
  | ok ty => exact ⟨ty,rfl⟩
  | error e =>
    rw [ht] at h
    change (do let _ ← prefix_.run initial; (Except.error e : LowerM (Unit × BuildState))) = _ at h
    cases hh : prefix_.run initial <;> simp [hh, bind, Except.bind] at h

theorem gathered_size (items : List Item) (start : Nat) (labels output : Labels) (finish : Nat)
    (h : gatherLabels items start labels = .ok (output, finish)) : finish = start + itemBytes items := by
  induction items generalizing start labels with
  | nil => exact (congrArg Prod.snd (Except.ok.inj h)).symm
  | cons i rest ih =>
    cases i <;> simp only [gatherLabels] at h
    all_goals split at h
    all_goals first | contradiction | (have hh := ih _ _ h; simp only [itemBytes]; omega)

private theorem resolved_item_size (item : Item) (labels all : Labels) (pc : Nat)
    (result : Option Arm64.Instr) (h : resolveItem labels all pc item = .ok result) :
    4*result.toList.length = itemBytes [item] := by
  cases item with
  | label name => simp [resolveItem] at h; subst result; rfl
  | instruction i => simp [resolveItem] at h; subst result; rfl
  | branch link target | branchCond cond target | compareBranch width nz reg target =>
    cases he : relativeLabel labels pc target with
    | error e => simp [resolveItem, he, bind, Except.bind] at h
    | ok off => simp [resolveItem, he, bind, Except.bind, pure, Except.pure] at h; subst result; rfl
  | adr reg target =>
    cases he : relativeLabel all pc target with
    | error e => simp [resolveItem, he, bind, Except.bind] at h
    | ok off => simp [resolveItem, he, bind, Except.bind, pure, Except.pure] at h; subst result; rfl

theorem resolved_size (items : List Item) (labels all : Labels) (pc : Nat)
    (instructions : List Arm64.Instr) (h : resolveItems labels all items pc = .ok instructions) :
    4*instructions.length = itemBytes items := by
  induction items generalizing pc instructions with
  | nil => simp [resolveItems] at h; subst instructions; rfl
  | cons i rest ih =>
    cases hi : resolveItem labels all pc i with
    | error e => simp [resolveItems, hi, bind, Except.bind] at h
    | ok result =>
      have hs := resolved_item_size i labels all pc result hi
      cases result with
      | none =>
        have ht : resolveItems labels all rest pc = .ok instructions := by
          simpa only [resolveItems, hi, bind, Except.bind] using h
        have hh := ih pc instructions ht
        cases i <;> simp_all [itemBytes] <;> omega
      | some instruction =>
        cases ht : resolveItems labels all rest (pc+4) with
        | error e => simp [resolveItems, hi, ht, bind, Except.bind] at h
        | ok tail =>
          have same : instruction :: tail = instructions := by
            simpa [resolveItems, hi, ht, bind, Except.bind, pure, Except.pure] using h
          subst instructions
          have hh := ih (pc+4) tail ht
          cases i <;> simp_all [itemBytes] <;> omega

/-- Append a straight-line suffix to a child expression, retaining independent
slices at the actual image offsets. The suffix has no labels or metadata. -/
theorem slice_suffix (image : Image) (ctx : Context) (depth childDepth : Nat)
    (expr child : Expr) (start finish : Nat) (suffix : Build Unit) (code : List Arm64.Instr)
    (he : ExpressionProof.expression ctx depth expr = (do ExpressionProof.expression ctx childDepth child; suffix))
    (ha : ActionCode suffix code) (hs : Slice image ctx depth expr start finish) :
    ∃ middle, Slice image ctx childDepth child start middle ∧
      finish = middle + 4*code.length ∧ middle % 4 = 0 ∧
      (image.intentions.drop (middle/4)).take code.length = code := by
  obtain ⟨fresh, output, labels, all, instructions, hb, hg, hp, hr, halign, hbound, hslice⟩ := hs
  rw [he] at hb
  change (do let (_, next) ← (ExpressionProof.expression ctx childDepth child).run {fresh}; suffix.run next) = _ at hb
  cases hbchild : (ExpressionProof.expression ctx childDepth child).run {fresh} with
  | error e => simp [hbchild, bind, Except.bind] at hb
  | ok result =>
    rcases result with ⟨unit, childOutput⟩
    cases unit
    simp only [hbchild, bind, Except.bind] at hb
    rw [ha] at hb
    have houtput := congrArg Prod.snd (Except.ok.inj hb)
    dsimp only at houtput
    subst output
    have hitems : (code.reverse.map Item.instruction ++ childOutput.items).reverse =
        childOutput.items.reverse ++ code.map Item.instruction := by
      simp only [List.reverse_append, ← List.map_reverse, List.reverse_reverse]
    obtain ⟨initial, final, hw, hg, hsub⟩ := hg
    rw [hitems] at hg hr
    rw [gatherLabels_append] at hg
    cases hgc : gatherLabels childOutput.items.reverse start initial with
    | error e => simp [hgc, bind, Except.bind] at hg
    | ok pair =>
      rcases pair with ⟨childLabels,middle⟩
      have htail : gatherLabels (code.map Item.instruction) middle childLabels = .ok (final,finish) := by
        simpa only [hgc, bind, Except.bind] using hg
      obtain ⟨sameLabels, hfinish⟩ := gather_instructions code middle childLabels final finish htail
      subst childLabels
      rw [resolveItems_append, resolve_instructions] at hr
      cases hrc : resolveItems labels all childOutput.items.reverse start with
      | error e => simp [hrc, bind, Except.bind] at hr
      | ok prefix_ =>
        have same : prefix_ ++ code = instructions := by
          simpa [hrc, bind, Except.bind, pure, Except.pure] using hr
        subst instructions
        have hm : middle = start + 4*prefix_.length := by
          rw [gathered_size _ _ _ _ _ hgc, ← resolved_size _ _ _ _ _ hrc]
        have hprefix : (image.intentions.drop (start/4)).take prefix_.length = prefix_ := by
          have hh := congrArg (fun xs : List Arm64.Instr => xs.take prefix_.length) hslice
          simpa [List.take_take, List.take_left, Nat.min_eq_left] using hh
        have hsuffix : (image.intentions.drop (middle/4)).take code.length = code := by
          have hh := congrArg (fun xs : List Arm64.Instr => xs.drop prefix_.length) hslice
          rw [List.drop_append_of_le_length (Nat.le_refl _), List.drop_eq_nil_of_le (Nat.le_refl _),
            List.nil_append] at hh
          rw [hm]
          have hoff : (start + 4*prefix_.length)/4 = start/4 + prefix_.length := by omega
          rw [hoff]
          simpa [List.drop_take, List.drop_drop, List.length_append] using hh
        refine ⟨middle, ?_, hfinish, by omega, hsuffix⟩
        exact ⟨fresh, childOutput, labels, all, prefix_, hbchild, ⟨initial,final,hw,hgc,hsub⟩, hp, hrc, halign,
          by simp only [List.length_append] at hbound; omega, hprefix⟩

#print axioms slice_suffix
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
