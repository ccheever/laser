import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.CertificateParts
import Std.Data.TreeMap.Raw.Lemmas
import Std.Data.TreeMap.Raw.WF

/-!
[inferred] Unpack the fixed syntactic certificate and locate contiguous item
slices in its actual intention list. These are builder and label facts only;
no execution refinement is an input.
-- @ref LLP 0002.003#34-producers — derive call and egress slices from the checked program recipe.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem static_resolution (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) :
    ∃ symbolic labels bytes all,
      lowerProgram p candidate = .ok symbolic ∧
      gatherLabels symbolic.items 0 {} = .ok (labels, bytes) ∧
      withPools labels image.poolOffsets = .ok all ∧
      resolveItems labels all symbolic.items 0 = .ok image.intentions ∧
      symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes ∧
      symbolic.calls.mapM (resolveCall labels) = .ok image.calls := by
  obtain ⟨spec, expected, _, hi, hn, hc⟩ := Certificate.layout p candidate image h.certificate
  unfold Certificate.expected at expected
  cases lowered : lowerProgram p candidate with
  | error message => simp [lowered, bind, Except.bind] at expected
  | ok symbolic =>
    have resolved : resolve image.poolOffsets symbolic = .ok spec := by
      simpa [lowered, bind, Except.bind] using expected
    unfold resolve at resolved
    cases gathered : gatherLabels symbolic.items 0 {} with
    | error message => simp [gathered, bind, Except.bind] at resolved
    | ok pair =>
      rcases pair with ⟨labels, bytes⟩
      simp only [gathered, bind, Except.bind] at resolved
      cases pools : withPools labels image.poolOffsets with
      | error message => simp [pools] at resolved
      | ok all =>
        simp only [pools] at resolved
        cases instructionEq : resolveItems labels all symbolic.items 0 with
        | error message => simp [instructionEq] at resolved
        | ok instructions =>
          simp only [instructionEq] at resolved
          cases nodeEq : symbolic.nodes.mapM (resolveNode labels) with
          | error message => simp [nodeEq] at resolved
          | ok nodes =>
            simp only [nodeEq] at resolved
            cases callEq : symbolic.calls.mapM (resolveCall labels) with
            | error message => simp [callEq] at resolved
            | ok calls =>
              have same : spec = ⟨instructions, nodes, calls⟩ := by
                simpa [callEq, pure, Except.pure] using resolved.symm
              subst spec
              exact ⟨symbolic, labels, bytes, all, rfl, gathered, pools,
                by simpa only [hi] using instructionEq,
                by simpa only [hn] using nodeEq, by simpa only [hc] using callEq⟩

theorem gatherLabels_bytes (items : List Item) (pc : Nat) (labels output : Labels) (endByte : Nat)
    (h : gatherLabels items pc labels = .ok (output, endByte)) :
    endByte = pc + itemBytes items := by
  induction items generalizing pc labels with
  | nil => cases h; rfl
  | cons item items ih =>
    cases item <;> simp only [gatherLabels] at h
    all_goals split at h
    all_goals try contradiction
    all_goals have tail := ih _ _ h
    all_goals simpa [itemBytes, Nat.add_assoc, Nat.add_comm 4] using tail

theorem gatherLabels_wf (items : List Item) (pc : Nat) (labels output : Labels) (endByte : Nat)
    (wf : labels.WF) (h : gatherLabels items pc labels = .ok (output, endByte)) : output.WF := by
  induction items generalizing pc labels with
  | nil => cases h; exact wf
  | cons item items ih =>
    cases item <;> simp only [gatherLabels] at h
    all_goals split at h
    all_goals try contradiction
    case label.isFalse name _ => exact ih _ _ wf.insert h
    all_goals exact ih _ _ wf h

/-- Label gathering rejects a duplicate before it can overwrite a prior offset. -/
theorem gatherLabels_preserves (items : List Item) (pc : Nat) (labels output : Labels)
    (endByte : Nat) (wf : labels.WF)
    (h : gatherLabels items pc labels = .ok (output, endByte)) (name : Label) (offset : Nat)
    (found : labels[name]? = some offset) : output[name]? = some offset := by
  induction items generalizing pc labels with
  | nil => cases h; exact found
  | cons item items ih =>
    cases item <;> simp only [gatherLabels] at h
    all_goals split at h
    all_goals try contradiction
    case label.isFalse fresh missing =>
      apply ih _ _ wf.insert h
      rw [Std.TreeMap.Raw.getElem?_insert wf]
      split
      · rename_i same
        have same : fresh = name := by simpa using same
        subst fresh
        have present : labels.contains name = true := by
          rw [Std.TreeMap.Raw.contains_eq_isSome_getElem? wf, found]
          rfl
        exact False.elim (missing present)
      · exact found
    all_goals exact ih _ _ wf h found

