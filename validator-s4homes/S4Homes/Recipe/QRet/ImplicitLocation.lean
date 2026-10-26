import S4Homes.Recipe.QRet.EndLabels
import S4Homes.Recipe.QRet.Contracts
import Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.Egress

/-!
[observed] Adapted from S3 ImplicitReturn/Egress. The actual configured
compiler trace supplies the stream; resolver facts transport through
ResolverTransport, and the function prologue has one fewer zero-block bind.
-- @ref LLP 0002.003#118-s4-the-route — locate the unchanged egress after dropping the zero prefix.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
set_option backward.isDefEq.respectTransparency false

private theorem itemBytes_append (xs ys : List Encode.Item) :
    itemBytes (xs ++ ys) = itemBytes xs + itemBytes ys := by
  induction xs with
  | nil => simp only [List.nil_append, itemBytes, Nat.zero_add]
  | cons item xs ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

theorem lowerFunction_marked_egress (p : Program) (allocation : AllocationCandidate)
    (fn : Function) (input output : BuildState) (nonentry : fn.name ≠ p.entry.function)
    (run : (S4Homes.recipeFunction atomicWide p allocation fn).run input = .ok ((), output)) :
    ∃ layout ∈ allocation.frames, layout.function = fn.name ∧ ∃ previous,
      output.items = (nestedReturn layout).reverse.map Encode.Item.instruction ++
        .label (returnLabel fn.name) :: previous := by
  unfold S4Homes.recipeFunction at run
  obtain ⟨layout, found, h1⟩ := run_lift_ok _ _ _ _ run
  obtain ⟨types, _, h2⟩ := run_lift_ok _ _ _ _ h1
  obtain ⟨_, s3, _, h3⟩ := run_bind_ok h2
  have entry : (fn.name == p.entry.function) = false := by simpa using nonentry
  simp only [entry, Bool.false_eq_true, ite_false] at h3
  obtain ⟨_, s4, _, h4⟩ := run_bind_ok h3
  obtain ⟨_, s5, _, h5⟩ := run_bind_ok h4
  obtain ⟨_, s6, _, h6⟩ := run_bind_ok h5
  obtain ⟨_, s7, marked, h7⟩ := run_bind_ok h6
  obtain ⟨_, s8, added, h8⟩ := run_bind_ok h7
  have markItems : s7.items = .label (returnLabel fn.name) :: s6.items :=
    (congrArg (fun pair => pair.2.items) (Except.ok.inj marked)).symm
  have addItems : s8.items = s7.items :=
    (congrArg (fun pair => pair.2.items) (Except.ok.inj added)).symm
  have tail := nestedReturn_recipe layout s8
  have outputEq : output = {s8 with items := (nestedReturn layout).reverse.map Encode.Item.instruction ++ s8.items} :=
    (congrArg Prod.snd (Except.ok.inj (tail.symm.trans h8))).symm
  have selected : allocation.frames.find? (·.function == fn.name) = some layout := by
    cases lookup : allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, lookup] at found
    | some actual =>
      have same : actual = layout := by simpa only [requireSome, lookup, Except.ok.injEq] using found
      exact congrArg some same
  refine ⟨layout, List.mem_of_find?_eq_some selected, ?_, s6.items, ?_⟩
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
  obtain ⟨symbolic, labels, bytes, all, lowered, gathered, resolved, nodes, _⟩ :=
    static_resolution static
  obtain ⟨source, sourceMember, sourceResolved⟩ :=
    Simulation.Frames.mapM_member (resolveNode labels) symbolic.nodes image.nodes nodes node nodeMember
  obtain ⟨function, point, start⟩ := Simulation.Frames.ImplicitReturn.resolveNode_start labels (toS3Node source) node
      (by simpa only [resolveNode_transport] using sourceResolved)
  simp only [toS3Node] at function point start
  have endLabel := lowerProgram_endLabels atomicWide p image.allocation symbolic lowered source sourceMember
    (point.symm.trans nodeSource)
  rw [endLabel, ← function, nodeFunction] at start
  obtain ⟨fresh, output, beforeItems, afterItems, loweredFunction, items, _⟩ :=
    recipeProgram_member lowered lookup
  have run : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} with
    | error message => simp [S4Homes.recipeFunctionState, actual, bind, Except.bind] at loweredFunction
    | ok pair =>
      rcases pair with ⟨value, state⟩
      cases value
      have same : state = output := by
        simpa only [S4Homes.recipeFunctionState, actual, bind, Except.bind, pure, Except.pure,
          Except.ok.injEq] using loweredFunction
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  obtain ⟨layout, member, layoutFunction, previous, suffix⟩ :=
    lowerFunction_marked_egress p image.allocation fn {fresh} output nonentry run
  have whole : symbolic.items = (beforeItems ++ previous.reverse) ++
      .label (returnLabel fn.name) :: (nestedReturn layout).map Encode.Item.instruction ++ afterItems := by
    rw [items, suffix]
    simp only [List.reverse_append, List.reverse_cons, List.map_reverse,
      List.reverse_reverse, List.append_assoc, List.singleton_append]
  rw [whole] at gathered resolved
  have marked := gatherLabels_mark (beforeItems ++ previous.reverse)
    ((nestedReturn layout).map Encode.Item.instruction ++ afterItems) (returnLabel fn.name)
    labels bytes (by simpa only [List.append_assoc, List.cons_append] using gathered)
  have offset : node.code.startByte = itemBytes (beforeItems ++ previous.reverse) :=
    Option.some.inj (start.symm.trans marked)
  have resolved' : resolveItems labels all
      ((beforeItems ++ previous.reverse ++ [.label (returnLabel fn.name)]) ++
        (nestedReturn layout).map Encode.Item.instruction ++ afterItems) 0 = .ok image.intentions := by
    simpa only [List.append_assoc, List.singleton_append, List.cons_append, List.nil_append] using resolved
  obtain ⟨before, after, instructions, length⟩ := resolved_instruction_slice image labels all
    (beforeItems ++ previous.reverse ++ [.label (returnLabel fn.name)]) afterItems
    (nestedReturn layout) resolved'
  refine ⟨layout, member, layoutFunction, before, after, instructions, ?_⟩
  rw [length, offset]
  simp only [itemBytes_append, itemBytes, Nat.add_zero]

#print axioms static_end_egress
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
