import S4Homes.R3.TestSupport.Build
import S4Homes.R3.TestSupport.Labels

import S4Homes.R3.Contracts

/-!
[observed] Transport of S3 `Simulation/Statements/Slices.lean` to the
configured executable builder. Only the S4 syntax representation is changed.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved S3 control proof for configured recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)

set_option backward.isDefEq.respectTransparency false

theorem itemBytes_append (first second : List Item) : itemBytes (first++second) = itemBytes first + itemBytes second := by
  induction first with
  | nil => simp [itemBytes]
  | cons item rest ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

def CodeRef (item : Item) (target : Label) : Prop :=
  match item with
  | .branch _ name | .branchCond _ name | .compareBranch _ _ _ name => target = name
  | _ => False

def PoolRef (item : Item) (target : Label) : Prop :=
  match item with
  | .adr _ name => target = name
  | _ => False

def LocalBranches (items : List Item) : Prop :=
  ∀ item ∈ items, ∀ target, CodeRef item target → .label target ∈ items

def PoolReferences (items : List Item) (pools : List FragmentV1Machine.PoolOffset) : Prop :=
  ∀ item ∈ items, ∀ target, PoolRef item target → ∃ pool ∈ pools, pool.name = target

theorem resolveItem_congr (item : Item) (pc : Nat) (code all code' all' : Labels)
    (hc : ∀ target, CodeRef item target → code[target]? = code'[target]?)
    (hp : ∀ target, PoolRef item target → all[target]? = all'[target]?) :
    resolveItem code all pc item = resolveItem code' all' pc item := by
  cases item with
  | label name | instruction instruction => rfl
  | branch link target | branchCond condition target | compareBranch width nonzero reg target =>
    all_goals have he : code.get? target = code'.get? target := hc target rfl
    all_goals simp only [resolveItem, relativeLabel, labelOffset, he]
  | adr reg target =>
    have he : all.get? target = all'.get? target := hp target rfl
    simp only [resolveItem, relativeLabel, labelOffset, he]

theorem resolveItems_congr (items : List Item) (pc : Nat) (code all code' all' : Labels)
    (hc : ∀ item ∈ items, ∀ target, CodeRef item target → code[target]? = code'[target]?)
    (hp : ∀ item ∈ items, ∀ target, PoolRef item target → all[target]? = all'[target]?) :
    resolveItems code all items pc = resolveItems code' all' items pc := by
  induction items generalizing pc with
  | nil => rfl
  | cons item rest ih =>
    rw [resolveItems, resolveItems, resolveItem_congr item pc code all code' all'
      (hc item (by simp)) (hp item (by simp))]
    have hr := ih (hc := fun i hi => hc i (by simp [hi]))
      (hp := fun i hi => hp i (by simp [hi]))
    cases hv : resolveItem code' all' pc item with
    | error e => rfl
    | ok instruction =>
      cases instruction <;> simp only [bind, Except.bind, hr]

theorem resolveItems_split {head tail : List Item} {pc : Nat} {code all : Labels}
    {instructions : List Arm64.Instr}
    (h : resolveItems code all (head++tail) pc = .ok instructions) :
    ∃ first last, resolveItems code all head pc = .ok first ∧
      resolveItems code all tail (pc+itemBytes head) = .ok last ∧ instructions = first++last := by
  rw [resolveItems_append] at h
  cases hh : resolveItems code all head pc with
  | error e => simp [hh, bind, Except.bind] at h
  | ok first =>
    simp only [hh, bind, Except.bind] at h
    cases ht : resolveItems code all tail (pc+itemBytes head) with
    | error e => simp [ht] at h
    | ok last =>
      have he : first++last = instructions := by
        simpa only [ht, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
      exact ⟨first, last, rfl, rfl, he.symm⟩

theorem markedLabel_some {items : List Item} {pc finish : Nat} {initial labels : Labels}
    (hw : initial.WF) (hg : gatherLabels items pc initial = .ok (labels, finish))
    {target : Label} (hm : .label target ∈ items) : ∃ offset, labels[target]? = some offset := by
  obtain ⟨before, after, he⟩ := List.append_of_mem hm
  subst items
  exact ⟨pc+itemBytes before, gatherLabels_locates hw hg⟩

/-- The hypotheses describe only a sublist of a resolved certificate. No
execution, expression-value, or simulation premise is used in this extraction. -/
theorem expressionSlice_of_stream (image : Image) (ctx : Context) (depth : Nat) (expr : Expr)
    (fresh : Nat) (output : BuildState) (before after : List Item) (labels all : Labels)
    (finish : Nat)
    (he : (expression ctx depth expr).run {fresh} = .ok ((), output))
    (hg : gatherLabels (before ++ output.items.reverse ++ after) 0 {} = .ok (labels, finish))
    (hp : withPools labels image.poolOffsets = .ok all)
    (hr : resolveItems labels all (before ++ output.items.reverse ++ after) 0 = .ok image.intentions)
    (hc : LocalBranches output.items.reverse)
    (ha : PoolReferences output.items.reverse image.poolOffsets)
    (hwords : image.codeWords = image.intentions.length) :
    ExpressionSlice image ctx depth expr (itemBytes before)
      (itemBytes before + itemBytes output.items.reverse) := by
  have wholeWF := (gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty hg).1
  have gather : gatherLabels (before ++ (output.items.reverse ++ after)) 0 {} =
      .ok (labels, finish) := by simpa only [List.append_assoc] using hg
  obtain ⟨priorLabels, start, hprior, hrest⟩ := gatherLabels_split gather
  have prior := gatherLabels_properties before 0 {} priorLabels start Std.TreeMap.Raw.WF.empty hprior
  have startEq : start = itemBytes before := by simpa only [Nat.zero_add] using prior.2.1
  obtain ⟨sliceLabels, ending, hslice, hlater⟩ := gatherLabels_split hrest
  have slice := gatherLabels_properties output.items.reverse start priorLabels sliceLabels ending prior.1 hslice
  have later := gatherLabels_properties after ending sliceLabels labels finish slice.1 hlater
  obtain ⟨localLabels, hlocal, localWF, localExt⟩ := gatherLabels_local prior.1 hslice
  have localGlobal : LabelsExtend localLabels labels := labelsExtend_trans localExt later.2.2
  obtain ⟨localAll, hlocalPools, _, _⟩ := withPools_weaken image.poolOffsets localLabels labels all
    localWF wholeWF localGlobal hp
  have localPoolFacts := withPools_properties image.poolOffsets localLabels localAll localWF hlocalPools
  have globalPoolFacts := withPools_properties image.poolOffsets labels all wholeWF hp
  have resolution : resolveItems localLabels localAll output.items.reverse start =
      resolveItems labels all output.items.reverse start := by
    apply resolveItems_congr
    · intro item hm target ht
      obtain ⟨offset, hv⟩ := markedLabel_some Std.TreeMap.Raw.WF.empty hlocal (hc item hm target ht)
      rw [hv, localGlobal target offset hv]
    · intro item hm target ht
      obtain ⟨pool, hm, hname⟩ := ha item hm target ht
      subst target
      rw [localPoolFacts.2.2 pool hm, globalPoolFacts.2.2 pool hm]
  have resolved : resolveItems labels all (before ++ (output.items.reverse ++ after)) 0 =
      .ok image.intentions := by simpa only [List.append_assoc] using hr
  obtain ⟨first, rest, hfirst, hrest, hfull⟩ := resolveItems_split resolved
  obtain ⟨middle, last, hmiddle, hlast, hparts⟩ := resolveItems_split hrest
  have firstLength := resolveItems_length before 0 labels all first hfirst
  have middleLength := resolveItems_length output.items.reverse start labels all middle
    (by simpa only [Nat.zero_add, startEq] using hmiddle)
  have hlocalResolution : resolveItems localLabels localAll output.items.reverse (itemBytes before) = .ok middle := by
    rw [← startEq, resolution]
    simpa only [Nat.zero_add, startEq] using hmiddle
  have instructionsEq : image.intentions = first ++ (middle ++ last) := by rw [hfull, hparts]
  refine ⟨fresh, output, localLabels, localAll, middle, he, ?_, hlocalPools,
    hlocalResolution, ?_, ?_, ?_⟩
  · simpa only [startEq, slice.2.1] using hlocal
  · rw [firstLength]
    omega
  · rw [firstLength, hwords, instructionsEq, List.length_append, List.length_append]
    omega
  · rw [instructionsEq, firstLength]
    simp only [Nat.mul_div_cancel_left _ (by decide : 0 < 4), List.drop_left, List.take_left]

#print axioms expressionSlice_of_stream
end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
