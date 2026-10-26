import S4Homes.Recipe.Control.LoopTraversal
import S4Homes.R3.Control.FunctionTraversal
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

private theorem traverses_leaf {image : Image} {stream : R3.Control.Stream image} {before : List Item}
    {ctx : S4Homes.Context} (stmt : Stmt)
    (leaf : ∀ path tail, ControlContext.statement path tail stmt = [⟨path, .statement stmt, tail⟩]) :
    StatementTraversal stream before ctx stmt := by
  intro path exits continuation input output tail run embedded _includes resume source member erased
  rw [leaf] at member
  have eq := List.mem_singleton.mp member
  subst source
  obtain ⟨part, point, erased⟩ := erased
  have eq : stmt = part := ControlPoint.statement.inj point
  subst part
  exact traverses_atomic erased run embedded resume

theorem statement_traversal {image : Image} (stream : R3.Control.Stream image) (before : List Item)
    (ctx : S4Homes.Context) (stmt : Stmt) : StatementTraversal stream before ctx stmt := by
  induction stmt with
  | seq first second ihFirst ihSecond =>
    intro path exits continuation input output tail run embedded includes resume
    exact traverses_seq ihFirst ihSecond run embedded includes resume
  | ite prep condition yes no ihPrep ihYes ihNo => exact traverses_ite ihPrep ihYes ihNo
  | «while» prep condition ann body ihPrep ihBody => exact traverses_while ihPrep ihBody
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals exact traverses_leaf _ (by intros; rfl)

def egress (ctx : S4Homes.Context) : Build Unit := do
  if ctx.fn.name == ctx.program.entry.function then
    if ctx.frame.results.length > 3 then throw (.unsupported "entry has more than three results")
    for (offset, j) in ctx.frame.results.zipIdx do
      slot true (BitVec.ofNat 5 j) ctx.frame offset
    for j in [:10] do memoryAt true .x (BitVec.ofNat 5 (19+j)) 6 (8*j)
  slot true 30 ctx.frame ctx.frame.savedLink
  ins (.branchReg 30 true)

def bodyAndEnd (ctx : S4Homes.Context) : Build Unit := do
  let exits := Exits.mk (returnLabel ctx.fn.name) (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
  S4Homes.recipeStatement ctx [] exits .endFunction ctx.fn.body
  mark (returnLabel ctx.fn.name)
  S4Homes.addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name) exits
  egress ctx

theorem tail_egress (ctx : S4Homes.Context) : R3.Control.Tail (egress ctx) := by
  unfold egress
  repeat' (first
    | exact R3.Control.tail_pure _
    | exact R3.Control.tail_lift _
    | exact R3.Control.tail_emit _
    | exact R3.Control.tail_slot _ _ _ _
    | exact R3.Control.tail_memoryAt _ _ _ _ _
    | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.Control.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.Control.tail_if
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))

theorem tail_bodyAndEnd (ctx : S4Homes.Context) : R3.Control.Tail (bodyAndEnd ctx) := by
  unfold bodyAndEnd
  exact R3.Control.tail_bind _ _ (tail_statement _ _ _ _ _) (fun _ =>
    R3.Control.tail_bind _ _ (R3.Control.tail_emit _) (fun _ =>
      R3.Control.tail_bind _ _ (R3.Control.tail_addNode _ _ _ _ _ _) (fun _ => tail_egress _)))