theorem gatherLabels_mark (beforeItems suffix : List Item) (name : Label)
    (labels : Labels) (endByte : Nat)
    (h : gatherLabels (beforeItems ++ .label name :: suffix) 0 {} = .ok (labels, endByte)) :
    labels[name]? = some (itemBytes beforeItems) := by
  rw [gatherLabels_append] at h
  cases first : gatherLabels beforeItems 0 {} with
  | error message => simp [first, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨middle, byte⟩
    have middleWF := gatherLabels_wf beforeItems 0 {} middle byte .empty first
    have byteEq : byte = itemBytes beforeItems := by simpa using gatherLabels_bytes beforeItems 0 {} middle byte first
    simp only [first, bind, Except.bind, gatherLabels] at h
    split at h
    · contradiction
    · have marked : (middle.insert name byte)[name]? = some byte :=
        Std.TreeMap.Raw.getElem?_insert_self middleWF
      simpa only [byteEq] using gatherLabels_preserves suffix byte (middle.insert name byte)
        labels endByte middleWF.insert h name byte marked

theorem resolveItems_instructions (labels all : Labels) (instructions : List Arm64.Instr) (pc : Nat) :
    resolveItems labels all (instructions.map Item.instruction) pc = .ok instructions := by
  induction instructions generalizing pc with
  | nil => rfl
  | cons instruction instructions ih =>
    simp [resolveItems, resolveItem, ih, bind, Except.bind, pure, Except.pure]

theorem itemBytes_instructions (instructions : List Arm64.Instr) :
    itemBytes (instructions.map Item.instruction) = 4 * instructions.length := by
  induction instructions with
  | nil => rfl
  | cons instruction instructions ih => simp [itemBytes, ih]; omega

theorem resolveItems_length (items : List Item) (pc : Nat) (labels all : Labels)
    (instructions : List Arm64.Instr) (h : resolveItems labels all items pc = .ok instructions) :
    4 * instructions.length = itemBytes items := by
  induction items generalizing pc instructions with
  | nil => cases h; rfl
  | cons item items ih =>
    cases item with
    | label name =>
      have tail : resolveItems labels all items pc = .ok instructions := by
        simpa [resolveItems, resolveItem, bind, Except.bind] using h
      exact ih pc instructions tail
    | instruction instruction =>
      cases resolved : resolveItems labels all items (pc+4) with
      | error message => simp [resolveItems, resolveItem, resolved, bind, Except.bind] at h
      | ok tail =>
        have he : instructions = instruction :: tail := by
          simpa [resolveItems, resolveItem, resolved, bind, Except.bind, pure, Except.pure] using h.symm
        rw [he]
        simp only [List.length_cons, itemBytes]
        have := ih (pc+4) tail resolved
        omega
    | branch link target | branchCond condition target | compareBranch width nonzero reg target =>
      all_goals
        cases relative : relativeLabel labels pc target with
        | error message => simp [resolveItems, resolveItem, relative, bind, Except.bind] at h
        | ok offset =>
          cases resolved : resolveItems labels all items (pc+4) with
          | error message => simp [resolveItems, resolveItem, relative, resolved, bind, Except.bind, pure, Except.pure] at h
          | ok tail =>
            have len : instructions.length = tail.length + 1 := by
              simpa [resolveItems, resolveItem, relative, resolved, bind, Except.bind, pure, Except.pure, Except.map]
                using congrArg (fun result => result.map List.length) h.symm
            simp only [itemBytes]
            have := ih (pc+4) tail resolved
            omega

    | adr reg target =>
      cases relative : relativeLabel all pc target with
      | error message => simp [resolveItems, resolveItem, relative, bind, Except.bind] at h
      | ok offset =>
        cases resolved : resolveItems labels all items (pc+4) with
        | error message => simp [resolveItems, resolveItem, relative, resolved, bind, Except.bind, pure, Except.pure] at h
        | ok tail =>
          have len : instructions.length = tail.length + 1 := by
            simpa [resolveItems, resolveItem, relative, resolved, bind, Except.bind, pure, Except.pure, Except.map]
              using congrArg (fun result => result.map List.length) h.symm
          simp only [itemBytes]
          have := ih (pc+4) tail resolved
          omega

/-- A resolved straight-line slice is identified without evaluating surrounding code. -/
theorem resolved_instruction_slice (image : Image) (labels all : Labels)
    (beforeItems suffix : List Item) (instructions : List Arm64.Instr)
    (h : resolveItems labels all
      (beforeItems ++ instructions.map Item.instruction ++ suffix) 0 = .ok image.intentions) :
    ∃ before after,
      resolveItems labels all beforeItems 0 = .ok before ∧
      resolveItems labels all suffix (itemBytes beforeItems + 4 * instructions.length) = .ok after ∧
      image.intentions = before ++ instructions ++ after ∧ 4 * before.length = itemBytes beforeItems := by
  rw [List.append_assoc, resolveItems_append] at h
  cases first : resolveItems labels all beforeItems 0 with
  | error message => simp [first, bind, Except.bind] at h
  | ok before =>
    simp only [first, bind, Except.bind, Nat.zero_add, resolveItems_append,
      resolveItems_instructions, itemBytes_instructions, pure, Except.pure] at h
    cases last : resolveItems labels all suffix (itemBytes beforeItems + 4 * instructions.length) with
    | error message => simp [last] at h
    | ok after =>
      exact ⟨before, after, rfl, rfl,
        by simpa [last, pure, Except.pure, List.append_assoc] using h.symm,
        resolveItems_length beforeItems 0 labels all before first⟩

#print axioms static_resolution
#print axioms gatherLabels_mark
#print axioms resolved_instruction_slice

end Validator.Lower.FragmentV1.Simulation.Frames
