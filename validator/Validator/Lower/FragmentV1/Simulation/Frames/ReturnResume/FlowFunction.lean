import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.FlowLoop

/-!
[inferred] The root statement's normal continuation is the function's actual
end node. Extract both from one successful function build, then descend to
the suspended call with the structural normal-route induction.
-- @ref LLP 0002.003#34-producers — discharge resume-control routes from the complete syntactic certificate.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate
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
    (static : Static p candidate image) (ir : Config) (fn : Function)
    (lookup : p.function ir.frame.function = .ok fn)
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn)
    (destinations : List Name) (name : Name) (args : List CallArg) (location : Site)
    (call : source.source = .statement (.call destinations name args location)) :
    ∃ ctx, ContextAt p image ir ctx ∧ ResumeRoute p image ctx source destinations name := by
  obtain ⟨spec⟩ := syntaxImage_exists p candidate image static
  obtain ⟨fresh, output, beforeItems, afterItems, fnBuilt, fnItems, fnNodes, fnCalls⟩ :=
    lowerProgram_member spec.lowered lookup
  have fnRun : (lowerFunction p image.allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (lowerFunction p image.allocation fn).run {fresh} with
    | error e => simp [lowerFunctionState, actual, bind, Except.bind] at fnBuilt
    | ok pair =>
      rcases pair with ⟨unitValue, state⟩
      cases unitValue
      have same : state = output := by simpa [lowerFunctionState, actual, bind, Except.bind, pure, Except.pure] using fnBuilt
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  unfold lowerFunction at fnRun
  obtain ⟨layout, found, h1⟩ := run_lift_ok _ _ _ _ fnRun
  obtain ⟨types, checked, h2⟩ := run_lift_ok _ _ _ _ h1
  let ctx := Context.mk p image.allocation fn layout types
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
  have context : ContextAt p image ir ctx :=
    ⟨rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some selected,
      (by simpa using List.find?_some selected : layout.function = fn.name).trans fnName, checked', rfl⟩
  rcases List.mem_append.mp member with bodyMember | finishMember
  · obtain ⟨_, s3, _, h3⟩ := run_bind_ok h2
    cases entry : (fn.name == p.entry.function) <;> simp only [entry, ↓reduceIte] at h3
    all_goals
      obtain ⟨_, s4, _, h4⟩ := run_bind_ok h3
      obtain ⟨_, s5, _, h5⟩ := run_bind_ok h4
      obtain ⟨_, s6, _, h6⟩ := run_bind_ok h5
      obtain ⟨_, s7, _, h7⟩ := run_bind_ok h6
      obtain ⟨unitBody, s8, bodyRun, h8⟩ := run_bind_ok h7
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
      let bodySlice : FlowSlice spec (Certificate.statement ctx [] exits .endFunction fn.body) := {
        fresh := s7.fresh, result := unitBody, output := bodyOutput,
        before := beforeItems ++ s7.items.reverse,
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
        destinations name args location bodyMember call bodySlice
        (fun node member => List.mem_append_left _ member) endTarget
      exact ⟨ctx, context, route⟩
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finishMember
    rw [same] at call
    cases call

#print axioms static_resume_route
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
