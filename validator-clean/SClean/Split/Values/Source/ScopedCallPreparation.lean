/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallPreparation.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallArgumentCases
import S4Homes.Recipe.CallRows.CallEntry.Preparation

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem argument_prepared (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (param : Param) (arg : CallArg) (formal : param ∈ fn.params)
    (source : prepareArg ir.frame before param arg = .ok after)
    (invariant : SourcePrepared fn ir.state.nextCell ir.frame ir.state before)
    (ready : PreparedBindings image a ir callee before s)
    (descriptors : PreparedDescriptors a callee before s) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (recipePrepareArgument ctx callee param arg) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (callerBound : ∀ binding ∈ ir.frame.bindings, binding.cell < ir.state.nextCell) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ PreparedDescriptors a callee after t ∧
      LiveSlotsSame image a ir s t := by
  cases param with
  | value name =>
    cases arg with
    | inout names => simp [prepareArg] at source
    | buffer name => simp [prepareArg] at source
    | value expr =>
      obtain ⟨t, segment, related, endPC, bindings, live, same⟩ :=
        value_prepared scopeFrame codeBase p candidate image static smallFrame smallImage expressions a ir s ctx context data whole labels all bytes gathered pools resolved
          fn lookup callee member function fresh before after name expr formal source invariant ready start finish window pc callerBound
      have buffers : after.callee.buffers = before.callee.buffers := by
        cases argumentTransfer ir.frame before after (.value name) (.value expr) source <;> rfl
      refine ⟨t, segment, related, endPC, bindings, ?_, live⟩
      intro buffer bm
      rw [buffers] at bm
      exact ReadyDescriptor.transport a callee s t buffer (descriptors buffer bm) (fun home hm _ => same home hm)
  | inout names =>
    cases arg with
    | value expr => simp [prepareArg] at source
    | buffer name => simp [prepareArg] at source
    | inout actuals =>
      obtain ⟨t, segment, related, endPC, bindings, same, live⟩ :=
        inout_prepared scopeFrame codeBase p candidate image static smallFrame smallImage a ir s ctx context data whole labels all bytes gathered pools resolved
          fn lookup callee member function fresh before after names actuals formal source invariant ready start finish window pc
      have buffers : after.callee.buffers = before.callee.buffers := by
        cases argumentTransfer ir.frame before after (.inout names) (.inout actuals) source <;> rfl
      refine ⟨t, segment, related, endPC, bindings, ?_, live⟩
      intro buffer bm
      rw [buffers] at bm
      exact ReadyDescriptor.transport a callee s t buffer (descriptors buffer bm) (fun home hm _ => same home hm)
  | buffer spec =>
    cases arg with
    | value expr => simp [prepareArg] at source
    | inout actuals => simp [prepareArg] at source
    | buffer actual =>
      exact buffer_prepared scopeFrame codeBase p candidate image static smallFrame smallImage a ir s ctx context data whole labels all bytes gathered pools resolved
        callee member fresh before after spec actual source ready descriptors start finish window pc

theorem arguments_prepared (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (params : List Param) (args : List CallArg)
    (formals : ∀ param ∈ params, param ∈ fn.params)
    (source : prepareArgs ir.frame before params args = .ok after)
    (invariant : SourcePrepared fn ir.state.nextCell ir.frame ir.state before)
    (ready : PreparedBindings image a ir callee before s)
    (descriptors : PreparedDescriptors a callee before s) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.Recipe.CallRows.CallEntry.arguments ctx callee params args) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (callerNames : (ir.frame.bindings.map (·.decl.name)).Nodup)
    (callerCells : (ir.frame.bindings.map (·.cell)).Nodup)
    (callerBound : ∀ binding ∈ ir.frame.bindings, binding.cell < ir.state.nextCell) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      SourcePrepared fn ir.state.nextCell ir.frame ir.state after ∧
      PreparedBindings image a ir callee after t ∧ PreparedDescriptors a callee after t ∧
      LiveSlotsSame image a ir s t := by
  induction params generalizing before args s start with
  | nil =>
    cases args with
    | cons arg args => simp [prepareArgs] at source
    | nil =>
      have same : before = after := by simpa only [prepareArgs, pure, Except.pure, Except.ok.injEq] using source
      subst after
      have pureAction : S4Homes.Recipe.CallRows.CallEntry.arguments ctx callee [] [] = pure PUnit.unit := by rfl
      rw [pureAction] at window
      have endByte := S4Homes.Recipe.CallRows.CallEntry.window_pure whole PUnit.unit start finish window
      refine ⟨s, PublicSegments.refl image scopeFrame codeBase s, data, endByte.symm ▸ pc, invariant, ready, descriptors, ?_⟩
      intro frame active layout lm function offset slot
      exact ⟨rfl, by intros; rfl⟩
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at source
    | cons arg args =>
      cases first : prepareArg ir.frame before param arg with
      | error message => simp [prepareArgs, first, bind, Except.bind] at source
      | ok middle =>
        have rest : prepareArgs ir.frame middle params args = .ok after := by
          simpa only [prepareArgs, first, bind, Except.bind] using source
        obtain ⟨middleByte, firstWindow, restWindow⟩ :=
          S4Homes.Recipe.CallRows.CallEntry.argument_windows_cons whole ctx callee param params arg args start finish window
        obtain ⟨u, firstSegment, uData, uPC, uBindings, uDescriptors, firstLive⟩ :=
          argument_prepared scopeFrame codeBase p candidate image static smallFrame smallImage expressions a ir s ctx context data whole labels all bytes gathered pools resolved
            fn lookup callee member function fresh before middle param arg (formals param (by simp)) first invariant
            ready descriptors start middleByte firstWindow pc callerBound
        have uSource := sourcePrepared_arg fn ir.state.nextCell ir.frame ir.state before middle param arg first
          callerNames callerCells callerBound invariant
        obtain ⟨t, restSegment, tData, tPC, tSource, tBindings, tDescriptors, restLive⟩ :=
          ih u uData middle args (fun param hm => formals param (by simp [hm])) rest uSource uBindings uDescriptors
            middleByte restWindow uPC
        exact ⟨t, PublicSegments.trans firstSegment restSegment, tData, tPC, tSource, tBindings, tDescriptors,
          liveSlotsSame_trans image a ir s u t firstLive restLive⟩

#print axioms arguments_prepared
end SClean.Split.Values.Source.ScopedCall
