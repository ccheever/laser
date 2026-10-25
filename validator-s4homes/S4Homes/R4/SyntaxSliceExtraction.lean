import S4Homes.R4.SyntaxRecipeSlice
import S4Homes.R4.ReturnSyntax

/-!
[observed] Adapted from S3's `Simulation/Boundary/SliceExtraction.lean`.
[inferred] Transport its syntax argument to the actual S4 builder; S3's
certificate accumulator is a distinct type from the allocator accumulator.
-- @ref LLP 0002.003#118-s4-the-route — extract syntax from configured compilation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem gather_split (xs ys : List Item) (pc : Nat) (labels output : Labels) (finish : Nat)
    (h : gatherLabels (xs++ys) pc labels = .ok (output,finish)) :
    ∃ middle position, gatherLabels xs pc labels = .ok (middle,position) ∧
      gatherLabels ys position middle = .ok (output,finish) := by
  rw [gatherLabels_append] at h
  cases hx : gatherLabels xs pc labels with
  | error e => simp [hx,bind,Except.bind] at h
  | ok pair =>
    rcases pair with ⟨middle,position⟩
    exact ⟨middle,position,rfl,by simpa only [hx,bind,Except.bind] using h⟩

theorem closedItems_reverse (allowed : List Label) (items : List Item)
    (h : ClosedItems allowed items) : ClosedItems allowed items.reverse := by
  intro item hm target ht
  exact (h item (List.mem_reverse.mp hm) target ht).imp_right List.mem_reverse.mpr

theorem expression_closed (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) (fresh : Nat)
    (output : BuildState) (h : (expression ctx depth expr).run {fresh} = .ok ((),output)) :
    ClosedItems [] output.items.reverse := by
  obtain ⟨items,he,hc⟩ := internal_expression ctx depth expr [] {fresh} () output h
  have he' : output.items = items := by simpa only [List.append_nil] using he
  rw [he']
  exact closedItems_reverse [] items hc

theorem resolved_expression_slice (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : R4.Static p candidate image) (ctx : S4Homes.Context)
    (hopt : ctx.options = nozeroWide) (depth : Nat) (expr : Expr) (fresh : Nat)
    (output : BuildState) (before after : List Item) (globalCode globalAll : Labels) (finish : Nat)
    (hr : (expression ctx depth expr).run {fresh} = .ok ((),output))
    (hg : gatherLabels (before++output.items.reverse++after) 0 {} = .ok (globalCode,finish))
    (hp : withPools globalCode image.poolOffsets = .ok globalAll)
    (hi : resolveItems globalCode globalAll (before++output.items.reverse++after) 0 = .ok image.intentions) :
    R4.ExpressionSlice image (metadata ctx) depth expr (itemBytes before) (itemBytes before+itemBytes output.items.reverse) := by
  obtain ⟨labels0,pos0,hg0,hgRest⟩ := gather_split before (output.items.reverse++after) 0 {} globalCode finish
    (by simpa only [List.append_assoc] using hg)
  have prop0 := gather_properties before 0 {} labels0 pos0 Std.TreeMap.Raw.WF.empty hg0
  have pos : pos0 = itemBytes before := by simpa only [Nat.zero_add] using prop0.2.1
  subst pos0
  obtain ⟨labels1,pos1,hg1,hgAfter⟩ := gather_split output.items.reverse after (itemBytes before) labels0 globalCode finish hgRest
  have prop1 := gather_properties output.items.reverse (itemBytes before) labels0 labels1 pos1 prop0.1 hg1
  have propAfter := gather_properties after pos1 labels1 globalCode finish prop1.1 hgAfter
  obtain ⟨localCode,hlc,hwc,hsub⟩ := gather_subset output.items.reverse (itemBytes before) {} labels0 labels1 pos1
    Std.TreeMap.Raw.WF.empty prop0.1 (labelSubset_empty labels0) hg1
  have sub : LabelSubset localCode globalCode := fun name value hh => propAfter.2.2 name value (hsub name value hh)
  obtain ⟨localAll,hla,hwa,_⟩ := pools_subset localCode globalCode globalAll image.poolOffsets hwc propAfter.1 sub hp
  have localPres := (pools_properties localCode localAll image.poolOffsets hwc hla).2
  have globalPres := (pools_properties globalCode globalAll image.poolOffsets propAfter.1 hp).2
  obtain ⟨beforeCode,restCode,hib,hir,he⟩ := resolveItems_split globalCode globalAll before
    (output.items.reverse++after) 0 image.intentions (by simpa only [List.append_assoc] using hi)
  simp only [Nat.zero_add] at hir
  obtain ⟨code,afterCode,hic,hia,her⟩ := resolveItems_split globalCode globalAll output.items.reverse after
    (itemBytes before) restCode hir
  have heq := resolveItems_local output.items.reverse localCode globalCode localAll globalAll
    (expression_closed ctx depth expr fresh output hr)
    (fun name hm => gathered_label output.items.reverse (itemBytes before) {} localCode pos1
      Std.TreeMap.Raw.WF.empty hlc name hm) sub localPres globalPres (itemBytes before)
  have hs0 := resolveItems_size globalCode globalAll before 0 beforeCode hib
  have hs1 := resolveItems_size globalCode globalAll output.items.reverse (itemBytes before) code hic
  have lengthAll : image.intentions.length = beforeCode.length+code.length+afterCode.length := by
    simp only [he,her,List.length_append,Nat.add_assoc]
  refine ⟨fresh,output,localCode,localAll,code,?_,?_,hla,heq.trans hic,
    itemBytes_aligned before,?_,?_⟩
  · have context : wideContext (metadata ctx) = ctx := by
      cases ctx
      simp only [wideContext,metadata] at *
      subst_vars
      rfl
    simpa only [context] using hr
  · simpa only [prop1.2.1] using hlc
  · have hcw := h.placement.2.1
    rw [hs0]
    omega
  · rw [hs0,he,her]
    simp

#print axioms resolved_expression_slice
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
