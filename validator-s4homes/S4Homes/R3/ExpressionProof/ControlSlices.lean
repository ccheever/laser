import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.SiblingSlices

/-!
[observed] Adapted from `Simulation/Expressions/ControlSlices.lean`; S3 remains unchanged.
[inferred] Shared-resolver slices connect symbolic branches to the byte
positions of their own zero-size labels. Locations come from actual intentions.
-- @ref LLP 0002.003#34-producers — short-circuit control resolves to actual image offsets.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ActionSliceAt.freshBind (image : Image) (code all : Labels) (body : Label → Build Unit)
    (start finish : Nat)
    (h : ActionSliceAt image code all (do let label ← freshLabel; body label) start finish) :
    ∃ label, ActionSliceAt image code all (body label) start finish := by
  obtain ⟨fresh,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩ := h
  exact ⟨"L" ++ toString fresh,fresh+1,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩

theorem ActionSliceAt.mark (image : Image) (code all : Labels) (label : Label) (start finish : Nat)
    (h : ActionSliceAt image code all (FragmentV1Alloc.mark label) start finish) :
    finish = start ∧ code[label]? = some start := by
  obtain ⟨fresh,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩ := h
  change Except.ok ((),{items := [.label label],fresh}) = .ok ((),output) at hb
  have hout := congrArg Prod.snd (Except.ok.inj hb)
  dsimp only at hout
  subst output
  obtain ⟨initial,final,hw,hg,hsub⟩ := hg
  simp only [List.reverse_cons, List.reverse_nil, List.nil_append, gatherLabels] at hg
  split at hg
  · contradiction
  · have same : (initial.insert label start,start) = (final,finish) := Except.ok.inj hg
    have hf : final = initial.insert label start := (congrArg Prod.fst same).symm
    have he : finish = start := (congrArg Prod.snd same).symm
    refine ⟨he,hsub label start ?_⟩
    rw [hf]
    exact Std.TreeMap.Raw.getElem?_insert_self hw

theorem ActionSliceAt.emit_instruction (image : Image) (code all : Labels) (item : Item)
    (instruction : Arm64.Instr) (start finish : Nat)
    (hitem : resolveItem code all start item = .ok (some instruction))
    (h : ActionSliceAt image code all (emit item) start finish) :
    finish = start+4 ∧ start % 4 = 0 ∧ start+4 ≤ 4*image.codeWords ∧
      (image.intentions.drop (start/4)).take 1 = [instruction] := by
  obtain ⟨fresh,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩ := h
  change Except.ok ((),{items := [item],fresh}) = .ok ((),output) at hb
  have hout := congrArg Prod.snd (Except.ok.inj hb)
  dsimp only at hout
  subst output
  have hresolve : resolveItems code all [item] start = .ok [instruction] := by
    simp only [resolveItems, hitem, bind, Except.bind, pure, Except.pure]
  have same : instructions = [instruction] := by
    have hh : resolveItems code all [item] start = .ok instructions := hr
    exact (Except.ok.inj (hh.symm.trans hresolve))
  subst instructions
  obtain ⟨initial,final,hw,hg,hsub⟩ := hg
  have hfinish := gathered_size [item] start initial final finish hg
  have hsize := resolved_size [item] code all start [instruction] hresolve
  change 4 = itemBytes [item] at hsize
  exact ⟨by omega,ha,by simpa using hn,hs⟩

theorem located_single (image : Image) (a : EntryInput) (s : FragmentV1Machine.State)
    (start : Nat) (instruction : Arm64.Instr)
    (hs : (image.intentions.drop (start/4)).take 1 = [instruction])
    (ha : start % 4 = 0) (he : s.entry.input = a)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    Word.Located image [instruction] s := by
  have hh := congrArg (fun xs : List Arm64.Instr => xs[0]?) hs
  have hi : image.intentions[start/4]? = some instruction := by
    simpa only [List.getElem?_take, List.getElem?_drop, Nat.zero_lt_one, ite_true, Nat.add_zero,
      List.getElem?_cons_zero] using hh
  have hn := (List.getElem?_eq_some_iff.mp hi).1
  refine ⟨⟨start/4,hn,hi,?_⟩,trivial⟩
  rw [he,show 4*(start/4) = start by omega]
  exact hpc

#print axioms ActionSliceAt.mark
#print axioms ActionSliceAt.emit_instruction
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