theorem lowerFunction_contains_end (ctx : S4Homes.Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    R3.Control.Contains (bodyAndEnd ctx) (S4Homes.recipeFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨options, p, allocation, fn, layout, typesFrame, locationsMap⟩
  dsimp only at frame types locations
  subst locationsMap
  unfold S4Homes.recipeFunction
  apply R3.Control.contains_lift_ok
  · simp only [frame, requireSome]; rfl
  apply R3.Control.contains_lift_ok
  · simp only [types, fromIR, Except.mapError]; rfl
  dsimp only
  repeat' (first
    | exact R3.Control.contains_self _ (tail_bodyAndEnd _)
    | apply R3.Control.contains_if
    | (refine R3.Control.contains_bind_right _ _ _ (fun value => ?_)))

theorem function_traversal {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) {ir : Config} {fn : Function}
    (lookup : p.function ir.frame.function = .ok fn) :
    Traverses image fn (ControlContext.function fn) := by
  obtain ⟨stream, streamRun⟩ := static_stream h
  obtain ⟨fresh, output, before, after, lowered, items, included, _⟩ :=
    recipeProgram_member streamRun lookup
  obtain ⟨ctx, context, frame⟩ := lowerFunction_context lookup lowered
  have fnEq : ctx.fn = fn := Except.ok.inj (context.2.2.2.1.symm.trans lookup)
  have ctxFrame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [context.2.2.1, fnEq] using frame
  have contains := lowerFunction_contains_end ctx ctxFrame
    (by simpa only [context.2.1] using context.2.2.2.2.2.2.2.1) context.2.2.2.2.2.2.2.2
  have run : (S4Homes.recipeFunction ctx.options ctx.program ctx.allocation ctx.fn).run {fresh} = .ok ((), output) := by
    simpa only [context.1, context.2.1, context.2.2.1, fnEq] using function_run lowered
  obtain ⟨bodyFresh, value, whole, partBefore, partAfter, bodyRun, partItems, partNodes⟩ :=
    contains {fresh} () output run
  cases value
  let prefixItems := before ++ partBefore
  have embedded : R3.Control.Embedded stream prefixItems whole := by
    refine ⟨⟨partAfter++after, ?_⟩, ?_⟩
    · simp only [prefixItems, items, partItems, List.append_assoc]
    · intro node member
      exact included node (partNodes node member)
  change (do
    S4Homes.recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩ .endFunction ctx.fn.body
    mark (returnLabel ctx.fn.name)
    S4Homes.addNode ctx [] .endFunction (returnLabel ctx.fn.name) (returnLabel ctx.fn.name)
      ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
    egress ctx).run {fresh := bodyFresh} = .ok ((), whole) at bodyRun
  obtain ⟨bodyEnd, statementRun, rest⟩ := split_run bodyRun
  obtain ⟨marked, markRun, rest⟩ := split_run rest
  obtain ⟨added, addRun, egressRun⟩ := split_run rest
  have addedEmbedded := R3.Control.embedded_before (tail_egress _) egressRun embedded
  have markedEmbedded := R3.Control.embedded_before (R3.Control.tail_addNode _ _ _ _ _ _) addRun addedEmbedded
  have bodyEndEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) markRun markedEmbedded
  let endNode : SymbolicNode := ⟨ctx.fn.name, [], .endFunction, returnLabel ctx.fn.name,
    returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
  have endMember : endNode ∈ added.nodes := by
    cases addRun
    exact List.mem_cons_self
  have endTarget : R3.Control.Target image ctx.fn ⟨[], .endFunction, []⟩ (R3.Control.position prefixItems bodyEnd) :=
    R3.Control.target_label (addedEmbedded.2 _ endMember) rfl rfl rfl (R3.Control.embedded_mark markRun markedEmbedded)
  have endIncluded : (⟨[], .endFunction, []⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn := by
    simp [ControlContext.function]
  have includes : ∀ node ∈ ControlContext.statement [] [] ctx.fn.body, node ∈ ControlContext.function ctx.fn :=
    fun node member => List.mem_append_left _ member
  have done := statement_traversal stream prefixItems ctx ctx.fn.body statementRun bodyEndEmbedded
    includes (R3.Control.resume_target endIncluded endTarget)
  rw [← fnEq]
  intro source member erased
  rcases List.mem_append.mp member with body | ending
  · exact done source body erased
  · have eq := List.mem_singleton.mp ending
    subst source
    obtain ⟨stmt, point, _⟩ := erased
    cases point

#print axioms statement_traversal
#print axioms function_traversal
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
