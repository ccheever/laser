import Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.NodeLabels
import Validator.Lower.FragmentV1.Simulation.Frames.Fresh

/-!+[inferred] Recover a nested egress together with the exact end-node PC.
Both offsets are identified with the same gathered return label, so the
existence of an unrelated instruction slice cannot satisfy the location goal.
-- @ref LLP 0002.003#34-producers — locate egress at the actual current end-function boundary.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

private theorem itemBytes_append (xs ys : List Item) :
    itemBytes (xs ++ ys) = itemBytes xs + itemBytes ys := by
  induction xs with
  | nil => simp only [List.nil_append, itemBytes, Nat.zero_add]
  | cons item xs ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

theorem resolveNode_start (labels : Labels) (source : SymbolicNode) (node : NodeBoundary)
    (resolved : resolveNode labels source = .ok node) :
    node.function = source.function ∧ node.source = source.source ∧
      labels[source.startLabel]? = some node.code.startByte := by
  unfold resolveNode at resolved
  cases start : labelOffset labels source.startLabel with
  | error e => simp [start, bind, Except.bind] at resolved
  | ok startByte =>
    cases finish : labelOffset labels source.endLabel with
    | error e => simp [start, finish, bind, Except.bind] at resolved
    | ok endByte =>
      cases returned : labelOffset labels source.returnLabel with
      | error e => simp [start, finish, returned, bind, Except.bind] at resolved
      | ok returnByte =>
        cases broken : labelOffset labels source.breakLabel with
        | error e => simp [start, finish, returned, broken, bind, Except.bind] at resolved
        | ok breakByte =>
          cases continued : labelOffset labels source.continueLabel with
          | error e => simp [start, finish, returned, broken, continued, bind, Except.bind] at resolved
          | ok continueByte =>
            simp only [start, finish, returned, broken, continued, bind, Except.bind] at resolved
            split at resolved
            · contradiction
            · cases resolved
              refine ⟨rfl, rfl, ?_⟩
              cases found : labels[source.startLabel]? with
              | none => simp [labelOffset, requireSome, found] at start
              | some offset =>
                have same : offset = startByte := by
                  simpa only [labelOffset, Std.TreeMap.Raw.get?_eq_getElem?, requireSome,
                    found, Except.ok.injEq] using start
                exact congrArg some same

theorem lowerFunction_marked_egress (p : Program) (allocation : AllocationCandidate)
    (fn : Function) (input output : BuildState) (nonentry : fn.name ≠ p.entry.function)
    (run : (lowerFunction p allocation fn).run input = .ok ((), output)) :
    ∃ layout ∈ allocation.frames, layout.function = fn.name ∧ ∃ previous,
      output.items = (nestedReturn layout).reverse.map Item.instruction ++
        .label (returnLabel fn.name) :: previous := by
  unfold lowerFunction at run
  obtain ⟨layout, found, h1⟩ := run_lift_ok _ _ _ _ run
  obtain ⟨types, _, h2⟩ := run_lift_ok _ _ _ _ h1
  obtain ⟨_, s3, _, h3⟩ := run_bind_ok h2
  have entry : (fn.name == p.entry.function) = false := by simpa using nonentry
  simp only [entry, Bool.false_eq_true, ite_false] at h3
  obtain ⟨_, s4, _, h4⟩ := run_bind_ok h3
  obtain ⟨_, s5, _, h5⟩ := run_bind_ok h4
  obtain ⟨_, s6, _, h6⟩ := run_bind_ok h5
  obtain ⟨_, s7, _, h7⟩ := run_bind_ok h6
  obtain ⟨_, s8, _, h8⟩ := run_bind_ok h7
  obtain ⟨_, s9, marked, h9⟩ := run_bind_ok h8
  obtain ⟨_, s10, added, h10⟩ := run_bind_ok h9
  have markItems : s9.items = .label (returnLabel fn.name) :: s8.items :=
    (congrArg (fun pair => pair.2.items) (Except.ok.inj marked)).symm
  have addItems : s10.items = s9.items :=
    (congrArg (fun pair => pair.2.items) (Except.ok.inj added)).symm
  have tail := nestedReturn_recipe layout s10
  have outputEq : output = {s10 with items := (nestedReturn layout).reverse.map Item.instruction ++ s10.items} :=
    (congrArg Prod.snd (Except.ok.inj (tail.symm.trans h10))).symm
  have selected : allocation.frames.find? (·.function == fn.name) = some layout := by
    cases lookup : allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, lookup] at found
    | some actual =>
      have same : actual = layout := by simpa only [requireSome, lookup, Except.ok.injEq] using found
      exact congrArg some same
  refine ⟨layout, List.mem_of_find?_eq_some selected, ?_, s8.items, ?_⟩
  · simpa using List.find?_some selected
  · rw [outputEq, addItems, markItems]

