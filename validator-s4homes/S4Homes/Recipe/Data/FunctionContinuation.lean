import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.LoopContinuation
import S4Homes.Recipe.Data.StatementExtraction

/-!
[observed] Syntax port of `S4Homes/R3/Data/FunctionContinuation.lean` to the atomic recipe builder.

[inferred] The function wrapper's end node closes the structural induction.
Every data leaf obtains a certified route to a node matching its entire tail.
-- @ref LLP 0002.003#34-producers — include function end rather than assuming a nonempty continuation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok mapM_source relative_target source_root_mem)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

theorem statement_resumptions (stream : Stream image) (ctx : Context) (stmt : Stmt) :
    StatementResumes stream ctx stmt := by
  induction stmt with
  | seq first second firstIH secondIH => exact sequence_resumptions firstIH secondIH
  | ite prep condition yes no prepIH yesIH noIH => exact conditional_resumptions prepIH yesIH noIH
  | «while» prep condition ann body prepIH bodyIH => exact loop_resumptions prepIH bodyIH
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | call | ret | breakLoop | continueLoop =>
    all_goals
      intro path tail exits continuation input output run embedded includes target source member part point data
      simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
      subst source
      refine ⟨rootSymbolic ctx path exits _ input.fresh, embedded.nodes _ (statement_root_all run).1,
        rfl, rfl, rfl, target⟩

def bodyAndEnd (ctx : Context) : Build Unit := do
  let exits := Exits.mk (returnLabel ctx.fn.name) (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
  S4Homes.recipeStatement ctx [] exits .endFunction ctx.fn.body
  mark (returnLabel ctx.fn.name)
  addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name) exits

theorem tail_bodyAndEnd (ctx : Context) : Tail (bodyAndEnd ctx) :=
  tail_bind _ _ (tail_statement _ _ _ _ _) (fun _ => tail_bind _ _ (tail_emit _)
    (fun _ => tail_addNode _ _ _ _ _ _))

theorem contains_bodyAndEnd (ctx : Context) (rest : Build Unit) (tail : Tail rest) :
    Contains (bodyAndEnd ctx) (do
      S4Homes.recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩ .endFunction ctx.fn.body
      mark (returnLabel ctx.fn.name)
      addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
        ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      rest) := by
  have factor : (do
      S4Homes.recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩ .endFunction ctx.fn.body
      mark (returnLabel ctx.fn.name)
      addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
        ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      rest) = (do bodyAndEnd ctx; rest) := by simp only [bodyAndEnd, bind_assoc]
  rw [factor]
  exact contains_bind_left _ _ _ (contains_self _ (tail_bodyAndEnd ctx)) (fun _ => tail)

theorem lowerFunction_contains_bodyAndEnd (ctx : Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    Contains (bodyAndEnd ctx) (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨options, p, allocation, fn, layout, typesFrame, locationsMap⟩
  dsimp only at frame types locations
  subst locationsMap
  unfold recipeFunction
  apply contains_lift_ok
  · simp only [frame, requireSome]; rfl
  apply contains_lift_ok
  · simp only [types, fromIR, Except.mapError]; rfl
  dsimp only
  repeat' (first
    | apply contains_bodyAndEnd
    | (refine contains_bind_right _ _ _ (fun value => ?_))
    | apply contains_if
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro value))

theorem function_resumptions {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {ir : Config} {fn : Function}
    (lookup : p.function ir.frame.function = .ok fn) (source : ControlContext.Node)
    (member : source ∈ ControlContext.function fn) (stmt : Stmt)
    (point : source.source = .statement stmt) (data : DataStatement stmt) :
    ∃ stream : Stream image, Resumption stream fn source := by
  obtain ⟨stream, lowered⟩ := static_stream static
  obtain ⟨fresh, output, before, after, functionRun, items, included, _⟩ := recipeProgram_member lowered lookup
  obtain ⟨ctx, context, selectedFrame⟩ := lowerFunction_context lookup functionRun
  have fnEq : ctx.fn = fn := Except.ok.inj (context.2.2.2.1.symm.trans lookup)
  have frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [context.2.2.1, fnEq] using selectedFrame
  have contains := lowerFunction_contains_bodyAndEnd ctx frame
    (by simpa only [context.2.1] using context.2.2.2.2.2.2.2.1) context.2.2.2.2.2.2.2.2
  have run : (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn).run {fresh} = .ok ((), output) := by
    simpa only [context.1, context.2.1, context.2.2.1, fnEq] using function_run functionRun
  obtain ⟨bodyFresh, unitResult, bodyOutput, bodyBefore, bodyAfter, bodyRun, bodyItems, bodyNodes⟩ := contains {fresh} () output run
  cases unitResult
  have embedded : Embedded stream bodyOutput := ⟨⟨before++bodyBefore, bodyAfter++after,
    by simp only [items, bodyItems, List.append_assoc]⟩, fun node hm => included node (bodyNodes node hm)⟩
  change (do
    S4Homes.recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩ .endFunction ctx.fn.body
    mark (returnLabel ctx.fn.name)
    addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
      ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩).run {fresh := bodyFresh} = .ok ((), bodyOutput) at bodyRun
  rw [StateT.run_bind] at bodyRun
  obtain ⟨pair, statementRun, endRun⟩ := (bind_ok _ _ _).mp bodyRun
  rcases pair with ⟨unitResult, statementEnd⟩
  cases unitResult
  let endNode : SymbolicNode := ⟨ctx.fn.name, [], .endFunction, returnLabel ctx.fn.name, returnLabel ctx.fn.name,
    returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
  have endEq : bodyOutput = {statementEnd with
      items := .label (returnLabel ctx.fn.name) :: statementEnd.items
      nodes := endNode :: statementEnd.nodes} := (congrArg Prod.snd (Except.ok.inj endRun)).symm
  have endTarget : TargetAt stream ctx.fn [] (returnLabel ctx.fn.name) :=
    TargetAt.direct ⟨[], .endFunction, []⟩ (by simp [ControlContext.function]) endNode
      (embedded.nodes _ (by simp [endEq])) rfl rfl rfl rfl _ rfl
      (embedded.marked _ (by simp [endEq]))
  have statementEmbedded := embedded.before
    (tail_bind _ _ (tail_emit (.label (returnLabel ctx.fn.name))) (fun _ => tail_addNode ctx [] .endFunction
      (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
      ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩)) endRun
  obtain ⟨core, _, statementEq⟩ := statement_end statementRun
  have same : stream.labels.get? (labelAt (bodyFresh+1)) = stream.labels.get? (returnLabel ctx.fn.name) := by
    apply Embedded.next (input := statementEnd) embedded _ _ core.items (by rw [statementEq])
    exact ⟨[], by simp [endEq, List.reverse_cons]⟩
  have resumed := statement_resumptions stream ctx ctx.fn.body statementRun statementEmbedded
    (fun node hm => List.mem_append_left _ hm) (TargetAt.same same endTarget)
  rcases List.mem_append.mp member with bodyMember | endMember
  · exact ⟨stream, by simpa only [fnEq] using resumed source (by simpa only [fnEq] using bodyMember) stmt point data⟩
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp endMember
    rw [same] at point
    cases point

#print axioms function_resumptions
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
