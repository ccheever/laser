import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.FlowFunction
import S4Homes.Recipe.CallRows.ReturnResume.ImageKeys
import S4Homes.Recipe.CallRows.ReturnResume.Copies
import S4Homes.Recipe.CallRows.ReturnResume.Reload

/-!
[observed] Port of S3's complete return-resumption assembly transported to S4. The
configured stream, full-width effects, suspended-register initialization and
complete caller control are each established by the imported proofs.
-- @ref LLP 0002.003#118-s4-the-route — compose the actual wide-home return path.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Machine Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option backward.isDefEq.respectTransparency false
theorem copyResult_linear (result : Nat) (layout : FunctionFrame) (home : Home) :
    linear (copyResult result layout home) = true := by
  unfold copyResult
  rw [linear_append, compactMemoryAt_linear, Bool.true_and]
  unfold R3.writeHomeCode
  split
  · simp [linear_append, compactMemoryAt_linear]
  · cases home.register with
    | none => exact compactMemoryAt_linear _ _ _ _ _
    | some r => rfl

theorem resultCopies_linear (ctx : Context) (callee : FunctionFrame) (pairs : List (Name × Nat)) :
    linear (pairs.flatMap (resultCopyCode ctx callee)) = true := by
  induction pairs with
  | nil => rfl
  | cons pair pairs ih =>
    rw [List.flatMap_cons, linear_append, resultCopyCode, copyResult_linear, ih]
    rfl

theorem resumeCode_linear (ctx : Context) (callee : FunctionFrame) (destinations : List Name) :
    linear (resumeCode ctx callee destinations) = true := by
  rw [resumeCode, linear_append, registerCode_linear, resultCopies_linear]
  rfl

theorem matches_of_nodeTasks (source : ControlContext.Node) (todo : List Task)
    (tasks : todo.map ControlContext.point = nodeTasks source) : source.matches todo := by
  cases point : source.source with
  | endFunction =>
    simp only [ControlContext.Node.matches, point]
    apply List.map_eq_nil_iff.mp
    simpa only [nodeTasks, point] using tasks
  | _ => simpa only [nodeTasks, ControlContext.Node.matches, point] using tasks


