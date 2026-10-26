import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.FlowHeader
import S4Homes.Recipe.CallRows.ReturnResume.CopyRecipe

/-!
[observed] Port of S3 return-resumption control proof over configured executable syntax.
-- @ref LLP 0002.003#118-s4-the-route — retain exact continuation routes after widening homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Encode (Item Label)
open Simulation.Frames (lookup_function registerCode)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
def ResumeRoute (p : Program) (image : Image) (ctx : Context) (source : ControlContext.Node)
    (destinations : List Name) (name : Name) : Prop :=
  ∃ callee before after endByte,
    callee ∈ image.allocation.frames ∧ callee.function = name ∧
    destinations.length = callee.results.length ∧
    image.intentions = before ++ resumeCode ctx callee destinations ++ after ∧
    (⟨ctx.fn.name, name, source.path, 4*before.length, source.tail.headD .endFunction⟩ : CallBoundary) ∈ image.calls ∧
    (∀ pair ∈ destinations.zip callee.results, contextHome ctx pair.1 = .ok (resumeHome ctx pair.1)) ∧
    endByte = 4*before.length + 4*(resumeCode ctx callee destinations).length ∧
    FlowTarget p image ctx.fn source.tail endByte

theorem call_slice_resume_route (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (spec : SyntaxImage p image)
    (ir : Config) (ctx : Context) (context : CallRows.ContextAt p image ir ctx)
    (path : List Nat) (tail : List ControlPoint) (exits : Exits)
    (destinations : List Name) (name : Name) (args : List CallArg) (location : Site)
    (slice : FlowSlice spec (S4Homes.recipeStatement ctx path exits (tail.headD .endFunction)
      (.call destinations name args location)))
    (target : FlowTarget p image ctx.fn tail slice.finish) :
    ResumeRoute p image ctx ⟨path, .statement (.call destinations name args location), tail⟩ destinations name := by
  have expanded : S4Homes.recipeStatement ctx path exits (tail.headD .endFunction) (.call destinations name args location) =
      headed ctx path (.statement (.call destinations name args location)) exits
        (fun _ finish => do S4Homes.recipeCall ctx path (tail.headD .endFunction) destinations name args; mark finish) := by
    rw [S4Homes.recipeStatement.eq_def]
    rfl
  obtain ⟨start, finish, body, bodyStart, bodyEnd, _, _⟩ :=
    (slice.castAction expanded).header ctx path (.statement (.call destinations name args location)) exits _
      (fun _ _ => tail_bind _ _ (tail_call _ _ _ _ _ _) (fun _ => tail_emit _))
  obtain ⟨called, marked, calledStart, adjacent, markedEnd⟩ := body.split (fun _ => tail_emit _)
  have markedFacts := marked.mark finish
  have calledEnd : called.finish = slice.finish := by change body.finish = slice.finish at bodyEnd; omega
  have run : (S4Homes.recipeCall ctx path (tail.headD .endFunction) destinations name args).run {fresh := called.fresh} =
      .ok ((), called.output) := by
    have unitEq : called.result = () := Subsingleton.elim _ _
    simpa only [unitEq] using called.run
  obtain ⟨calleeFn, callee, label, previous, _, selected, _, arity, returnItems, returnCall, lookups⟩ :=
    call_return_recipe ctx path (tail.headD .endFunction) destinations name args {fresh := called.fresh}
      called.output run (context_home_scalar p candidate image static ir ctx context) context.1
  have selected' : image.allocation.frames.find? (·.function == name) = some callee := by
    rw [context.2.2.1] at selected
    cases actual : image.allocation.frames.find? (·.function == name) with
    | none => simp [requireSome, actual] at selected
    | some frame =>
      have same : frame = callee := by simpa [requireSome, actual] using selected
      exact congrArg some same
  let front := called.before ++ previous
  have whole : spec.symbolic.items = front ++ .label label ::
      (resumeCode ctx callee destinations).map Item.instruction ++ called.after := by
    rw [called.items, returnItems]
    simp only [front, List.append_assoc]
  have markedAt := gatherLabels_mark front ((resumeCode ctx callee destinations).map Item.instruction ++ called.after)
    label spec.labels spec.bytes (by simpa only [whole, List.cons_append, List.append_assoc] using spec.gathered)
  have resolved : resolveItems spec.labels spec.all
      ((front ++ [.label label]) ++ (resumeCode ctx callee destinations).map Item.instruction ++ called.after) 0 =
      .ok image.intentions := by
    simpa only [whole, List.append_assoc, List.singleton_append] using spec.resolved
  obtain ⟨before, after, instructions, count⟩ :=
    resolved_instruction_slice image spec.labels spec.all (front ++ [.label label]) called.after _ resolved
  have resumeByte : 4 * before.length = itemBytes called.before + itemBytes previous := by
    simpa only [front, resume_itemBytes_append, itemBytes, Nat.add_zero] using count
  have labelAt : spec.labels[label]? = some (4 * before.length) := by
    simpa only [front, resume_itemBytes_append, ← resumeByte] using markedAt
  have siteRun : resolveCall spec.labels
      ⟨ctx.fn.name, name, path, label, tail.headD .endFunction⟩ =
      .ok ⟨ctx.fn.name, name, path, 4 * before.length, tail.headD .endFunction⟩ := by
    have offset : labelOffset spec.labels label = .ok (4 * before.length) := by
      change requireSome (spec.labels[label]?) _ = _
      rw [labelAt]
      rfl
    simp only [resolveCall, offset, bind, Except.bind, pure, Except.pure]
  have emitted := Simulation.Frames.mapM_mem_of_run (resolveCall spec.labels) spec.symbolic.calls image.calls spec.calls _
    (called.calls _ returnCall) _ siteRun
  have bytesEq : itemBytes called.output.items.reverse = itemBytes previous + 4*(resumeCode ctx callee destinations).length := by
    rw [returnItems, resume_itemBytes_append]
    change itemBytes previous + itemBytes ((resumeCode ctx callee destinations).map Item.instruction) = _
    rw [itemBytes_instructions]
  refine ⟨callee, before, after, called.finish, List.mem_of_find?_eq_some selected',
    by simpa using List.find?_some selected', arity, instructions, emitted, lookups, ?_, ?_⟩
  · change itemBytes called.before + itemBytes called.output.items.reverse = _
    omega
  · simpa only [calledEnd] using target

#print axioms call_slice_resume_route

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
