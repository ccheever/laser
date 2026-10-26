import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Window

/-!
[inferred] A locally closed item stream can drop labels collected before it.
All branch targets are defined in the stream; ADR targets name image pools.
-- @ref LLP 0002.003#118-s4-the-route — reset the recipeExpression label collector without changing resolved instructions.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Expressions (Submap)
open Simulation.Frames.CallEntry (addPools pool_label)
set_option backward.isDefEq.respectTransparency false

def LocalRefs (pools : List Name) (items : List Item) : Prop :=
  ∀ item ∈ items, match item with
    | .branch _ target | .branchCond _ target | .compareBranch _ _ _ target => .label target ∈ items
    | .adr _ target => target ∈ pools
    | _ => True

theorem withPools_eq (labels : Labels) (pools : List FragmentV1Machine.PoolOffset) :
    withPools labels pools = addPools labels pools := by
  change Certificate.withPools labels pools = _
  exact Simulation.Frames.CallEntry.withPools_eq labels pools

theorem submap_insert (small big : Labels) (sw : small.WF) (bw : big.WF)
    (sub : Submap small big) (name : Label) (value : Nat) :
    Submap (small.insert name value) (big.insert name value) := by
  intro key n found
  rw [Std.TreeMap.Raw.getElem?_insert sw] at found
  rw [Std.TreeMap.Raw.getElem?_insert bw]
  split at found <;> split <;> simp_all
  exact sub key n found

theorem missing_of_submap (small big : Labels) (sw : small.WF) (bw : big.WF)
    (sub : Submap small big) (name : Label) (missing : big.contains name = false) :
    small.contains name = false := by
  rw [Std.TreeMap.Raw.contains_eq_isSome_getElem? sw]
  cases found : small[name]? with
  | none => rfl
  | some value =>
    have present := sub name value found
    rw [Std.TreeMap.Raw.contains_eq_isSome_getElem? bw, present] at missing
    cases missing

theorem gather_shrink (items : List Item) (pc : Nat) (small big output : Labels) (finish : Nat)
    (sw : small.WF) (bw : big.WF) (sub : Submap small big)
    (run : gatherLabels items pc big = .ok (output, finish)) :
    ∃ smallOutput, gatherLabels items pc small = .ok (smallOutput, finish) ∧ smallOutput.WF ∧ Submap smallOutput output := by
  induction items generalizing pc small big with
  | nil => cases run; exact ⟨small, rfl, sw, sub⟩
  | cons item items ih =>
    cases item with
    | label name =>
      simp only [gatherLabels] at run ⊢
      split at run
      · cases run
      · rename_i missing
        have absent := missing_of_submap small big sw bw sub name (Bool.eq_false_iff.mpr missing)
        rw [absent]
        exact ih pc (small.insert name pc) (big.insert name pc) sw.insert bw.insert
          (submap_insert small big sw bw sub name pc) run
    | instruction i | branch link target | branchCond cond target | compareBranch width nz r target | adr r target =>
      all_goals
        simp only [gatherLabels] at run ⊢
        split at run
        · rename_i bound
          rw [if_pos bound]
          exact ih (pc+4) small big sw bw sub run
        · cases run

theorem gathered_label (items : List Item) (pc : Nat) (initial output : Labels) (finish : Nat)
    (wf : initial.WF) (run : gatherLabels items pc initial = .ok (output, finish))
    (name : Label) (member : Item.label name ∈ items) : ∃ offset, output[name]? = some offset := by
  induction items generalizing pc initial with
  | nil => cases member
  | cons item items ih =>
    cases item with
    | label first =>
      simp only [gatherLabels] at run
      split at run
      · cases run
      · rcases List.mem_cons.mp member with eq | later
        · cases eq
          exact ⟨pc, gatherLabels_preserves items pc (initial.insert name pc) output finish wf.insert run name pc
            (Std.TreeMap.Raw.getElem?_insert_self wf)⟩
        · exact ih pc (initial.insert first pc) wf.insert run later
    | instruction i | branch link target | branchCond cond target | compareBranch width nz r target | adr r target =>
      all_goals
        have later : Item.label name ∈ items := by simpa only [List.mem_cons, reduceCtorEq, false_or] using member
        simp only [gatherLabels] at run
        split at run
        · exact ih (pc+4) initial wf run later
        · cases run