theorem stateRel_of_dataRel_current (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (data : R3.DataRel p image a ir s)
    (current : ControlContext.Current p image a ir s) : S4Homes.StateRel p image a ir s :=
  R3.dataRel_relabel data ir.todo current

theorem complete (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (homes : HomeLaws) : R3.ReturnResumeCorrect p image := by
  intro a ir next s ready _safe
  obtain ⟨values, callee, egressBefore, egressAfter, caller, rest, fn, source,
    destinations, args, location, site, data, returnedSource, callers, lookup, sourceMember,
    recipeCall, destinationsEq, tailEq, siteMember, siteCaller, siteCallee, sitePath, continuation,
    calleeMember, calleeFunction, slots, egressCode, egressPC, initialized, linkValue⟩ :=
    ready_saved_return p candidate image static a ir next s ready
  subst destinations
  obtain ⟨ctx, context, resumeRoute⟩ := static_resume_route p candidate image static
    (resumed ir caller rest) fn lookup source sourceMember caller.destinations ir.frame.function args location recipeCall
  obtain ⟨actualCallee, before, after, endByte, actualMember, actualFunction, arity, code,
    generatedSite, lookups, endEq, target⟩ := resumeRoute
  have sameCallee := layout_unique p candidate image static actualCallee callee actualMember calleeMember
    (actualFunction.trans calleeFunction.symm)
  subst actualCallee
  have callerName : ctx.fn.name = caller.frame.function := context.2.2.2.2.1
  have siteSame := call_boundary_unique p candidate image static site
    ⟨ctx.fn.name, ir.frame.function, source.path, 4 * before.length, source.tail.headD .endFunction⟩
    siteMember generatedSite (siteCaller.trans callerName.symm) sitePath
  have returnByte : site.returnByte = 4 * before.length := congrArg CallBoundary.returnByte siteSame
  obtain ⟨egress, returnedPC, returnedData, egressMemory, egressInit⟩ :=
    encoded_nestedReturn_data p candidate image static a ir s data callee calleeMember initialized
      (a.imageBase + BitVec.ofNat 64 site.returnByte) linkValue egressBefore egressAfter egressCode egressPC
  let returned := Word.execute (R3.nestedReturn callee) s
  have returnedPC : returned.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) := by
    simpa only [returnByte] using returnedPC
  have snapshot : returned.entry.input = a := by
    obtain ⟨ghost, related⟩ := returnedData
    exact related.snapshot.1
  have located : Word.Located image (resumeCode ctx callee caller.destinations) returned :=
    located_linear_append image returned before _ after (resumeCode_linear ctx callee caller.destinations)
      code (by simpa only [snapshot] using returnedPC)
  have locatedParts := (Word.located_append image (registerCode ctx.frame true ctx.frame.homes)
    ((caller.destinations.zip callee.results).flatMap (resultCopyCode ctx callee)) returned).mp located
  obtain ⟨reloaded, sameReload, reload, callerData, reloadMemory, reloadInit⟩ :=
    encoded_reload_resume_data p candidate image static a ir returned returnedData caller rest callers ctx context locatedParts.1
  have prepared : R3.ResultSlots a callee values reloaded := by
    have memory : reloaded.machine.mem = s.machine.mem := reloadMemory.trans egressMemory
    have init : reloaded.initialized = s.initialized := reloadInit.trans egressInit
    simpa only [R3.ResultSlots, Simulation.Frames.ResultSlots, SlotInitialized, memory, init] using slots
  obtain ⟨actualCaller, actualRest, actualCallers, _, _, assigned, nextFrame, nextTodo, nextCallers⟩ :=
    returnValues_next ir next values returnedSource
  obtain ⟨callerEq, restEq⟩ := List.cons.inj (actualCallers.symm.trans callers)
  subst actualCaller
  subst actualRest
  obtain ⟨copied, sameCopies, copies, copiedData, _⟩ := copy_assignments p candidate image static homes a
    (resumed ir caller rest) reloaded callerData ctx context callee calleeMember
    caller.destinations callee.results values next.state arity prepared.1 (fun _ member => member) lookups
    prepared.2 assigned (by simpa only [sameReload] using locatedParts.2)
  have nextEq : {resumed ir caller rest with state := next.state} = next := by
    cases next
    simp_all only [resumed]
  have nextData : R3.DataRel p image a next copied := nextEq ▸ copiedData
  have executed : copied = Word.execute (resumeCode ctx callee caller.destinations) returned := by
    rw [resumeCode, Word.execute_append, ← sameReload]
    exact sameCopies
  have copiedPC : copied.machine.pc = a.imageBase + BitVec.ofNat 64 endByte := by
    rw [executed, Word.execute_machine, linear_pc _ _ (resumeCode_linear ctx callee caller.destinations), returnedPC]
    simp only [endEq, BitVec.ofNat_add, BitVec.add_assoc]
  obtain ⟨targetSource, targetMember, node, nodeMember, nodeFunction, nodePath, nodePoint, tasks, route⟩ := target
  obtain ⟨t, joins, finalData, finalPC⟩ := route.run p a next copied nextData copiedPC
  have nextTasks : next.todo.map ControlContext.point = source.tail := by
    rw [nextTodo]
    exact tailEq
  have matched : targetSource.matches next.todo := matches_of_nodeTasks targetSource next.todo
    (nextTasks.trans tasks.symm)
  have lookupNext : p.function next.frame.function = .ok ctx.fn := by
    rw [nextFrame]
    exact context.2.2.2.1
  have functionNext : node.function = next.frame.function := by
    rw [nextFrame]
    exact nodeFunction.trans callerName
  have current : ControlContext.Current p image a next t :=
    ⟨ctx.fn, lookupNext, targetSource, targetMember, node, nodeMember, functionNext,
      nodePath, nodePoint, matched, finalPC⟩
  exact ⟨t, egress.trans (reload.trans (copies.trans joins)),
    stateRel_of_dataRel_current p image a next t finalData current⟩


#print axioms complete
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
