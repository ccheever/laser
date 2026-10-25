import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.FunctionOrigin
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Control

/-!
[inferred] The runtime PC selects the actual symbolic call node. Its
certificate witness retains the full caller tail, actual builder fresh supply
and the surrounding program items.
-- @ref LLP 0002.003#34-producers — connect complete runtime control to the certified call builder.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem itemBytes_append (left right : List Item) :
    itemBytes (left ++ right) = itemBytes left + itemBytes right := by
  induction left with
  | nil => simp only [List.nil_append, itemBytes, Nat.zero_add]
  | cons item rest ih =>
    cases item <;> simp only [List.cons_append, itemBytes, ih, Nat.add_assoc]

theorem except_bind_ok {action : Except ε α} {next : α → Except ε β} {result : β}
    (run : (action >>= next) = .ok result) :
    ∃ value, action = .ok value ∧ next value = .ok result := by
  cases action with
  | error message => cases run
  | ok value => exact ⟨value, rfl, run⟩

theorem resolved_node_fields (labels : Labels) (symbol : SymbolicNode) (node : NodeBoundary)
    (run : resolveNode labels symbol = .ok node) :
    node.function = symbol.function ∧ node.path = symbol.path ∧ node.source = symbol.source ∧
      labels[symbol.startLabel]? = some node.code.startByte := by
  unfold resolveNode at run
  obtain ⟨start, hs, run⟩ := except_bind_ok run
  obtain ⟨finish, _, run⟩ := except_bind_ok run
  obtain ⟨returned, _, run⟩ := except_bind_ok run
  obtain ⟨broken, _, run⟩ := except_bind_ok run
  obtain ⟨continued, _, run⟩ := except_bind_ok run
  split at run
  · cases run
  · have same : node = ⟨symbol.function, symbol.path, symbol.source,
        ⟨start, (finish-start)/4, returned, broken, continued⟩⟩ := (Except.ok.inj run).symm
    rw [same]
    refine ⟨rfl, rfl, rfl, ?_⟩
    cases found : labels[symbol.startLabel]? with
    | none => simp [labelOffset, requireSome, found] at hs
    | some actual =>
      have same : actual = start := by
        simpa only [labelOffset, requireSome, Std.TreeMap.Raw.get?_eq_getElem?, found,
          Except.ok.injEq] using hs
      exact congrArg some same

