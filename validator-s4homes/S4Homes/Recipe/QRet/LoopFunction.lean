import S4Homes.Recipe.QRet.LoopContinuation
import S4Homes.Recipe.QRet.RowExtraction

/-!
[observed] S3 structured break-continuation proof for the configured wrapper.
Function-end and enclosing conditional joins retain complete source tails.
-- @ref LLP 0002.003#118-s4-the-route — close configured loop-break continuations.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc RowSyntax
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def endSymbolic (ctx : Context) : SymbolicNode :=
  ⟨ctx.fn.name, [], .endFunction, returnLabel ctx.fn.name, returnLabel ctx.fn.name,
    returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩

def functionBody (ctx : Context) : Build Unit := do
  let exits := Exits.mk (returnLabel ctx.fn.name) (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
  recipeStatement ctx [] exits .endFunction ctx.fn.body
  mark (returnLabel ctx.fn.name)
  addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name) exits

theorem tail_functionBody (ctx : Context) : Tail (functionBody ctx) :=
  tail_bind _ _ (tail_statement _ _ _ _ _) (fun _ =>
    tail_bind _ _ (tail_emit _) (fun _ => tail_addNode _ _ _ _ _ _))

theorem contains_body_suffix (ctx : Context) (suffix : Build α) (hs : Tail suffix) :
    Contains (functionBody ctx) (do
      recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩ .endFunction ctx.fn.body
      mark (returnLabel ctx.fn.name)
      addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
        ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      suffix) := by
  have eq : (do
      recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩ .endFunction ctx.fn.body
      mark (returnLabel ctx.fn.name)
      addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
        ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      suffix) = (do functionBody ctx; suffix) := by simp only [functionBody, bind_assoc]
  rw [eq]
  exact contains_bind_left _ _ _ (contains_self _ (tail_functionBody ctx)) (fun _ => hs)

attribute [local irreducible] recipeExpression recipeStatement Contains Tail functionBody

theorem lowerFunction_contains_block (ctx : Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    Contains (functionBody ctx) (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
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
    | apply contains_body_suffix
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

theorem functionBody_layout {ctx : Context} {fresh : Nat} {output : BuildState}
    (h : (functionBody ctx).run {fresh} = .ok ((), output)) :
    ∃ bodyOut,
      (recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
        .endFunction ctx.fn.body).run {fresh} = .ok ((), bodyOut) ∧
      output.items.reverse = bodyOut.items.reverse ++ [.label (returnLabel ctx.fn.name)] ∧
      (∀ node ∈ bodyOut.nodes, node ∈ output.nodes) ∧ endSymbolic ctx ∈ output.nodes := by
  unfold functionBody at h
  rw [StateT.run_bind] at h
  obtain ⟨pair, bodyRun, lastRun⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨value, middle⟩
  cases value
  have outputEq : output = {middle with
    items := .label (returnLabel ctx.fn.name) :: middle.items
    nodes := endSymbolic ctx :: middle.nodes} :=
    (congrArg Prod.snd (Except.ok.inj lastRun)).symm
  exact ⟨middle, bodyRun, by simp [outputEq], by intro n m; simp [outputEq, m], by simp [outputEq]⟩

theorem function_breaks {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) {ir : Config} {fn : Function}
    (lookup : p.function ir.frame.function = .ok fn) (source : ControlContext.Node)
    (member : source ∈ ControlContext.function fn) (ann : LoopAnn) (point : source.source = .loopBreak ann) :
    ∃ stream : Stream image, BreakClosed stream fn source := by
  obtain ⟨stream, hs⟩ := static_stream h
  obtain ⟨fresh, output, before, after, lowered, items, included, _⟩ := recipeProgram_member hs lookup
  obtain ⟨ctx, context, hframe⟩ := lowerFunction_context lookup lowered
  have sameFn : ctx.fn = fn := Except.ok.inj (context.2.2.2.1.symm.trans lookup)
  have frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [context.2.2.1, sameFn] using hframe
  have contained := lowerFunction_contains_block ctx frame
    (by simpa only [context.2.1] using context.2.2.2.2.2.2.2.1) context.2.2.2.2.2.2.2.2
  have run : (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn).run {fresh} = .ok ((), output) := by
    simpa only [context.1, context.2.1, context.2.2.1, sameFn] using function_run lowered
  unfold Contains at contained
  obtain ⟨bodyFresh, value, block, blockBefore, blockAfter, blockRun, blockItems, blockNodes⟩ := contained {fresh} () output run
  cases value
  obtain ⟨bodyOut, bodyRun, bodyItems, bodyNodes, endNode⟩ := functionBody_layout blockRun
  have wholeItems : stream.symbolic.items = (before++blockBefore)++bodyOut.items.reverse++
      (.label (returnLabel ctx.fn.name)::(blockAfter++after)) := by
    simp only [items, blockItems, bodyItems, List.append_assoc, List.cons_append, List.nil_append]
  have wholeNodes : ∀ node ∈ bodyOut.nodes, node ∈ stream.symbolic.nodes :=
    fun n m => included n (blockNodes n (bodyNodes n m))
  have endMember : endSymbolic ctx ∈ stream.symbolic.nodes := included _ (blockNodes _ endNode)
  have normal : Destination stream fn [] (labelAt (bodyFresh+1)) := by
    refine ⟨⟨[], .endFunction, []⟩, by simp [ControlContext.function], endSymbolic ctx, endMember,
      ?_, rfl, ?_⟩
    · simp [endSymbolic, nodeKey, sameFn]
    · exact flow_finish_label _ _ wholeItems (statement_finish bodyRun)
  have bodySource : source ∈ ControlContext.statement [] [] ctx.fn.body := by
    rcases List.mem_append.mp member with inBody | ending
    · simpa only [sameFn] using inBody
    · have eq : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp ending
      subst source; cases point
  refine ⟨stream, statement_breaks stream fn ctx sameFn ctx.fn.body [] [] _ .endFunction bodyFresh bodyOut
    (before++blockBefore) (.label (returnLabel ctx.fn.name)::(blockAfter++after)) bodyRun wholeItems wholeNodes
    (by intro n m; apply List.mem_append_left; simpa only [sameFn] using m) normal source bodySource ann point⟩


#print axioms function_breaks
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