theorem static_end_egress (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function)
    (lookup : p.function fn.name = .ok fn) (nonentry : fn.name ≠ p.entry.function)
    (node : NodeBoundary) (nodeMember : node ∈ image.nodes)
    (nodeFunction : node.function = fn.name) (nodeSource : node.source = .endFunction) :
    ∃ layout ∈ image.allocation.frames, layout.function = fn.name ∧ ∃ before after,
      image.intentions = before ++ nestedReturn layout ++ after ∧
        node.code.startByte = 4 * before.length := by
  obtain ⟨symbolic, labels, bytes, all, lowered, gathered, _, resolved, nodes, _⟩ :=
    static_resolution p candidate image static
  have lowered' : lowerProgram p image.allocation = .ok symbolic := by
    rw [static.allocationIdentity]
    exact lowered
  obtain ⟨source, sourceMember, sourceResolved⟩ :=
    mapM_member (resolveNode labels) symbolic.nodes image.nodes nodes node nodeMember
  obtain ⟨function, point, start⟩ := resolveNode_start labels source node sourceResolved
  have endLabel := lowerProgram_endLabels p image.allocation symbolic lowered' source sourceMember
    (point.symm.trans nodeSource)
  rw [endLabel, ← function, nodeFunction] at start
  obtain ⟨fresh, output, beforeItems, afterItems, loweredFunction, items, _⟩ :=
    lowerProgram_member lowered' lookup
  have run : (lowerFunction p image.allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (lowerFunction p image.allocation fn).run {fresh} with
    | error message => simp [lowerFunctionState, actual, bind, Except.bind] at loweredFunction
    | ok pair =>
      rcases pair with ⟨value, state⟩
      cases value
      have same : state = output := by
        simpa only [lowerFunctionState, actual, bind, Except.bind, pure, Except.pure,
          Except.ok.injEq] using loweredFunction
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  obtain ⟨layout, member, layoutFunction, previous, suffix⟩ :=
    lowerFunction_marked_egress p image.allocation fn {fresh} output nonentry run
  have whole : symbolic.items = (beforeItems ++ previous.reverse) ++
      .label (returnLabel fn.name) :: (nestedReturn layout).map Item.instruction ++ afterItems := by
    rw [items, suffix]
    simp only [List.reverse_append, List.reverse_cons, List.map_reverse,
      List.reverse_reverse, List.append_assoc, List.singleton_append]
  rw [whole] at gathered resolved
  have marked := gatherLabels_mark (beforeItems ++ previous.reverse)
    ((nestedReturn layout).map Item.instruction ++ afterItems) (returnLabel fn.name)
    labels bytes (by simpa only [List.append_assoc, List.cons_append] using gathered)
  have offset : node.code.startByte = itemBytes (beforeItems ++ previous.reverse) :=
    Option.some.inj (start.symm.trans marked)
  have resolved' : resolveItems labels all
      ((beforeItems ++ previous.reverse ++ [.label (returnLabel fn.name)]) ++
        (nestedReturn layout).map Item.instruction ++ afterItems) 0 = .ok image.intentions := by
    simpa only [List.append_assoc, List.singleton_append, List.cons_append, List.nil_append] using resolved
  obtain ⟨before, after, _, _, instructions, length⟩ := resolved_instruction_slice image labels all
    (beforeItems ++ previous.reverse ++ [.label (returnLabel fn.name)]) afterItems
    (nestedReturn layout) resolved'
  refine ⟨layout, member, layoutFunction, before, after, instructions, ?_⟩
  rw [length, offset]
  simp only [itemBytes_append, itemBytes, Nat.add_zero]

#print axioms static_end_egress
end Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn
