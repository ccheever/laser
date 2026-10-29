/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallArgumentCases.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallValue
import SClean.Split.Values.Source.ScopedCallInoutPrepared
import SClean.Split.Values.Source.ScopedCallBuffer
import S4Homes.Recipe.CallRows.CallEntry.ArgumentCases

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

theorem value_prepared (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (name : Name) (expr : Expr)
    (param : Param.value name ∈ fn.params)
    (source : prepareArg ir.frame before (.value name) (.value expr) = .ok after)
    (invariant : SourcePrepared fn ir.state.nextCell ir.frame ir.state before)
    (ready : PreparedBindings image a ir callee before s) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (recipePrepareArgument ctx callee (.value name) (.value expr)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (callerBound : ∀ binding ∈ ir.frame.bindings, binding.cell < ir.state.nextCell) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ LiveSlotsSame image a ir s t ∧
      DescriptorSlotsSame a callee s t := by
  exact value_prepared_impl scopeFrame codeBase p candidate image static smallFrame smallImage expressions a ir s ctx context data whole labels all bytes
    gathered pools resolved fn lookup callee member function fresh before after name expr param source invariant ready
    start finish window pc callerBound

theorem inout_prepared (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (names actuals : List Name) (param : Param.inout names ∈ fn.params)
    (source : prepareArg ir.frame before (.inout names) (.inout actuals) = .ok after)
    (invariant : SourcePrepared fn ir.state.nextCell ir.frame ir.state before)
    (ready : PreparedBindings image a ir callee before s) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (recipePrepareArgument ctx callee (.inout names) (.inout actuals)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ DescriptorSlotsSame a callee s t ∧
      LiveSlotsSame image a ir s t := by
  exact inout_prepared_impl scopeFrame codeBase p candidate image static smallFrame smallImage a ir s ctx context data whole labels all bytes gathered pools resolved
    fn lookup callee member function fresh before after names actuals param source invariant ready start finish window pc

theorem buffer_prepared (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (spec : BufferParam) (actual : Name)
    (source : prepareArg ir.frame before (.buffer spec) (.buffer actual) = .ok after)
    (ready : PreparedBindings image a ir callee before s)
    (descriptors : PreparedDescriptors a callee before s) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (recipePrepareArgument ctx callee (.buffer spec) (.buffer actual)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ PreparedDescriptors a callee after t ∧
      LiveSlotsSame image a ir s t := by
  exact buffer_prepared_impl scopeFrame codeBase p candidate image static smallFrame smallImage a ir s ctx context data whole labels all bytes gathered pools resolved
    callee member fresh before after spec actual source ready descriptors start finish window pc

#print axioms buffer_prepared
end SClean.Split.Values.Source.ScopedCall