theorem current_builder (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (site : Site) (tail : List Task)
    (todo : ir.todo = .stmt (.call destinations name args site) :: tail) :
    ∃ symbolic labels bytes all ctx path fresh output before after,
      lowerProgram p image.allocation = .ok symbolic ∧
      gatherLabels symbolic.items 0 {} = .ok (labels, bytes) ∧
      withPools labels image.poolOffsets = .ok all ∧
      resolveItems labels all symbolic.items 0 = .ok image.intentions ∧
      ContextAt p image ir ctx ∧
      (call ctx path ((tail.map ControlContext.point).headD .endFunction) destinations name args).run
        {fresh} = .ok ((), output) ∧
      symbolic.items = before ++ output.items.reverse ++ after ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 (itemBytes before) ∧
      (∀ call ∈ output.calls, call ∈ symbolic.calls) ∧
      symbolic.calls.mapM (resolveCall labels) = .ok image.calls ∧
      ∃ source ∈ ControlContext.function ctx.fn, source.path = path ∧
        source.source = .statement (.call destinations name args site) ∧ source.tail = tail.map ControlContext.point := by
  obtain ⟨symbolic, labels, bytes, all, lowered, gathered, pools, resolved, nodes, calls⟩ :=
    static_resolution p candidate image static
  have lowered : lowerProgram p image.allocation = .ok symbolic := by
    simpa only [static.allocationIdentity] using lowered
  obtain ⟨fn, lookup, source, member, node, nodeMember, function, path, point, matched, pc⟩ :=
    related.completeControl
  have sourceCall : source.source = .statement (.call destinations name args site) := by
    have head := source.head_matches ir.todo matched
    rw [todo] at head
    cases hs : source.source <;> simp [hs, ControlPoint.matches] at head
    exact congrArg ControlPoint.statement head
  have savedTail : source.tail = tail.map ControlContext.point := by
    simp only [ControlContext.Node.matches, sourceCall, todo, List.map_cons,
      ControlContext.point, List.cons.injEq] at matched
    exact matched.2.symm
  obtain ⟨symbol, symbolMember, symbolRun⟩ := mapM_member (resolveNode labels) symbolic.nodes
    image.nodes nodes node nodeMember
  obtain ⟨symbolFunction, symbolPath, symbolPoint, symbolStart⟩ := resolved_node_fields labels symbol node symbolRun
  have symbolCall : symbol.source = .statement (.call destinations name args site) :=
    symbolPoint.symm.trans (point.trans sourceCall)
  obtain ⟨owner, ownerMember, initial, compiled, left, right, ownerRun, owned, whole, globalCalls⟩ :=
    program_owner p image.allocation symbolic lowered symbol symbolMember
  obtain ⟨ctx, built, good⟩ := function_origins p image.allocation owner initial compiled ownerRun
  obtain ⟨ctxFunction, structural, structuralMember, structuralPath, structuralPoint,
    fresh, output, before, after, run, items, localCalls⟩ := good symbol owned destinations name args site symbolCall
  have ctxName : ctx.fn.name = ir.frame.function :=
    ctxFunction.symm.trans (symbolFunction.symm.trans function)
  have ownerName : owner.name = ir.frame.function := built.function ▸ ctxName
  have fnFacts := lookup_function lookup
  have ownerEq : owner = fn := key_injective (·.name) p.functions
    (valid_function_names p static.valid) owner fn ownerMember fnFacts.1 (ownerName.trans fnFacts.2.symm)
  have ctxFn : ctx.fn = fn := built.function.trans ownerEq
  have structuralMember : structural ∈ ControlContext.function fn := ownerEq ▸ structuralMember
  have tails : structural.tail = source.tail := call_tail_unique fn structural source
    structuralMember member (structuralPath.trans (symbolPath.symm.trans path))
    (structuralPoint.trans (symbolPoint.symm.trans point)) destinations name args site
    (structuralPoint.trans symbolCall)
  have frameFunction : ctx.frame.function = ir.frame.function := by
    have found := List.find?_some built.selected
    have same : ctx.frame.function = owner.name := by simpa using found
    exact same.trans ownerName
  have context : ContextAt p image ir ctx := by
    refine ⟨built.program, built.allocationEq, ?_, ctxName,
      List.mem_of_find?_eq_some built.selected, frameFunction, ?_, built.locations⟩
    · simpa only [ctxFn] using lookup
    · simpa only [ownerEq, ctxFn] using built.types
  have wholeItems : symbolic.items = (left ++ before) ++
      .label symbol.startLabel :: (output.items.reverse ++ (after ++ right)) := by
    simp only [whole, items, List.append_assoc, List.cons_append]
  have mark := gatherLabels_mark (left ++ before) (output.items.reverse ++ (after ++ right))
    symbol.startLabel labels bytes (wholeItems ▸ gathered)
  have start : node.code.startByte = itemBytes (left ++ before) := Option.some.inj (symbolStart.symm.trans mark)
  refine ⟨symbolic, labels, bytes, all, ctx, symbol.path, fresh, output,
    (left ++ before) ++ [.label symbol.startLabel], after ++ right,
    lowered, gathered, pools, resolved, context, ?_, ?_, ?_,
    (fun call member => globalCalls call (localCalls call member)), calls,
    source, ctxFn.symm ▸ member, path.symm.trans symbolPath, sourceCall, savedTail⟩
  · simpa only [tails, savedTail] using run
  · simpa only [List.append_assoc, List.singleton_append, List.cons_append, List.nil_append] using wholeItems
  · simpa only [itemBytes_append, itemBytes, Nat.add_zero] using (pc.trans (congrArg
      (fun start => a.imageBase + BitVec.ofNat 64 start) start))

#print axioms resolved_node_fields
#print axioms current_builder
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
