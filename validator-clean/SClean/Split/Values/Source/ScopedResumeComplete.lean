/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedResumeComplete.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedResumeEgress
import SClean.Split.Values.Source.ScopedResumeReload
import SClean.Split.Values.Source.ScopedResumeCopies
import SClean.Split.Values.Source.ScopedResumeRoute
import SClean.Split.Values.Source.ScopedFrameContracts
import S4Homes.Recipe.CallRows.ReturnResume.Complete

/-!
[inferred] Strengthen caller resumption with private-home scope while reusing
its exact endpoint, full relation and suspended-register initialization proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain public scope through actual caller reloads and result assignments.
-/
namespace SClean.Split.Values.Source.ScopedResume
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.ReturnResume
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem complete (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (homes : HomeLaws) : ScopedFrames.ReturnResumeCorrect scopeFrame codeBase p image := by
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
    encoded_nestedReturn_data scopeFrame codeBase p candidate image static smallFrame a ir s data callee calleeMember initialized
      (a.imageBase + BitVec.ofNat 64 site.returnByte) linkValue egressBefore egressAfter egressCode egressPC
  let returned := Word.execute (R3.nestedReturn callee) s
  have returnedPC : returned.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) := by
    simpa only [returnByte] using returnedPC
  have snapshot : returned.entry.input = a := by
    obtain ⟨ghost, related⟩ := returnedData
    exact related.snapshot.1
  have located : Word.Located image (S4Homes.Recipe.CallRows.ReturnResume.resumeCode ctx callee caller.destinations) returned :=
    located_linear_append image returned before _ after (resumeCode_linear ctx callee caller.destinations)
      code (by simpa only [snapshot] using returnedPC)
  have locatedParts := (Word.located_append image (registerCode ctx.frame true ctx.frame.homes)
    ((caller.destinations.zip callee.results).flatMap (S4Homes.Recipe.CallRows.ReturnResume.resultCopyCode ctx callee)) returned).mp located
  have reloadBound : 4*(registerCode ctx.frame true ctx.frame.homes).length < 2^64 := by
    have length := congrArg List.length code
    simp only [S4Homes.Recipe.CallRows.ReturnResume.resumeCode,List.length_append] at length
    omega
  obtain ⟨reloaded, sameReload, reload, callerData, reloadMemory, reloadInit⟩ :=
    encoded_reload_resume_data scopeFrame codeBase p candidate image static smallFrame smallImage a ir returned returnedData caller rest callers ctx context reloadBound locatedParts.1
  have prepared : R3.ResultSlots a callee values reloaded := by
    have memory : reloaded.machine.mem = s.machine.mem := reloadMemory.trans egressMemory
    have init : reloaded.initialized = s.initialized := reloadInit.trans egressInit
    simpa only [R3.ResultSlots, Simulation.Frames.ResultSlots, SlotInitialized, memory, init] using slots
  obtain ⟨actualCaller, actualRest, actualCallers, _, _, assigned, nextFrame, nextTodo, nextCallers⟩ :=
    returnValues_next ir next values returnedSource
  obtain ⟨callerEq, restEq⟩ := List.cons.inj (actualCallers.symm.trans callers)
  subst actualCaller
  subst actualRest
  obtain ⟨copied, sameCopies, copies, copiedData, _⟩ := copy_assignments scopeFrame codeBase p candidate image static smallFrame smallImage homes a
    (resumed ir caller rest) reloaded callerData ctx context callee calleeMember
    caller.destinations callee.results values next.state arity prepared.1 (fun _ member => member) lookups
    prepared.2 assigned (by simpa only [sameReload] using locatedParts.2)
  have nextEq : {resumed ir caller rest with state := next.state} = next := by
    cases next
    simp_all only [resumed]
  have nextData : R3.DataRel p image a next copied := nextEq ▸ copiedData
  have executed : copied = Word.execute (S4Homes.Recipe.CallRows.ReturnResume.resumeCode ctx callee caller.destinations) returned := by
    rw [S4Homes.Recipe.CallRows.ReturnResume.resumeCode, Word.execute_append, ← sameReload]
    exact sameCopies
  have copiedPC : copied.machine.pc = a.imageBase + BitVec.ofNat 64 endByte := by
    rw [executed, Word.execute_machine, linear_pc _ _ (resumeCode_linear ctx callee caller.destinations), returnedPC]
    simp only [endEq, BitVec.ofNat_add, BitVec.add_assoc]
  obtain ⟨targetSource, targetMember, node, nodeMember, nodeFunction, nodePath, nodePoint, tasks, route⟩ := target
  obtain ⟨t, joins, finalData, finalPC⟩ := route_run scopeFrame codeBase route p a next copied nextData copiedPC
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
  exact ⟨t, PublicSegments.trans egress (PublicSegments.trans reload (PublicSegments.trans copies joins)),
    stateRel_of_dataRel_current p image a next t finalData current⟩


#print axioms complete
end SClean.Split.Values.Source.ScopedResume
