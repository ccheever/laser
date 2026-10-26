import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Pointer

/-!
[inferred] One inout field forwards the effective ancestor address, including
an already indirect caller formal. The actual checked lookups and pointer
store window determine the code; no copy-in/copy-out representation is used.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve alias identity across nested forwarding.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
open Simulation.Frames.CallEntry (liveSlotsSame_readOnly liveSlotsSame_trans)
set_option backward.isDefEq.respectTransparency false

def pointerArgument (ctx : Context) (callee : FunctionFrame) (name actual : Name) : Build Unit := do
  let source ← contextHome ctx actual
  if source.register.isSome then throw (.allocation "address-taken local allocated a register")
  homePointer ctx.frame source 0
  slot false 0 callee (← FragmentV1Alloc.home callee name).offset

theorem pointerArgument_code (ctx : Context) (callee : FunctionFrame) (name actual : Name)
    (source target : Home)
    (hs : contextHome ctx actual = .ok source) (ht : FragmentV1Alloc.home callee name = .ok target)
    (memory : source.register = none) :
    R3.ActionCode (pointerArgument ctx callee name actual) (forwardAddress ctx.frame source callee target.offset) := by
  unfold pointerArgument
  simp only [hs, ht, lift_ok, memory, Option.isSome_none, Bool.false_eq_true,
    ite_false, pure_bind]
  exact forwardAddress_recipe ctx.frame source callee target.offset

theorem pointerArgument_homes (whole : BuildState) (ctx : Context) (callee : FunctionFrame)
    (name actual : Name) (start finish : Nat)
    (window : Window whole (pointerArgument ctx callee name actual) start finish) :
    ∃ source target, contextHome ctx actual = .ok source ∧ FragmentV1Alloc.home callee name = .ok target ∧
      source.register = none := by
  obtain ⟨fresh, value, output, before, after, run, _⟩ := window
  unfold pointerArgument at run
  obtain ⟨source, hs, run⟩ := run_lift_ok _ _ _ _ run
  split at run
  · obtain ⟨_, _, failed, _⟩ := run_bind_ok run
    cases failed
  · rename_i notRegister
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨target, ht, _⟩ := run_lift_ok _ _ _ _ run
    refine ⟨source, target, hs, ht, ?_⟩
    cases register : source.register with
    | none => rfl
    | some r => simp [register] at notRegister

theorem pointer_setup (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (name actual : Name) (start finish : Nat)
    (window : Window whole (pointerArgument ctx callee name actual) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ source target t, contextHome ctx actual = .ok source ∧ FragmentV1Alloc.home callee name = .ok target ∧
      source.register = none ∧ Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (homeAddress a callee target) 8 = resultTarget a s ctx.frame source ∧
      SlotInitialized t (homeAddress a callee target) ∧
      (∀ previous ∈ callee.slots, previous ≠ target.offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t := by
  obtain ⟨source, target, sourceFound, targetFound, sourceMemory⟩ :=
    pointerArgument_homes whole ctx callee name actual start finish window
  have sourceMember := (contextHome_member p image ir ctx context actual source sourceFound).1
  have targetMember := (home_lookup callee name target targetFound).1
  have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved
    _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := ActionSliceAt.code image labels all _ start finish _
    (pointerArgument_code ctx callee name actual source target sourceFound targetFound sourceMemory)
    slice
  obtain ⟨ghostPC, original⟩ := data
  have located := Simulation.Expressions.located_slice image a s start _
    (forwardAddress_linear ctx.frame source callee target.offset) instructions aligned original.snapshot.1 pc
  have parts := (Word.located_append image (compactHomePointer ctx.frame source)
    (compactMemoryAt false .x 0 6 (callee.offset + target.offset)) s).mp located
  obtain ⟨middle, middleEq, pointerSegment, middleData, memory, initialized, pointer⟩ :=
    encoded_homePointer p candidate image static a ir s ⟨ghostPC, original⟩ ctx.frame context.2.2.2.2.2.1
      context.2.2.2.2.2.2.1 source sourceMember parts.1
  have storeLocated : Word.Located image (compactMemoryAt false .x 0 6 (callee.offset + target.offset)) middle := by
    simpa only [middleEq] using parts.2
  obtain ⟨t, same, storeSegment, resultData, stored, targetInitialized⟩ :=
    encoded_argument_store p candidate image static a ir middle middleData callee member fresh
      target.offset (home_is_slot callee target targetMember) 0 (by decide) storeLocated
  have wholeEq : t = Word.execute (forwardAddress ctx.frame source callee target.offset) s := by
    rw [same, middleEq, forwardAddress, Word.execute_append]
  refine ⟨source, target, t, sourceFound, targetFound, sourceMemory,
    pointerSegment.trans storeSegment, resultData, ?_, stored.trans pointer, targetInitialized, ?_, ?_⟩
  · rw [wholeEq, Word.execute_machine, linear_pc _ _ (forwardAddress_linear _ _ _ _), pc, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  · intro previous hp different
    have before : SlotSame s middle (a.frames + BitVec.ofNat 64 (callee.offset + previous)) :=
      ⟨congrArg (fun mem : Mem => mem.readLE _ 8) memory, fun j hj => congrFun initialized _⟩
    have base : middle.machine.x 6 = a.frames := by obtain ⟨_, related⟩ := middleData; exact related.frameBase
    have afterStore : SlotSame middle t (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
      rw [same]
      exact store_slotSame a middle 0 _ _ base (by decide)
        (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
          callee member previous target.offset hp (home_is_slot callee target targetMember) different)
    exact slotSame_trans s middle t _ before afterStore
  · apply liveSlotsSame_trans image a ir s middle t
    · exact liveSlotsSame_readOnly image a ir s middle memory initialized
    · rw [same]
      exact argument_store_liveSlotsSame p candidate image static a ir middle middleData callee member fresh
        target.offset (home_is_slot callee target targetMember) 0 (by decide)

#print axioms pointer_setup
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
