import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.NodeCoverage

/-!
[inferred] Reactivating caller data requires an existing complete control
context at a ghost PC, even before its result-copy stream has finished.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain complete source continuations during caller reactivation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] HasNode Certificate.expression Certificate.statement

theorem function_has_source (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn) :
    HasNode fn.name source (lowerFunction p allocation fn) := by
  unfold lowerFunction
  apply hasNode_right; intro layout
  apply hasNode_right; intro types
  dsimp only
  let ctx := Context.mk p allocation fn layout types
    (layout.homes.foldl (fun map h => map.insert h.name h) {})
  rcases List.mem_append.mp member with body | finish
  · have child := statement_has_source ctx fn.body [] []
      (Exits.mk (returnLabel fn.name) (returnLabel fn.name) (returnLabel fn.name)) .endFunction source body
    repeat' first
      | exact child
      | (apply hasNode_left child; intro _;
          repeat' first
            | exact tail_pure _
            | exact tail_emit _
            | exact tail_addNode _ _ _ _ _ _
            | exact tail_slot _ _ _ _
            | exact tail_memoryAt _ _ _ _ _
            | exact tail_error _
            | refine tail_bind _ _ ?_ (fun _ => ?_)
            | apply tail_if
            | (apply tail_forIn; intro _ _)
            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
            | (dsimp only; split))
      | (apply hasNode_right; intro _)
      | (refine hasNode_if _ _ _ _ _ ?_ ?_)
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finish
    rw [same]
    repeat' first
      | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
          repeat' first
            | exact tail_pure _
            | exact tail_emit _
            | exact tail_slot _ _ _ _
            | exact tail_memoryAt _ _ _ _ _
            | exact tail_error _
            | refine tail_bind _ _ ?_ (fun _ => ?_)
            | apply tail_if
            | (apply tail_forIn; intro _ _)
            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
            | (dsimp only; split))
      | (apply hasNode_right; intro _)
      | (refine hasNode_if _ _ _ _ _ ?_ ?_)

theorem except_bind_ok {action : Except ε α} {next : α → Except ε β} {result : β}
    (run : (action >>= next) = .ok result) : ∃ value, action = .ok value ∧ next value = .ok result := by
  cases action with
  | error e => cases run
  | ok value => exact ⟨value, rfl, run⟩

theorem mapM_result (f : α → Except ε β) (xs : List α) (ys : List β)
    (run : xs.mapM f = .ok ys) (x : α) (member : x ∈ xs) : ∃ y ∈ ys, f x = .ok y := by
  induction xs generalizing ys with
  | nil => cases member
  | cons head xs ih =>
    rw [List.mapM_cons] at run
    obtain ⟨value, first, rest⟩ := except_bind_ok run
    obtain ⟨tail, last, same⟩ := except_bind_ok rest
    have same : ys = value :: tail := (Except.ok.inj same).symm
    rw [same]
    rcases List.mem_cons.mp member with rfl | tailMember
    · exact ⟨value, List.mem_cons_self, first⟩
    · obtain ⟨other, otherMember, otherRun⟩ := ih tail last tailMember
      exact ⟨other, List.mem_cons_of_mem _ otherMember, otherRun⟩

theorem resolved_node_metadata (labels : Labels) (source : SymbolicNode) (node : NodeBoundary)
    (run : resolveNode labels source = .ok node) :
    node.function = source.function ∧ node.path = source.path ∧ node.source = source.source := by
  unfold resolveNode at run
  obtain ⟨start, _, h1⟩ := except_bind_ok run
  obtain ⟨finish, _, h2⟩ := except_bind_ok h1
  obtain ⟨returned, _, h3⟩ := except_bind_ok h2
  obtain ⟨broken, _, h4⟩ := except_bind_ok h3
  obtain ⟨continued, _, h5⟩ := except_bind_ok h4
  split at h5
  · cases h5
  · cases h5
    exact ⟨rfl, rfl, rfl⟩

theorem static_source_node (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (ir : Config) (fn : Function)
    (lookup : p.function ir.frame.function = .ok fn)
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧
      node.path = source.path ∧ node.source = source.source := by
  obtain ⟨symbolic, labels, _, _, lowered, _, _, _, nodes, _⟩ := static_resolution p candidate image static
  obtain ⟨fresh, output, _, _, functionRun, _, functionNodes, _⟩ := lowerProgram_member lowered lookup
  have run : (lowerFunction p candidate fn).run {fresh} = .ok ((), output) := by
    cases actual : (lowerFunction p candidate fn).run {fresh} with
    | error e => simp [lowerFunctionState, actual, bind, Except.bind] at functionRun
    | ok pair =>
      rcases pair with ⟨unitValue, state⟩
      cases unitValue
      have same : state = output := by
        simpa [lowerFunctionState, actual, bind, Except.bind, pure, Except.pure] using functionRun
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  have covered := function_has_source p candidate fn source member
  unfold HasNode at covered
  obtain ⟨symbolicNode, symbolicMember, function, path, sourceEq⟩ := covered {fresh} () output run
  obtain ⟨node, nodeMember, nodeRun⟩ := mapM_result (resolveNode labels) symbolic.nodes image.nodes nodes
    symbolicNode (functionNodes symbolicNode symbolicMember)
  have fields := resolved_node_metadata labels symbolicNode node nodeRun
  exact ⟨node, nodeMember, fields.1.trans (function.trans (lookup_function lookup).2),
    fields.2.1.trans path, fields.2.2.trans sourceEq⟩

theorem resumed_control_ghost (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (caller : Caller) (rest : List Caller)
    (callers : ir.callers = caller :: rest) :
    ∃ pc, ControlContext.Current p image a (resumed ir caller rest) (withPC t pc) := by
  have suspended := related.suspendedControl
  rw [callers] at suspended
  obtain ⟨fn, lookup, source, member, destinations, args, location, call, _, tail, _⟩ := suspended
  obtain ⟨target, targetMember, matched⟩ := caller_continuation_node fn source member destinations
    ir.frame.function args location call caller.rest tail
  obtain ⟨node, nodeMember, function, path, sourceEq⟩ := static_source_node p candidate image static
    (resumed ir caller rest) fn lookup target targetMember
  exact ⟨a.imageBase + BitVec.ofNat 64 node.code.startByte,
    fn, lookup, target, targetMember, node, nodeMember, function, path, sourceEq, matched, rfl⟩

#print axioms static_source_node
#print axioms resumed_control_ghost
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
