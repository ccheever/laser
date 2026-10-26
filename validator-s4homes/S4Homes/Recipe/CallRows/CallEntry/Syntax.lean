import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.ArgumentWindows
import S4Homes.Recipe.CallRows.CallEntry.Source

/-!
[inferred] The first recipeCall-entry obligation: all setup positions come from
the current structural node and the configured resolved stream. This package
contains syntax and locations, with no machine execution premise.
-- @ref LLP 0002.003#34-producers — recover spill, argument, BL, return-site and callee-prologue slices.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

structure Syntax (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (destinations : List Name) (name : Name)
    (args : List CallArg) (tail : List Task) where
  whole : BuildState
  labels : Labels
  bytes : Nat
  all : Labels
  ctx : Context
  fn : Function
  callee : FunctionFrame
  path : List Nat
  start : Nat
  spillEnd : Nat
  argumentsEnd : Nat
  returnByte : Nat
  callFinish : Nat
  calleeStart : Nat
  bodyStart : Nat
  boundary : CallBoundary
  bodyContext : Context
  bodyFinish : Nat
  source : ControlContext.Node
  sourceSite : Site
  lowered : recipeProgram atomicWide p image.allocation = .ok whole
  gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes)
  pools : withPools labels image.poolOffsets = .ok all
  resolved : resolveItems labels all whole.items 0 = .ok image.intentions
  context : ContextAt p image ir ctx
  lookup : p.function name = .ok fn
  fnName : fn.name = name
  calleeMember : callee ∈ image.allocation.frames
  calleeFunction : callee.function = name
  argumentArity : fn.params.length = args.length
  resultArity : destinations.length = callee.results.length
  spillWindow : Window whole (spill ctx.frame false) start spillEnd
  argumentWindow : Window whole (arguments ctx callee fn.params args) spillEnd argumentsEnd
  branchWindow : Window whole (emit (.branch true (functionLabel name))) argumentsEnd returnByte
  prologueWindow : Window whole (prologue fn callee) calleeStart bodyStart
  bodyBuilt : BuiltContext p image.allocation fn bodyContext
  bodyWindow : Window whole (bodyAndEgress bodyContext) bodyStart bodyFinish
  calleeLabel : labelOffset labels (functionLabel name) = .ok calleeStart
  returnAt : returnByte = argumentsEnd + 4
  branchSlice : (image.intentions.drop (argumentsEnd / 4)).take 1 =
    [.branch true (BitVec.ofInt 64 (Int.ofNat calleeStart - Int.ofNat argumentsEnd))]
  boundaryMember : boundary ∈ image.calls
  boundaryCaller : boundary.caller = ir.frame.function
  boundaryCallee : boundary.callee = name
  boundaryPath : boundary.path = path
  boundaryReturn : boundary.returnByte = returnByte
  boundaryContinuation : boundary.continuation = (tail.map ControlContext.point).headD .endFunction
  sourceMember : source ∈ ControlContext.function ctx.fn
  sourcePath : source.path = path
  sourceCall : source.source = .statement (.call destinations name args sourceSite)
  sourceTail : source.tail = tail.map ControlContext.point
  pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start

