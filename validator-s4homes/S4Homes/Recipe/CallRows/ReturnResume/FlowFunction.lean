import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.FlowLoop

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
local macro "flow_tail" : tactic => `(tactic|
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

theorem static_resume_route (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (ir : Config) (fn : Function)
    (lookup : p.function ir.frame.function = .ok fn)
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn)
    (destinations : List Name) (name : Name) (args : List CallArg) (location : Site)
    (recipeCall : source.source = .statement (.call destinations name args location)) :
    ∃ ctx, CallRows.ContextAt p image ir ctx ∧ ResumeRoute p image ctx source destinations name := by
  obtain ⟨spec⟩ := syntaxImage_exists p candidate image static
  obtain ⟨fresh, output, beforeItems, afterItems, fnBuilt, fnItems, fnNodes, fnCalls⟩ :=
    recipeProgram_member spec.lowered lookup
  have fnRun : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} with
    | error e => simp [recipeFunctionState, actual, bind, Except.bind] at fnBuilt
    | ok pair =>
      rcases pair with ⟨unitValue, state⟩
      cases unitValue
      have same : state = output := by simpa [recipeFunctionState, actual, bind, Except.bind, pure, Except.pure] using fnBuilt
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  unfold S4Homes.recipeFunction at fnRun
  obtain ⟨layout, found, h1⟩ := run_lift_ok _ _ _ _ fnRun
  obtain ⟨types, checked, h2⟩ := run_lift_ok _ _ _ _ h1
  let ctx := Context.mk atomicWide p image.allocation fn layout types
    (layout.homes.foldl (fun map h => map.insert h.name h) {})
  have fnName := (lookup_function lookup).2
  have selected : image.allocation.frames.find? (·.function == fn.name) = some layout := by
    cases actual : image.allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, actual] at found
    | some frame =>
      have same : frame = layout := by simpa [requireSome, actual] using found
      exact congrArg some same
  have checked' : staticFrame p fn = .ok types := by
    cases actual : staticFrame p fn with
    | error e => simp [fromIR, actual, Except.mapError] at checked
    | ok frame =>
      have same : frame = types := by simpa [fromIR, actual, Except.mapError] using checked
      exact congrArg Except.ok same
  have context : CallRows.ContextAt p image ir ctx :=
    ⟨rfl, rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some selected,
      (by simpa using List.find?_some selected : layout.function = fn.name).trans fnName, checked', rfl⟩
  rcases List.mem_append.mp member with bodyMember | finishMember
  · obtain ⟨_, s3, _, h3⟩ := run_bind_ok h2
    cases entry : (fn.name == p.entry.function) <;>
      simp only [entry, atomicWide, literalWide, nozeroWide, Bool.not_true, Bool.false_eq_true, ite_true, ite_false] at h3
    all_goals
      obtain ⟨_, s4, _, h4⟩ := run_bind_ok h3
      obtain ⟨_, s5, _, h5⟩ := run_bind_ok h4
      obtain ⟨unitBody, s8, bodyRun, h8⟩ := run_bind_ok h5
      obtain ⟨_, s9, markReturn, h9⟩ := run_bind_ok h8
      obtain ⟨_, s10, addEnd, h10⟩ := run_bind_ok h9
      obtain ⟨bodyOutput, bodyBuilt, s8Eq⟩ := isolate (tail_statement _ _ _ _ _) bodyRun
      obtain ⟨suffix, _, outputEq⟩ := isolate (by flow_tail) h10
      have s9Eq : s9 = {s8 with items := .label (returnLabel fn.name) :: s8.items} :=
        (congrArg Prod.snd (Except.ok.inj markReturn)).symm
      let exits := Exits.mk (returnLabel fn.name) (returnLabel fn.name) (returnLabel fn.name)
      let endNode : SymbolicNode := ⟨fn.name, [], .endFunction, returnLabel fn.name, returnLabel fn.name,
        returnLabel fn.name, returnLabel fn.name, returnLabel fn.name⟩
      have s10Eq : s10 = {s9 with nodes := endNode :: s9.nodes} :=
        (congrArg Prod.snd (Except.ok.inj addEnd)).symm
      let bodySlice : FlowSlice spec (S4Homes.recipeStatement ctx [] exits .endFunction fn.body) := {
        fresh := s5.fresh, result := unitBody, output := bodyOutput,
        before := beforeItems ++ s5.items.reverse,
        after := .label (returnLabel fn.name) :: suffix.items.reverse ++ afterItems,
        run := bodyBuilt,
        items := by
          rw [fnItems, outputEq, s10Eq, s9Eq, s8Eq]
          simp only [appendTail, List.reverse_append, List.reverse_cons, List.append_assoc, List.cons_append,
            List.singleton_append, List.nil_append],
        nodes := by
          intro node member
          apply fnNodes node
          simp only [outputEq, s10Eq, s9Eq, s8Eq, appendTail, List.mem_append, List.mem_cons]
          exact Or.inr (Or.inr (Or.inl member)),
        calls := by
          intro site member
          apply fnCalls site
          simp only [outputEq, s10Eq, s9Eq, s8Eq, appendTail, List.mem_append]
          exact Or.inr (Or.inl member) }
      have endMember : endNode ∈ spec.symbolic.nodes := by
        apply fnNodes endNode
        rw [outputEq, s10Eq]
        exact List.mem_append_right _ List.mem_cons_self
      have marked : spec.labels[returnLabel fn.name]? = some bodySlice.finish := by
        have whole : spec.symbolic.items = (bodySlice.before ++ bodySlice.output.items.reverse) ++
            .label (returnLabel fn.name) :: (suffix.items.reverse ++ afterItems) := by
          simpa only [bodySlice, List.append_assoc, List.cons_append] using bodySlice.items
        have found := gatherLabels_mark (bodySlice.before ++ bodySlice.output.items.reverse)
          (suffix.items.reverse ++ afterItems) (returnLabel fn.name) spec.labels spec.bytes
          (by rw [← whole]; exact spec.gathered)
        simpa only [resume_itemBytes_append, FlowSlice.finish, FlowSlice.start] using found
      have endSourceMember : (⟨[], .endFunction, []⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn := by
        simp [ControlContext.function, ctx]
      have endTarget : FlowTarget p image ctx.fn [] bodySlice.finish :=
        FlowTarget.label ctx.fn ⟨[], .endFunction, []⟩ endSourceMember endNode endMember rfl rfl rfl _ marked
      have route := flow_statement p candidate image static spec ir ctx context fn.body [] [] exits source
        destinations name args location bodyMember recipeCall bodySlice
        (fun node member => List.mem_append_left _ member) endTarget
      exact ⟨ctx, context, route⟩
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finishMember
    rw [same] at recipeCall
    cases recipeCall

#print axioms static_resume_route

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
