import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Located
import S4Homes.R3.RecipeSyntax

/-!
[inferred] Builder windows retain arbitrary return values, allowing a recipeCall's
argument loop and its generated labels to be split without changing their
fresh supplies. Resolution into instructions uses the original global maps.
-- @ref LLP 0002.003#34-producers — extract every actual setup substream and recipeExpression window.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective mapM_member)
set_option backward.isDefEq.respectTransparency false

def LabelsAt (items : List Item) (start finish : Nat) (code : Labels) : Prop :=
  ∃ initial final, initial.WF ∧ gatherLabels items start initial = .ok (final,finish) ∧ Simulation.Expressions.Submap final code

def ActionSliceAt (image : Image) (code all : Labels) (action : Build Unit) (start finish : Nat) : Prop :=
  ∃ (fresh : Nat) (output : BuildState) (instructions : List Arm64.Instr),
    action.run {fresh} = .ok ((),output) ∧ LabelsAt output.items.reverse start finish code ∧
    withPools code image.poolOffsets = .ok all ∧
    resolveItems code all output.items.reverse start = .ok instructions ∧
    start % 4 = 0 ∧ start+4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (start/4)).take instructions.length = instructions

def Window (whole : BuildState) (action : Build α) (start finish : Nat) : Prop :=
  ∃ fresh value output before after,
    action.run {fresh} = .ok (value, output) ∧
    whole.items = before ++ output.items.reverse ++ after ∧
    start = itemBytes before ∧ finish = start + itemBytes output.items.reverse ∧
    (∀ node ∈ output.nodes, node ∈ whole.nodes) ∧
    (∀ recipeCall ∈ output.calls, recipeCall ∈ whole.calls)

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
      fun recipeCall member => calls recipeCall (outputCalls ▸ List.mem_append_right _ member)⟩,
    ⟨middleState.fresh, result, right, before ++ left.items.reverse, after,
      rightRun, ?_, ?_, ?_,
      fun node member => nodes node (outputNodes ▸ List.mem_append_left _ member),
      fun recipeCall member => calls recipeCall (outputCalls ▸ List.mem_append_left _ member)⟩⟩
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
    ActionSliceAt image labels all action start finish := by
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
      have submap : Simulation.Expressions.Submap final labels :=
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
  have hfinish := gatherLabels_bytes [item] start initial final finish hg
  have hsize := resolveItems_length [item] start code all [instruction] hresolve
  change 4 = itemBytes [item] at hsize
  exact ⟨by omega,ha,by simpa using hn,hs⟩
theorem ActionSliceAt.code (image : Image) (labels all : Labels) (action : Build Unit)
    (start finish : Nat) (code : List Arm64.Instr)
    (recipe : R3.ActionCode action code)
    (slice : ActionSliceAt image labels all action start finish) :
    finish = start + 4*code.length ∧ start % 4 = 0 ∧
      start + 4*code.length ≤ 4*image.codeWords ∧
      (image.intentions.drop (start/4)).take code.length = code := by
  obtain ⟨fresh, output, instructions, run, gathered, pools, resolved, align, bound, located⟩ := slice
  rw [recipe] at run
  have eq := congrArg Prod.snd (Except.ok.inj run)
  dsimp only at eq
  subst output
  obtain ⟨initial, final, wf, gathered, submap⟩ := gathered
  simp only [List.append_nil, ← List.map_reverse, List.reverse_reverse] at gathered resolved
  have gathered' : Certificate.gatherLabels (code.map Certificate.Item.instruction) start initial = .ok (final,finish) := by
    simpa only [← gatherLabels_transport, List.map_map, Function.comp_def, toS3Item] using gathered
  have finishEq := (Simulation.Expressions.gather_instructions code start initial final finish gathered').2
  have resolved' : Certificate.resolveItems labels all (code.map Certificate.Item.instruction) start = .ok instructions := by
    simpa only [← resolveItems_transport, List.map_map, Function.comp_def, toS3Item] using resolved
  rw [Simulation.Expressions.resolve_instructions] at resolved'
  cases resolved'
  exact ⟨finishEq, align, bound, located⟩

#print axioms window_bind
#print axioms window_resolved
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
