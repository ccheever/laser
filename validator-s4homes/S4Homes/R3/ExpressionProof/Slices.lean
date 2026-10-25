import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Window
import S4Homes.R3.ExpressionProof.ReadOnly

/-!
[observed] Adapted from `Simulation/Expressions/Slices.lean`; S3 remains unchanged.
[inferred] Extract a straight-line instruction list from the actual expression
builder and resolver witnesses. No execution oracle is used.
-- @ref LLP 0002.003#34-producers — locate proved recipes in the checked image.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Encode (Item Label)
set_option Elab.async false
open Showcase.FragmentV1
open FragmentV1Alloc
open FragmentV1Alloc Recipe

theorem gather_instructions (code : List Arm64.Instr) (start : Nat)
    (labels output : Labels) (finish : Nat)
    (h : gatherLabels (code.map Item.instruction) start labels = .ok (output, finish)) :
    output = labels ∧ finish = start + 4*code.length := by
  induction code generalizing start labels with
  | nil => simpa only [List.map_nil, gatherLabels, Except.ok.injEq, Prod.mk.injEq,
      List.length_nil, Nat.mul_zero, Nat.add_zero, eq_comm] using h
  | cons i rest ih =>
    simp only [List.map_cons, gatherLabels] at h
    split at h
    · obtain ⟨hl, he⟩ := ih (start+4) labels h
      exact ⟨hl, by simp only [List.length_cons]; omega⟩
    · contradiction

theorem resolve_instructions (code : List Arm64.Instr) (labels all : Labels)
    (start : Nat) : resolveItems labels all (code.map Item.instruction) start = .ok code := by
  induction code generalizing start with
  | nil => rfl
  | cons i rest ih => simp [resolveItems, resolveItem, ih, bind, Except.bind, pure, Except.pure]

/-- Straight-line recipes have no labels, and their finish is their full
static length, even when compact constants have omitted zero chunks. -/
theorem slice_action (image : Image) (ctx : Context) (depth : Nat) (expr : Expr)
    (start finish : Nat) (code : List Arm64.Instr)
    (ha : ActionCode (ExpressionProof.expression ctx depth expr) code)
    (hs : Slice image ctx depth expr start finish) :
    finish = start + 4*code.length ∧ start % 4 = 0 ∧
      start + 4*code.length ≤ 4*image.codeWords ∧
      (image.intentions.drop (start/4)).take code.length = code := by
  obtain ⟨fresh, output, labels, all, instructions, hb, hg, hp, hr, halign, hbound, hslice⟩ := hs
  obtain ⟨initial, final, hw, hg, hsub⟩ := hg
  rw [ha] at hb
  have he := congrArg Prod.snd (Except.ok.inj hb)
  dsimp only at he
  subst output
  simp only [List.append_nil, ← List.map_reverse, List.reverse_reverse] at hg hr
  obtain ⟨_, hfinish⟩ := gather_instructions code start initial final finish hg
  rw [resolve_instructions] at hr
  have hinstr := Except.ok.inj hr
  subst instructions
  exact ⟨hfinish, halign, hbound, hslice⟩

theorem ActionSlice.code (image : Image) (action : Build Unit)
    (start finish : Nat) (code : List Arm64.Instr)
    (ha : ActionCode action code)
    (hs : ActionSlice image action start finish) :
    finish = start + 4*code.length ∧ start % 4 = 0 ∧
      start + 4*code.length ≤ 4*image.codeWords ∧
      (image.intentions.drop (start/4)).take code.length = code := by
  obtain ⟨fresh, output, labels, all, instructions, hb, hg, hp, hr, halign, hbound, hslice⟩ := hs
  obtain ⟨initial, final, hw, hg, hsub⟩ := hg
  rw [ha] at hb
  have he := congrArg Prod.snd (Except.ok.inj hb)
  dsimp only at he
  subst output
  simp only [List.append_nil, ← List.map_reverse, List.reverse_reverse] at hg hr
  obtain ⟨_, hfinish⟩ := gather_instructions code start initial final finish hg
  rw [resolve_instructions] at hr
  have hinstr := Except.ok.inj hr
  subst instructions
  exact ⟨hfinish, halign, hbound, hslice⟩

/-- Turn the checked take/drop equation into the per-instruction locations
used by Word.Segment. -/
theorem located_slice (image : Image) (a : EntryInput) (s : FragmentV1Machine.State)
    (start : Nat) (code : List Arm64.Instr)
    (hlinear : linear code = true)
    (hs : (image.intentions.drop (start/4)).take code.length = code)
    (ha : start % 4 = 0) (he : s.entry.input = a)
    (hpc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) : Word.Located image code s := by
  apply Word.located_of_linear_slice image code s (start/4) hlinear
  · intro j hj
    have hh := congrArg (fun xs : List Arm64.Instr => xs[j]?) hs
    simpa only [List.getElem?_take, if_pos hj, List.getElem?_drop] using hh
  · rw [he, show 4*(start/4) = start by omega]
    exact hpc

#print axioms slice_action
#print axioms located_slice
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
