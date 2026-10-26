import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Ready
import S4Homes.Recipe.CallRows.CallEntry.PrivateStore
import S4Homes.Recipe.CallRows.CallEntry.Value
import S4Homes.Recipe.CallRows.CallEntry.InoutPrepared

/-!
[inferred] Independent parameter-mode subrows. Their conclusions contain only
one argument's safe segment, prepared formals, and explicit memory framing.
-- @ref LLP 0002.003#118-s4-the-route — separate the three configured argument modes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Frames
open Simulation.Frames.CallEntry (SourcePrepared PreparedBindings ReadyBinding PreparedDescriptors ReadyDescriptor DescriptorSlotsSame)
set_option backward.isDefEq.respectTransparency false

theorem value_prepared (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (expressions : ExpressionCorrect p image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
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
    (window : Window whole (recipePrepareArgument ctx callee (.value name) (.value expr)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (callerBound : ∀ binding ∈ ir.frame.bindings, binding.cell < ir.state.nextCell) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ LiveSlotsSame image a ir s t ∧
      DescriptorSlotsSame a callee s t := by
  exact value_prepared_impl p candidate image static expressions a ir s ctx context data whole labels all bytes
    gathered pools resolved fn lookup callee member function fresh before after name expr param source invariant ready
    start finish window pc callerBound

theorem inout_prepared (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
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
    (window : Window whole (recipePrepareArgument ctx callee (.inout names) (.inout actuals)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ DescriptorSlotsSame a callee s t ∧
      LiveSlotsSame image a ir s t := by
  exact inout_prepared_impl p candidate image static a ir s ctx context data whole labels all bytes gathered pools resolved
    fn lookup callee member function fresh before after names actuals param source invariant ready start finish window pc

theorem buffer_prepared (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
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
    (window : Window whole (recipePrepareArgument ctx callee (.buffer spec) (.buffer actual)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ PreparedDescriptors a callee after t ∧
      LiveSlotsSame image a ir s t := by
  exact buffer_prepared_impl p candidate image static a ir s ctx context data whole labels all bytes gathered pools resolved
    callee member fresh before after spec actual source ready descriptors start finish window pc

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