theorem addPools_shrink (pools : List FragmentV1Machine.PoolOffset) (small big output : Labels)
    (sw : small.WF) (bw : big.WF) (sub : Submap small big)
    (run : addPools big pools = .ok output) :
    ∃ smallOutput, addPools small pools = .ok smallOutput ∧ smallOutput.WF ∧ Submap smallOutput output := by
  induction pools generalizing small big with
  | nil => cases run; exact ⟨small, rfl, sw, sub⟩
  | cons pool pools ih =>
    simp only [addPools] at run ⊢
    split at run
    · cases run
    · rename_i missing
      have absent := missing_of_submap small big sw bw sub pool.name (Bool.eq_false_iff.mpr missing)
      rw [absent]
      exact ih (small.insert pool.name pool.offset) (big.insert pool.name pool.offset) sw.insert bw.insert
        (submap_insert small big sw bw sub pool.name pool.offset) run

theorem resolveItems_congr (items : List Item) (code all otherCode otherAll : Labels)
    (agree : ∀ item ∈ items, ∀ pc,
      resolveItem code all pc item = resolveItem otherCode otherAll pc item) (pc : Nat) :
    resolveItems code all items pc = resolveItems otherCode otherAll items pc := by
  induction items generalizing pc with
  | nil => rfl
  | cons item rest ih =>
    simp only [resolveItems]
    rw [agree item (by simp)]
    cases resolved : resolveItem otherCode otherAll pc item with
    | error e => rfl
    | ok value =>
      cases value with
      | none => exact ih (fun item hm => agree item (List.mem_cons_of_mem _ hm)) pc
      | some instruction =>
        simp only [bind, Except.bind]
        rw [ih (fun item hm => agree item (List.mem_cons_of_mem _ hm)) (pc+4)]

theorem closed_slice (image : Image) (labels all : Labels) (action : Build Unit) (start finish : Nat)
    (wf : labels.WF) (slice : ActionSliceAt image labels all action start finish)
    (closed : ∀ fresh output, action.run {fresh} = .ok ((), output) →
      LocalRefs (image.poolOffsets.map (·.name)) output.items.reverse) :
    ∃ fresh output codeLabels localAll instructions,
      action.run {fresh} = .ok ((), output) ∧
      gatherLabels output.items.reverse start {} = .ok (codeLabels, finish) ∧
      withPools codeLabels image.poolOffsets = .ok localAll ∧
      resolveItems codeLabels localAll output.items.reverse start = .ok instructions ∧
      start % 4 = 0 ∧ start + 4*instructions.length ≤ 4*image.codeWords ∧
      (image.intentions.drop (start/4)).take instructions.length = instructions := by
  obtain ⟨fresh, output, instructions, run, gathered, pools, resolved, aligned, bound, located⟩ := slice
  obtain ⟨initial, final, initialWF, gathered, finalSub⟩ := gathered
  obtain ⟨smallOutput, localRun, localWF, localSub⟩ := gather_shrink output.items.reverse start {} initial final finish
    .empty initialWF (by intro key value h; cases h) gathered
  have sub : Submap smallOutput labels := localSub.trans finalSub
  obtain ⟨localAll, localPools, _, _⟩ := addPools_shrink image.poolOffsets smallOutput labels all localWF wf sub
    (by simpa only [← withPools_eq] using pools)
  have localPools : withPools smallOutput image.poolOffsets = .ok localAll := by
    simpa only [withPools_eq] using localPools
  have refs := closed fresh output run
  have codeLookup (target : Label) (member : Item.label target ∈ output.items.reverse) :
      labelOffset smallOutput target = labelOffset labels target := by
    obtain ⟨offset, found⟩ := gathered_label output.items.reverse start {} smallOutput finish .empty localRun target member
    have other := sub target offset found
    simp only [labelOffset, requireSome, Std.TreeMap.Raw.get?_eq_getElem?, found, other]
  have poolLookup (target : Label) (member : target ∈ image.poolOffsets.map (·.name)) :
      labelOffset localAll target = labelOffset all target := by
    obtain ⟨pool, poolMember, name⟩ := List.mem_map.mp member
    subst target
    have left := pool_label smallOutput image.poolOffsets localAll localWF localPools pool poolMember
    have right := pool_label labels image.poolOffsets all wf pools pool poolMember
    simp only [labelOffset, requireSome, Std.TreeMap.Raw.get?_eq_getElem?, left, right]
  have same := resolveItems_congr output.items.reverse smallOutput localAll labels all (by
    intro item member pc
    have scope := refs item member
    cases item with
    | label name | instruction i => all_goals rfl
    | branch link target | branchCond cond target | compareBranch width nz r target =>
      all_goals simp only [resolveItem, relativeLabel, codeLookup target scope]
    | adr r target => simp only [resolveItem, relativeLabel, poolLookup target scope]) start
  exact ⟨fresh, output, smallOutput, localAll, instructions, run, localRun, localPools,
    same.trans resolved, aligned, bound, located⟩

#print axioms closed_slice
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
