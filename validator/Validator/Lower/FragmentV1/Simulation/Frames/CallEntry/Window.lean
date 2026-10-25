import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Located
import Validator.Lower.FragmentV1.Simulation.Expressions.SiblingSlices

/-!
[inferred] Builder windows retain arbitrary return values, allowing a call's
argument loop and its generated labels to be split without changing their
fresh supplies. Resolution into instructions uses the original global maps.
-- @ref LLP 0002.003#34-producers — extract every actual setup substream and expression window.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

def Window (whole : BuildState) (action : Build α) (start finish : Nat) : Prop :=
  ∃ fresh value output before after,
    action.run {fresh} = .ok (value, output) ∧
    whole.items = before ++ output.items.reverse ++ after ∧
    start = itemBytes before ∧ finish = start + itemBytes output.items.reverse ∧
    (∀ node ∈ output.nodes, node ∈ whole.nodes) ∧
    (∀ call ∈ output.calls, call ∈ whole.calls)

theorem window_bind (whole : BuildState) (action : Build α) (next : α → Build β)
    (ha : Tail action) (hb : ∀ value, Tail (next value)) (start finish : Nat)
    (window : Window whole (action >>= next) start finish) :
    ∃ value middle, Window whole action start middle ∧ Window whole (next value) middle finish := by
  obtain ⟨fresh, result, output, before, after, run, items, startEq, finishEq, nodes, calls⟩ := window
  obtain ⟨value, middleState, first, last⟩ := run_bind_ok run
  obtain ⟨left, leftRun, leftEq⟩ := isolate ha first
  obtain ⟨right, rightRun, rightEq⟩ := isolate (hb value) last
  have leftItems : middleState.items.reverse = left.items.reverse := by
    simp only [leftEq, appendTail, List.append_nil]
  have outputItems : output.items.reverse = left.items.reverse ++ right.items.reverse := by
    simp only [rightEq, appendTail, List.reverse_append, leftItems]
  have outputNodes : output.nodes = right.nodes ++ left.nodes := by
    simp only [rightEq, leftEq, appendTail, List.append_nil]
  have outputCalls : output.calls = right.calls ++ left.calls := by
    simp only [rightEq, leftEq, appendTail, List.append_nil]
  let middle := start + itemBytes left.items.reverse
  refine ⟨value, middle,
    ⟨fresh, value, left, before, right.items.reverse ++ after, leftRun, ?_, startEq, rfl,
      fun node member => nodes node (outputNodes ▸ List.mem_append_right _ member),
      fun call member => calls call (outputCalls ▸ List.mem_append_right _ member)⟩,
    ⟨middleState.fresh, result, right, before ++ left.items.reverse, after,
      rightRun, ?_, ?_, ?_,
      fun node member => nodes node (outputNodes ▸ List.mem_append_left _ member),
      fun call member => calls call (outputCalls ▸ List.mem_append_left _ member)⟩⟩
  · simp only [items, outputItems, List.append_assoc]
  · simp only [items, outputItems, List.append_assoc]
  · simp only [middle, startEq, itemBytes_append]
  · simp only [finishEq, outputItems, itemBytes_append, middle, Nat.add_assoc]

theorem window_lift (whole : BuildState) (action : LowerM α) (next : α → Build β)
    (start finish : Nat) (window : Window whole (monadLift action >>= next) start finish) :
    ∃ value, action = .ok value ∧ Window whole (next value) start finish := by
  obtain ⟨fresh, result, output, before, after, run, items, hs, hf, nodes, calls⟩ := window
  obtain ⟨value, found, run⟩ := run_lift_ok _ _ _ _ run
  exact ⟨value, found, fresh, result, output, before, after, run, items, hs, hf, nodes, calls⟩

theorem window_resolved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (action : Build Unit) (start finish : Nat) (window : Window whole action start finish) :
    Expressions.ActionSliceAt image labels all action start finish := by
  obtain ⟨fresh, value, output, before, after, run, items, startEq, finishEq, _, _⟩ := window
  cases value
  rw [items, List.append_assoc, gatherLabels_append] at gathered
  cases hg1 : gatherLabels before 0 {} with
  | error message => simp [hg1, bind, Except.bind] at gathered
  | ok pair =>
    rcases pair with ⟨initial, leftEnd⟩
    have startAt : leftEnd = start := by
      simpa only [startEq, Nat.zero_add] using gatherLabels_bytes before 0 {} initial leftEnd hg1
    subst leftEnd
    simp only [hg1, bind, Except.bind, gatherLabels_append] at gathered
    cases hg2 : gatherLabels output.items.reverse start initial with
    | error message => simp [hg2, bind, Except.bind] at gathered
    | ok pair =>
      rcases pair with ⟨final, middle⟩
      have endAt : middle = finish := by
        simpa only [finishEq] using gatherLabels_bytes output.items.reverse start initial final middle hg2
      subst middle
      have last : gatherLabels after finish final = .ok (labels, bytes) := by
        simpa only [hg2, bind, Except.bind] using gathered
      have initialWF := gatherLabels_wf before 0 {} initial start .empty hg1
      have finalWF := gatherLabels_wf output.items.reverse start initial final finish initialWF hg2
      have submap : Expressions.Submap final labels :=
        fun name offset found => gatherLabels_preserves after finish final labels bytes finalWF last name offset found
      rw [items, List.append_assoc, resolveItems_append] at resolved
      cases hr1 : resolveItems labels all before 0 with
      | error message => simp [hr1, bind, Except.bind] at resolved
      | ok prefixCode =>
        have startBytes : 4 * prefixCode.length = start :=
          (resolveItems_length before 0 labels all prefixCode hr1).trans startEq.symm
        simp only [hr1, bind, Except.bind, Nat.zero_add, ← startEq, resolveItems_append] at resolved
        cases hr2 : resolveItems labels all output.items.reverse start with
        | error message => simp [hr2, bind, Except.bind] at resolved
        | ok code =>
          have codeBytes := resolveItems_length output.items.reverse start labels all code hr2
          have finishBytes : finish = start + 4 * code.length := by rw [finishEq, codeBytes]
          rw [hr2, ← finishEq] at resolved
          cases hr3 : resolveItems labels all after finish with
          | error message => simp [hr3, bind, Except.bind] at resolved
          | ok suffixCode =>
            have allCode : image.intentions = prefixCode ++ code ++ suffixCode := by
              simpa only [hr3, bind, Except.bind, pure, Except.pure, Except.ok.injEq,
                List.append_assoc] using resolved.symm
            refine ⟨fresh, output, code, run, ⟨initial, final, initialWF, hg2, submap⟩,
              pools, hr2, ?_, ?_, ?_⟩
            · omega
            · have lengths := congrArg List.length allCode
              have codeWords := static.placement.2.1
              simp only [List.length_append] at lengths
              omega
            · simp [allCode, List.append_assoc, show start / 4 = prefixCode.length by omega]

#print axioms window_bind
#print axioms window_resolved
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
