import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Split
import S4Homes.R3.ExpressionProof.BuilderExpression

/-!
[observed] Adapted from `Simulation/Expressions/SiblingSlices.lean`; S3 remains unchanged.
[inferred] Sibling expressions resolve against one enclosing label map while
each child retains its own actual builder run and label-gathering derivation.
-- @ref LLP 0002.003#34-producers — split emitted siblings without a statement or execution oracle.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ActionSliceAt.sequence (image : Image) (code all : Labels) (prefix_ suffix : Build Unit) (start finish : Nat)
    (hf : Framed suffix) (hs : ActionSliceAt image code all (do prefix_; suffix) start finish) :
    ∃ middle, ActionSliceAt image code all prefix_ start middle ∧ ActionSliceAt image code all suffix middle finish := by
  obtain ⟨fresh, output, instructions, hb, hg, hp, hr, halign, hbound, hslice⟩ := hs
  change (do let (_,next) ← prefix_.run {fresh}; suffix.run next) = _ at hb
  cases hbp : prefix_.run {fresh} with
  | error e => simp [hbp, bind, Except.bind] at hb
  | ok result =>
    rcases result with ⟨unit, left⟩
    cases unit
    simp only [hbp, bind, Except.bind] at hb
    rw [hf left] at hb
    cases hbs : suffix.run {fresh := left.fresh} with
    | error e => simp [hbs, Except.map] at hb
    | ok result =>
      rcases result with ⟨unit,right⟩
      cases unit
      have same : rebase left right = output := by
        simpa only [hbs, Except.map, Except.ok.injEq, Prod.mk.injEq, true_and] using hb
      subst output
      have hitems : (rebase left right).items.reverse = left.items.reverse ++ right.items.reverse :=
        List.reverse_append
      obtain ⟨initial,final,hw,hg,hsub⟩ := hg
      rw [hitems] at hg hr
      rw [gatherLabels_append] at hg
      cases hgl : gatherLabels left.items.reverse start initial with
      | error e => simp [hgl, bind, Except.bind] at hg
      | ok pair =>
        rcases pair with ⟨labels,middle⟩
        have hgr : gatherLabels right.items.reverse middle labels = .ok (final,finish) := by
          simpa only [hgl, bind, Except.bind] using hg
        have hwl := (gather_preserves _ _ _ _ _ hw hgl).1
        have hsr := (gather_preserves _ _ _ _ _ hwl hgr).2
        have hsl : Submap labels code := hsr.trans hsub
        rw [resolveItems_append] at hr
        cases hrl : resolveItems code all left.items.reverse start with
        | error e => simp [hrl, bind, Except.bind] at hr
        | ok leftCode =>
          have hm : middle = start + 4*leftCode.length := by
            rw [gathered_size _ _ _ _ _ hgl, ← resolved_size _ _ _ _ _ hrl]
          rw [show start + itemBytes left.items.reverse = middle by
            exact (gathered_size _ _ _ _ _ hgl).symm] at hr
          cases hrr : resolveItems code all right.items.reverse middle with
          | error e => simp [hrl, hrr, bind, Except.bind] at hr
          | ok rightCode =>
            have same : leftCode ++ rightCode = instructions := by
              simpa [hrl, hrr, bind, Except.bind, pure, Except.pure] using hr
            subst instructions
            have hleft : (image.intentions.drop (start/4)).take leftCode.length = leftCode := by
              have hh := congrArg (fun xs : List Arm64.Instr => xs.take leftCode.length) hslice
              simpa [List.take_take, List.take_left, Nat.min_eq_left] using hh
            have hright : (image.intentions.drop (middle/4)).take rightCode.length = rightCode := by
              have hh := congrArg (fun xs : List Arm64.Instr => xs.drop leftCode.length) hslice
              rw [List.drop_append_of_le_length (Nat.le_refl _), List.drop_eq_nil_of_le (Nat.le_refl _),
                List.nil_append] at hh
              rw [hm]
              have hoff : (start+4*leftCode.length)/4 = start/4+leftCode.length := by omega
              rw [hoff]
              simpa [List.drop_take, List.drop_drop, List.length_append] using hh
            have htotal : start+4*(leftCode.length+rightCode.length) ≤ 4*image.codeWords := by
              simpa only [List.length_append] using hbound
            exact ⟨middle,
              ⟨fresh,left,leftCode,hbp,⟨initial,labels,hw,hgl,hsl⟩,hp,hrl,halign,by omega,hleft⟩,
              ⟨left.fresh,right,rightCode,hbs,⟨labels,final,hwl,hgr,hsub⟩,hp,hrr,by omega,by omega,hright⟩⟩

theorem ActionSlice.sequence (image : Image) (prefix_ suffix : Build Unit) (start finish : Nat)
    (hf : Framed suffix) (hs : ActionSlice image (do prefix_; suffix) start finish) :
    ∃ middle, ActionSlice image prefix_ start middle ∧ ActionSlice image suffix middle finish := by
  obtain ⟨code,all,hfixed⟩ := ActionSlice.fix image _ _ _ hs
  obtain ⟨middle,hl,hr⟩ := ActionSliceAt.sequence image code all prefix_ suffix start finish hf hfixed
  exact ⟨middle,ActionSliceAt.forget image code all _ _ _ hl,ActionSliceAt.forget image code all _ _ _ hr⟩

#print axioms ActionSliceAt.sequence
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