theorem syntax_of_call (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (site : Site) (tail : List Task)
    (todo : ir.todo = .stmt (.call destinations name args site) :: tail)
    (prepared : prepareCall p {ir with todo := tail} destinations name args = .ok next) :
    Nonempty (Syntax p image a ir s destinations name args tail) := by
  obtain ⟨whole, labels, bytes, all, ctx, path, start, finish,
    lowered, gathered, pools, resolved, calls, context, window, pc,
    source, sourceMember, sourcePath, sourceCall, sourceTail⟩ :=
    current_call_window p candidate image static a ir s related destinations name args site tail todo
  obtain ⟨fn, callee, spillEnd, argumentsEnd, returnByte, lookup, selected,
    argumentArity, resultArity, spillWindow, argumentWindow, branchWindow, resumeWindow⟩ :=
    call_windows whole ctx path ((tail.map ControlContext.point).headD .endFunction)
      destinations name args start finish window
  have lookup : p.function name = .ok fn := by simpa only [context.2.1] using lookup
  have fnName := (lookup_function lookup).2
  have selected : image.allocation.frames.find? (·.function == name) = some callee := by
    simpa only [context.2.2.1] using selected
  have calleeFunction : callee.function = name := by simpa using List.find?_some selected
  have nonentry : fn.name ≠ p.entry.function := by
    rw [fnName]
    exact callee_nonentry p image a ir next s related destinations name args tail prepared
  have selfLookup : p.function fn.name = .ok fn := fnName ▸ lookup
  obtain ⟨otherWhole, otherLabels, otherBytes, otherAll, calleeCtx, calleeStart, bodyStart,
    otherLowered, otherGathered, _, _, built, calleeLabel, prologueWindow, bodyFinish, bodyWindow⟩ :=
    static_prologue_window p candidate image static fn selfLookup nonentry
  have wholeEq : otherWhole = whole := Except.ok.inj (otherLowered.symm.trans lowered)
  subst otherWhole
  have labelEq : otherLabels = labels := congrArg Prod.fst (Except.ok.inj (otherGathered.symm.trans gathered))
  subst otherLabels
  have otherSelected : image.allocation.frames.find? (·.function == name) = some calleeCtx.frame := by
    simpa only [fnName] using built.selected
  have layoutEq : calleeCtx.frame = callee := Option.some.inj (otherSelected.symm.trans selected)
  have prologueWindow : Window whole (prologue fn callee) calleeStart bodyStart := by
    simpa only [layoutEq] using prologueWindow
  have calleeLabel : labelOffset labels (functionLabel name) = .ok calleeStart := by
    simpa only [fnName] using calleeLabel
  obtain ⟨boundary, boundaryMember, caller, calleeName, boundaryPath, boundaryReturn, continuation⟩ :=
    resumption_site whole image labels bytes gathered calls ctx path
      ((tail.map ControlContext.point).headD .endFunction) callee destinations name
      returnByte finish resumeWindow
  have resolvedBranch : resolveItem labels all argumentsEnd (.branch true (functionLabel name)) =
      .ok (some (.branch true (BitVec.ofInt 64 (Int.ofNat calleeStart - Int.ofNat argumentsEnd)))) := by
    simp only [resolveItem, relativeLabel, calleeLabel, bind, Except.bind, pure, Except.pure]
  have branchSlice := window_resolved p candidate image static whole labels all bytes
    gathered pools resolved _ argumentsEnd returnByte branchWindow
  obtain ⟨returnAt, _, _, instruction⟩ := ActionSliceAt.emit_instruction image labels all
    (.branch true (functionLabel name)) _ argumentsEnd returnByte resolvedBranch branchSlice
  refine ⟨{
    whole := whole
    labels := labels
    bytes := bytes
    all := all
    ctx := ctx
    fn := fn
    callee := callee
    path := path
    start := start
    spillEnd := spillEnd
    argumentsEnd := argumentsEnd
    returnByte := returnByte
    callFinish := finish
    calleeStart := calleeStart
    bodyStart := bodyStart
    boundary := boundary
    bodyContext := calleeCtx
    bodyFinish := bodyFinish
    source := source
    sourceSite := site
    lowered := lowered
    gathered := gathered
    pools := pools
    resolved := resolved
    context := context
    lookup := lookup
    fnName := fnName
    calleeMember := List.mem_of_find?_eq_some selected
    calleeFunction := calleeFunction
    argumentArity := argumentArity
    resultArity := resultArity
    spillWindow := spillWindow
    argumentWindow := argumentWindow
    branchWindow := branchWindow
    prologueWindow := prologueWindow
    bodyBuilt := built
    bodyWindow := bodyWindow
    calleeLabel := calleeLabel
    returnAt := returnAt
    branchSlice := instruction
    boundaryMember := boundaryMember
    boundaryCaller := caller.trans context.2.2.2.2.1
    boundaryCallee := calleeName
    boundaryPath := boundaryPath
    boundaryReturn := boundaryReturn
    boundaryContinuation := continuation
    sourceMember := sourceMember
    sourcePath := sourcePath
    sourceCall := sourceCall
    sourceTail := sourceTail
    pc := pc }⟩

#print axioms syntax_of_call
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
