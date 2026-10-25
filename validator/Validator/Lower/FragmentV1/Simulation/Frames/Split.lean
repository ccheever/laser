import Validator.Lower.FragmentV1.Simulation.Frames.Return

/-!
[inferred] Four independent frame-transfer obligations. Return preparation
ends before the saved-link load; both source return forms share that boundary.
Only the contracts live here, so each implementation can use a disjoint prefix.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — split small call/return transitions without a callee summary.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1

/-- Full, canonical eight-byte results, in the callee's dedicated result slots.
Arity is explicit: a truncated zip must not hide a missing result. -/
def ResultSlots (a : EntryInput) (layout : FunctionFrame) (values : List Value)
    (s : FragmentV1Machine.State) : Prop :=
  layout.results.length = values.length ∧
  ∀ offset value, (offset, value) ∈ layout.results.zip values →
    let addr := a.frames + BitVec.ofNat 64 (layout.offset + offset)
    SlotInitialized s addr ∧ s.machine.mem.readLE addr 8 = valueBits value

/-- Immediately before the callee's egress. The source return has succeeded,
but machine result copies have not run. DataRel retains the *callee* and all
its suspended callers; the actual PC is the located nestedReturn slice.
No execution, caller reactivation, or post-return StateRel is assumed. -/
def ReturnReady (p : Program) (image : Image) (a : EntryInput)
    (ir next : Config) (s : FragmentV1Machine.State) : Prop :=
  ∃ (values : List Value) (layout : FunctionFrame) (before after : List Arm64.Instr),
    DataRel p image a ir s ∧
    returnValues ir values = .ok (.next next) ∧
    layout ∈ image.allocation.frames ∧ layout.function = ir.frame.function ∧
    ResultSlots a layout values s ∧
    image.intentions = before ++ nestedReturn layout ++ after ∧
    s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)

/-- Spill, prepare arguments left to right, BL, save LR, initialize homes and
parameter registers, and establish the complete callee StateRel. -/
def CallEntryCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s destinations callee args site tail,
    StateRel p image a ir s →
    ir.todo = .stmt (.call destinations callee args site) :: tail →
    prepareCall p {ir with todo := tail} destinations callee args = .ok next →
    SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

/-- Evaluate and store all explicit results, preserving earlier stores and
live metadata, then execute the branch to the located callee egress. -/
def ExplicitReturnCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s expressions values tail,
    StateRel p image a ir s →
    ir.todo = .stmt (.ret expressions) :: tail →
    evalList ir.frame ir.state expressions = .ok values →
    returnValues {ir with todo := tail} values = .ok (.next next) →
    SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ ReturnReady p image a ir next t

/-- An empty task list in a void callee is already at egress. This obligation
also identifies its concrete layout and proves that its result-slot list is empty. -/
def ImplicitReturnCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → ir.todo = [] → ir.frame.results = [] →
    returnValues ir [] = .ok (.next next) →
    SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ ReturnReady p image a ir next t

/-- Load the callee's own saved link, RET, reload the caller, copy the result
slots to destinations (including ancestor aliases), and restore full control. -/
def ReturnResumeCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, ReturnReady p image a ir next s →
    SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

end Validator.Lower.FragmentV1.Simulation.Frames
