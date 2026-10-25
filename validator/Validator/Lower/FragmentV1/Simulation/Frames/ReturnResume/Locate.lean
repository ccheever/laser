import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.Egress
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.StaticSlice
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.ImageKeys

/-!
[inferred] The actual saved link selects the certified resume stream.
This discharges location independently of result-copy invariant transport.
-- @ref LLP 0002.003#34-producers — connect suspended structural control, call metadata, and the real egress PC.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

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

theorem located_result_copy (image : Image) (ctx : Context) (callee : FunctionFrame)
    (front back : List (Name × Nat)) (pair : Name × Nat) (s : FragmentV1Machine.State)
    (located : Word.Located image ((front ++ pair :: back).flatMap (resultCopyCode ctx callee)) s) :
    Word.Located image (resultCopyCode ctx callee pair)
      (Word.execute (front.flatMap (resultCopyCode ctx callee)) s) := by
  rw [List.flatMap_append, List.flatMap_cons] at located
  exact ((Word.located_append image _ _ _).mp ((Word.located_append image _ _ _).mp located).2).1

theorem ready_resume_location (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (ready : ReturnReady p image a ir next s) :
    ∃ caller rest values callee ctx before after returned,
      ir.callers = caller :: rest ∧ returnValues ir values = .ok (.next next) ∧
      ContextAt p image (resumed ir caller rest) ctx ∧
      callee ∈ image.allocation.frames ∧ callee.function = ir.frame.function ∧
      caller.destinations.length = callee.results.length ∧
      returned = Word.execute (nestedReturn callee) s ∧ Word.Segment image s returned ∧
      DataRel p image a ir returned ∧ ResultSlots a callee values returned ∧
      image.intentions = before ++ resumeCode ctx callee caller.destinations ++ after ∧
      returned.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) ∧
      Word.Located image (registerCode ctx.frame true ctx.frame.homes) returned ∧
      Word.Located image ((caller.destinations.zip callee.results).flatMap (resultCopyCode ctx callee))
        (Word.execute (registerCode ctx.frame true ctx.frame.homes) returned) ∧
      (∀ pair ∈ caller.destinations.zip callee.results,
        contextHome ctx pair.1 = .ok (resumeHome ctx pair.1)) := by
  obtain ⟨values, callee, egressBefore, egressAfter, caller, rest, fn, source,
    destinations, args, location, site, data, returnedSource, callers, lookup, sourceMember,
    call, destinationsEq, tailEq, siteMember, siteCaller, siteCallee, sitePath, continuation,
    calleeMember, calleeFunction, slots, egressCode, egressPC, initialized, linkValue⟩ :=
    ready_saved_return p candidate image static a ir next s ready
  obtain ⟨ctx, actualCallee, before, after, context, actualMember, actualFunction,
    arity, instructions, generatedSite, lookups⟩ :=
    static_call_resume_slice p candidate image static (resumed ir caller rest) fn lookup source sourceMember
      destinations ir.frame.function args location call
  have sameCallee := layout_unique p candidate image static actualCallee callee actualMember calleeMember
    (actualFunction.trans calleeFunction.symm)
  subst actualCallee
  have siteSame := ReturnResume.call_boundary_unique p candidate image static site
    ⟨caller.frame.function, ir.frame.function, source.path, 4 * before.length, source.tail.headD .endFunction⟩
    siteMember generatedSite siteCaller sitePath
  have returnByte : site.returnByte = 4 * before.length := congrArg CallBoundary.returnByte siteSame
  obtain ⟨segment, returnedPC, returnedData, memory, init⟩ :=
    encoded_nestedReturn_data p candidate image static a ir s data callee calleeMember initialized
      (a.imageBase + BitVec.ofNat 64 site.returnByte) linkValue egressBefore egressAfter egressCode egressPC
  let returned := Word.execute (nestedReturn callee) s
  have pc : returned.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) := by
    simpa only [returnByte] using returnedPC
  have snapshot : returned.entry.input = a := by
    obtain ⟨ghost, related⟩ := returnedData
    exact related.snapshot.1
  have located : Word.Located image (resumeCode ctx callee destinations) returned :=
    located_linear_append image returned before _ after (resumeCode_linear ctx callee destinations)
      instructions (by simpa only [snapshot] using pc)
  have split := (Word.located_append image (registerCode ctx.frame true ctx.frame.homes)
    ((destinations.zip callee.results).flatMap (resultCopyCode ctx callee)) returned).mp located
  have resultSlots : ResultSlots a callee values returned := by
    have memory' : returned.machine.mem = s.machine.mem := memory
    have init' : returned.initialized = s.initialized := init
    simpa only [ResultSlots, SlotInitialized, memory', init'] using slots
  refine ⟨caller, rest, values, callee, ctx, before, after, returned, callers, returnedSource,
    context, calleeMember, calleeFunction, ?_, rfl, segment, returnedData, resultSlots,
    ?_, pc, split.1, ?_, ?_⟩
  · simpa only [destinationsEq] using arity
  · simpa only [destinationsEq] using instructions
  · simpa only [destinationsEq] using split.2
  · simpa only [destinationsEq] using lookups

#print axioms ready_resume_location
end Validator.Lower.FragmentV1.Simulation.Frames
