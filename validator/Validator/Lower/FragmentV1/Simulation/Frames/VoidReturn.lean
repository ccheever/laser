import Validator.Lower.FragmentV1.Simulation.Frames.Return

/-!
[inferred] Compose actual saved-link egress with the caller's encoded reloads.
The source pop and every StateRel field are proved. Certificate extraction
must still establish both instruction locations and the resumed control node.
-- @ref LLP 0002.003#34-producers — assemble the word and invariant parts of a void frame pop.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine
set_option backward.isDefEq.respectTransparency false

theorem encoded_void_return (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (caller : Caller) (rest : List Caller)
    (callers : ir.callers = caller :: rest) (callee callerLayout : FunctionFrame)
    (calleeMember : callee ∈ image.allocation.frames)
    (callerMember : callerLayout ∈ image.allocation.frames)
    (callerFunction : callerLayout.function = caller.frame.function)
    (linkInitialized : SlotInitialized s (a.frames + BitVec.ofNat 64 (callee.offset + callee.savedLink)))
    (target : Addr) (linkValue : s.machine.mem.readLE
      (a.frames + BitVec.ofNat 64 (callee.offset + callee.savedLink)) 8 = target)
    (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ nestedReturn callee ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length))
    (reloadLocated : Word.Located image (registerCode callerLayout true callerLayout.homes)
      (Word.execute (nestedReturn callee) s))
    (control : ControlContext.Current p image a (resumed ir caller rest)
      (Word.execute (registerCode callerLayout true callerLayout.homes)
        (Word.execute (nestedReturn callee) s))) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a (resumed ir caller rest) t := by
  obtain ⟨returned, sameReturn, returnSegment, _, data, returnMemory, returnInit, returnEntry,
    returnBase, returnStack, returnReserved⟩ := encoded_nestedReturn p candidate image static a ir s related
      callee calleeMember linkInitialized target linkValue before after instructions pc
  have located : Word.Located image (registerCode callerLayout true callerLayout.homes) returned := by
    simpa only [sameReturn] using reloadLocated
  obtain ⟨t, sameReload, reloadSegment, memory, initialized, entry, registers, base, stack, reserved⟩ :=
    encoded_reload p candidate image static a ir returned data caller.frame (by simp [callers])
      callerLayout callerMember callerFunction located
  refine ⟨t, returnSegment.trans reloadSegment,
    stateRel_pop_void p image a ir s t caller rest related callers
      (memory.trans returnMemory) (initialized.trans returnInit) (entry.trans returnEntry)
      ?_ (base.trans returnBase) (stack.trans returnStack) ?_ ?_⟩
  · intro layout hl function home hm r register
    have sameLayout := layout_unique p candidate image static layout callerLayout hl callerMember
      (function.trans callerFunction.symm)
    subst layout
    exact (registers home hm r register).trans (congrArg (fun m => m.readLE (homeAddress a callerLayout home) 8) returnMemory)
  · exact ⟨reserved.1.trans returnReserved.1, reserved.2.1.trans returnReserved.2.1,
      fun r lo hi => (reserved.2.2 r lo hi).trans (returnReserved.2.2 r lo hi)⟩
  · simpa only [sameReload, sameReturn] using control

#print axioms encoded_void_return

end Validator.Lower.FragmentV1.Simulation.Frames
