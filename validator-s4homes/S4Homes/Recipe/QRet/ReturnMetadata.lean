import S4Homes.Recipe.QRet.ReturnSlices
import S4Homes.Recipe.QRet.RowStream
import S4Homes.Recipe.QRet.ImplicitLocation
import Validator.Lower.FragmentV1.Simulation.Frames.ExplicitReturn.Metadata

/-!
[observed] S3 explicit-return metadata argument, using the actual configured
stream and its configured return-node origins and egress.
-- @ref LLP 0002.003#118-s4-the-route — connect configured return PCs to exact recipeExpression/result/egress slices.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc _root_.Validator.Lower.FragmentV1.Recipe RowSyntax
open Encode (Item Label)
open Simulation.Frames (mapM_member valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 1000000

theorem static_resolution (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : QRet.Static p candidate image) :
    ∃ symbolic labels bytes all,
      recipeProgram atomicWide p image.allocation = .ok symbolic ∧
      gatherLabels symbolic.items 0 {} = .ok (labels,bytes) ∧
      withPools labels image.poolOffsets = .ok all ∧
      resolveItems labels all symbolic.items 0 = .ok image.intentions ∧
      symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes ∧
      symbolic.calls.mapM (resolveCall labels) = .ok image.calls := by
  obtain ⟨stream, lowered⟩ := RowSyntax.static_stream h
  exact ⟨stream.symbolic, stream.labels, stream.endByte, stream.allLabels, lowered,
    stream.gathered, stream.pools, stream.instructions, stream.nodes, stream.calls⟩

theorem lowerFunction_egress_label (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (input output : BuildState) (nonentry : fn.name ≠ p.entry.function)
    (run : (recipeFunction atomicWide p allocation fn).run input = .ok ((),output)) :
    ∃ layout ∈ allocation.frames, layout.function = fn.name ∧ ∃ previous,
      output.items.reverse = previous ++ .label (returnLabel fn.name) :: (nestedReturn layout).map Item.instruction := by
  obtain ⟨layout, member, name, previous, shape⟩ :=
    QRet.lowerFunction_marked_egress p allocation fn input output nonentry run
  exact ⟨layout, member, name, previous.reverse, by simp [shape]⟩

theorem layout_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (first second : FunctionFrame)
    (hf : first ∈ image.allocation.frames) (hs : second ∈ image.allocation.frames)
    (same : first.function = second.function) : first = second := by
  exact key_injective (·.function) image.allocation.frames
    (by rw [static.allocation.1]; exact valid_function_names p static.valid) first second hf hs same

theorem itemBytes_append (before after : List Item) : itemBytes (before ++ after) = itemBytes before + itemBytes after := by
  induction before with
  | nil => simp [itemBytes]
  | cons item rest ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

theorem return_body_slices (image : Image) (ctx : Context) (code all : Labels)
    (es : List Expr) (target : Label) (start finish : Nat)
    (codeWF : code.WF)
    (names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name))
    (slice : ActionSliceAt image code all (returnBody ctx es target) start finish) :
    ∃ branchByte, es.length = ctx.frame.results.length ∧
      ReturnSlices image ctx es ctx.frame.results start branchByte ∧
      ActionSliceAt image code all (emit (.branch false target)) branchByte finish := by
  have arity : es.length = ctx.frame.results.length := by
    by_cases arity : es.length = ctx.frame.results.length
    · exact arity
    obtain ⟨fresh, output, instructions, run, _⟩ := slice
    have bad : (es.length != ctx.frame.results.length) = true := by simp [arity]
    simp only [returnBody, bad, ite_true] at run
    cases run
  have good : (es.length != ctx.frame.results.length) = false := by simp [arity]
  have bodyEq : returnBody ctx es target =
      (do returnLoop ctx (es.zip ctx.frame.results); emit (.branch false target)) := by
    simp only [returnBody, good, Bool.false_eq_true, ite_false, returnLoop, bind_assoc, pure_bind]
  rw [bodyEq] at slice
  obtain ⟨middle, loop, branch⟩ := ActionSliceAt.sequence image code all _ _ start finish
    (framed_of_tail (tail_emit _)) slice
  exact ⟨middle, arity, loop_slices image ctx code all es ctx.frame.results arity start middle codeWF names loop, branch⟩

theorem except_bind_ok {action : LowerM α} {next : α → LowerM β} {result : β}
    (run : (action >>= next) = .ok result) : ∃ value, action = .ok value ∧ next value = .ok result := by
  cases first : action with
  | error e => simp [first, bind, Except.bind] at run
  | ok value => exact ⟨value, rfl, by simpa only [first, bind, Except.bind] using run⟩

theorem label_found (labels : Labels) (name : Label) (offset : Nat)
    (found : labelOffset labels name = .ok offset) : labels[name]? = some offset := by
  cases lookup : labels[name]? with
  | none => simp [labelOffset, requireSome, lookup] at found
  | some actual =>
    have same : actual = offset := by simpa [labelOffset, requireSome, lookup] using found
    exact congrArg some same

theorem resolve_node_fields (labels : Labels) (symbolic : SymbolicNode) (node : NodeBoundary)
    (resolved : resolveNode labels symbolic = .ok node) :
    node.function = symbolic.function ∧ node.source = symbolic.source ∧
      labels[symbolic.startLabel]? = some node.code.startByte := by
  unfold resolveNode at resolved
  obtain ⟨start, hs, rest⟩ := except_bind_ok resolved
  obtain ⟨finish, hf, rest⟩ := except_bind_ok rest
  obtain ⟨returned, hr, rest⟩ := except_bind_ok rest
  obtain ⟨broken, hb, rest⟩ := except_bind_ok rest
  obtain ⟨continued, hc, rest⟩ := except_bind_ok rest
  split at rest
  · cases rest
  · have same : node = ⟨symbolic.function, symbolic.path, symbolic.source,
        ⟨start, (finish-start)/4, returned, broken, continued⟩⟩ := (Except.ok.inj rest).symm
    subst node
    exact ⟨rfl, rfl, label_found labels symbolic.startLabel start hs⟩

theorem member_lookup (p : Program) (valid : p.validate = .ok ()) (fn : Function) (member : fn ∈ p.functions) :
    p.function fn.name = .ok fn := by
  cases lookup : p.functions.find? (·.name == fn.name) with
  | none =>
    have excluded := List.find?_eq_none.mp lookup fn member
    simp at excluded
  | some actual =>
    have eq : actual = fn := key_injective (·.name) p.functions (valid_function_names p valid)
      actual fn (List.mem_of_find?_eq_some lookup) member (by simpa using List.find?_some lookup)
    simp [Program.function, lookup, Option.toExcept, eq]

/-- Full certified stream and all PCs, without any execution premise. -/
theorem explicit_metadata (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (es : List Expr) (tail : List Task)
    (todo : ir.todo = .stmt (.ret es) :: tail) (nonentry : ir.frame.function ≠ p.entry.function) :
    ∃ ctx start branchByte endByte targetByte code all before after,
      ContextAt p image ir ctx ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 start ∧
      ReturnSlices image ctx es ctx.frame.results start branchByte ∧
      ActionSliceAt image code all (emit (.branch false (returnLabel ctx.fn.name))) branchByte endByte ∧
      code[returnLabel ctx.fn.name]? = some targetByte ∧
      image.intentions = before ++ nestedReturn ctx.frame ++ after ∧
      targetByte = 4 * before.length := by
  obtain ⟨node, member, function, head, pc⟩ := related.completeControl.head p image a ir s
  rw [todo] at head
  have source : node.source = .statement (.ret es) := by
    cases hs : node.source <;> simp [hs, ControlPoint.matches] at head
    exact congrArg ControlPoint.statement head
  obtain ⟨symbolic, code, bytes, all, lowered, gathered, pools, resolved, nodes, calls⟩ := static_resolution p candidate image static
  obtain ⟨origin, originMember, originResolved⟩ := mapM_member (resolveNode code) symbolic.nodes image.nodes nodes node member
  obtain ⟨nodeFunction, nodeSource, nodeStart⟩ := resolve_node_fields code origin node originResolved
  have originSource : origin.source = .statement (.ret es) := nodeSource.symm.trans source
  have lowered' : recipeProgram atomicWide p image.allocation = .ok symbolic := lowered
  obtain ⟨fn, fnMember, ctx, ctxFacts, hasReturn⟩ := lowerProgram_origins p image.allocation symbolic lowered' origin originMember
  obtain ⟨ctxOptions, ctxProgram, ctxAllocation, ctxFn, ctxMember, ctxFunction, ctxTypes, ctxLocations⟩ := ctxFacts
  obtain ⟨originFunction, returnTarget, fresh, output, prior, suffix, bodyRun, stream⟩ := hasReturn es originSource
  have ctxName : ctx.fn.name = ir.frame.function := originFunction.symm.trans (nodeFunction.symm.trans function)
  have fnName : fn.name = ir.frame.function := ctxFn ▸ ctxName
  have lookup : p.function ir.frame.function = .ok ctx.fn := by
    rw [← ctxName, ctxFn]
    exact member_lookup p static.valid fn fnMember
  have context : ContextAt p image ir ctx :=
    ⟨ctxOptions, ctxProgram, ctxAllocation, lookup, ctxName, ctxMember, ctxFunction.trans fnName,
      ctxFn ▸ ctxTypes, ctxLocations⟩
  have whole : symbolic.items = prior ++ .label origin.startLabel :: output.items.reverse ++ suffix := by
    simpa only [List.reverse_reverse] using stream
  have startLabel : code[origin.startLabel]? = some (itemBytes prior) :=
    gatherLabels_mark prior (output.items.reverse ++ suffix) origin.startLabel code bytes (by simpa only [whole, List.append_assoc, List.cons_append] using gathered)
  have startEq : node.code.startByte = itemBytes prior := Option.some.inj (nodeStart.symm.trans startLabel)
  have startPC : s.machine.pc = a.imageBase + BitVec.ofNat 64 (itemBytes prior) := by rw [pc, startEq]
  have whole' : symbolic.items = (prior ++ [.label origin.startLabel]) ++ output.items.reverse ++ suffix := by
    simpa only [List.append_assoc, List.singleton_append] using whole
  obtain ⟨finish, bodySlice⟩ := action_slice image output.items.reverse (prior ++ [.label origin.startLabel]) suffix code all bytes
    (by simpa only [whole'] using gathered) pools (by simpa only [whole'] using resolved) static.placement.2.1
    (returnBody ctx es origin.returnLabel) fresh output bodyRun rfl
  have priorBytes : itemBytes (prior ++ [.label origin.startLabel]) = itemBytes prior := by
    simp only [itemBytes_append, itemBytes, Nat.add_zero]
  rw [priorBytes, returnTarget] at bodySlice
  obtain ⟨branchByte, _, returnSlices, branch⟩ := return_body_slices image ctx code all es _ _ finish
    (gatherLabels_wf _ _ _ _ _ Std.TreeMap.Raw.WF.empty gathered)
    (by rw [ctxProgram]; exact static.placement.1.2.2.2.2.2.1) bodySlice
  have ctxLookup : p.function ctx.fn.name = .ok ctx.fn := by rw [ctxName]; exact lookup
  obtain ⟨functionFresh, functionOutput, beforeItems, afterItems, functionRun, functionItems, _⟩ := recipeProgram_member lowered' ctxLookup
  have functionRun' : (recipeFunction atomicWide p image.allocation ctx.fn).run {fresh := functionFresh} = .ok ((), functionOutput) := by
    cases actual : (recipeFunction atomicWide p image.allocation ctx.fn).run {fresh := functionFresh} with
    | error e => simp [S4Homes.recipeFunctionState, actual, bind, Except.bind] at functionRun
    | ok pair =>
      rcases pair with ⟨value, state⟩; cases value
      have eq : state = functionOutput := by simpa [S4Homes.recipeFunctionState, actual, bind, Except.bind, pure, Except.pure] using functionRun
      exact congrArg Except.ok (congrArg (fun s => ((),s)) eq)
  obtain ⟨layout, layoutMember, layoutFunction, previous, egressItems⟩ := lowerFunction_egress_label p image.allocation ctx.fn _ _
    (by rw [ctxName]; exact nonentry) functionRun'
  have layoutEq : layout = ctx.frame := layout_unique p candidate image static layout ctx.frame layoutMember ctxMember
    (layoutFunction.trans (ctxFn ▸ ctxFunction).symm)
  subst layout
  have egressWhole : symbolic.items = (beforeItems ++ previous) ++ .label (returnLabel ctx.fn.name) ::
      (nestedReturn ctx.frame).map Item.instruction ++ afterItems := by
    rw [functionItems, egressItems]
    simp only [List.append_assoc, List.cons_append]
  have targetLabel := gatherLabels_mark (beforeItems ++ previous)
    ((nestedReturn ctx.frame).map Item.instruction ++ afterItems) (returnLabel ctx.fn.name) code bytes
    (by simpa only [egressWhole, List.append_assoc, List.cons_append] using gathered)
  have instructionWhole : symbolic.items = ((beforeItems ++ previous) ++ [.label (returnLabel ctx.fn.name)]) ++
      (nestedReturn ctx.frame).map Item.instruction ++ afterItems := by
    simpa only [List.append_assoc, List.singleton_append] using egressWhole
  obtain ⟨before, after, instructions, byteEq⟩ := QRet.resolved_instruction_slice image code all
    ((beforeItems ++ previous) ++ [.label (returnLabel ctx.fn.name)]) afterItems (nestedReturn ctx.frame)
      (by simpa only [instructionWhole] using resolved)
  have targetBytes : itemBytes ((beforeItems ++ previous) ++ [.label (returnLabel ctx.fn.name)]) = itemBytes (beforeItems ++ previous) := by
    simp only [itemBytes_append, itemBytes, Nat.add_zero]
  exact ⟨ctx, itemBytes prior, branchByte, finish, itemBytes (beforeItems ++ previous), code, all, before, after,
    context, startPC, returnSlices, branch, targetLabel, instructions, by rw [targetBytes] at byteEq; exact byteEq.symm⟩


#print axioms explicit_metadata
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
