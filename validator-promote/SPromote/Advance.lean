import SPromote.Boundary
import SPromote.Checked
import SPromote.ContextSound
import SPromote.Initialization

/-!
[inferred] Non-call instruction cases share the same checked successor,
constant-flow and LR-origin transport. Each execution case supplies its local
machine effects, while this theorem consumes finite edge certificates once.
-- @ref LLP 0002.003#118-s4-the-route — share checked metadata composition across machine instruction cases.
-/
namespace SPromote.Advance
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index next : Nat)
    (source target : FragmentV1Machine.State) (instruction : Arm64.Instr) (targetCode : List Arm64.Instr)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (valid : Checked.RowValid position row instruction) (rowContext : row.context = context)
    (related : Boundary.Related frame code host context index source target)
    (rawShape : Static.effects instruction = some ⟨raw.uses,raw.definitions⟩)
    (supported : SummarySound.NoWriteback instruction)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw instruction next = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row instruction = true)
    (member : (context,next) ∈ row.successors)
    (sourcePC : (Word.exec instruction source).machine.pc = (code+72)+BitVec.ofNat 64 (4*next))
    (targetPC : (Word.execute targetCode target).machine.pc = code+BitVec.ofNat 64 (4*Target.point next))
    (placement : Placement.Related (Context.plan context) row.out
      (WordView.view 3238 frame (Word.exec instruction source).machine)
      (WordView.view 3238 frame (Word.execute targetCode target).machine))
    (sourceBase : (Word.exec instruction source).machine.x 6 = frame)
    (targetBase : (Word.execute targetCode target).machine.x 6 = frame)
    (stack : (Word.exec instruction source).machine.sp = (Word.execute targetCode target).machine.sp)
    (vectors : (Word.exec instruction source).machine.v = (Word.execute targetCode target).machine.v)
    (reserved : (Word.exec instruction source).machine.x 18 = (Word.execute targetCode target).machine.x 18 ∧
      (Word.exec instruction source).machine.x 29 = (Word.execute targetCode target).machine.x 29)
    (memory : MemoryFrame.EqualOn (Boundary.DataByte frame code)
      (Word.exec instruction source) (Word.execute targetCode target))
    (initialized : Initialization.LeOn (Initialization.Retained frame)
      (Word.exec instruction source) (Word.execute targetCode target))
    (sourceOrigins : ∀ location tag, Links.after (Links.atRow context index) row instruction location = some tag →
      Links.view frame (Word.exec instruction source).machine location = Links.sourceValue (code+72) host tag)
    (targetOrigins : ∀ location tag, Links.after (Links.atRow context index) row instruction location = some tag →
      Links.view frame (Word.execute targetCode target).machine location = Links.targetValue code host tag) :
    Boundary.Related frame code host context next
      (Word.exec instruction source) (Word.execute targetCode target) := by
  have constants := AbstractFlow.checked_edge (Abstract.atIndex index) raw instruction source.machine next
    constantEdge related.constants rawShape supported
  have sourceLinks := Links.edge_holds (Links.atRow context index) row instruction
    (Links.sourceValue (code+72) host) frame (Word.exec instruction source).machine linkEdge sourceOrigins (context,next) member
  have targetLinks := Links.edge_holds (Links.atRow context index) row instruction
    (Links.targetValue code host) frame (Word.execute targetCode target).machine linkEdge targetOrigins (context,next) member
  refine {
    sourcePC := sourcePC
    targetPC := targetPC
    live := ContextSound.successor_related row valid.edge (context,next) member _ _ (Context.plan context) placement
    sourceBase := sourceBase
    targetBase := targetBase
    stack := stack
    vectors := vectors
    reserved := reserved
    memory := fun address member => (memory address member).1
    initialized := fun address member => (memory address member).2
    retainedInit := ?_
    suspendedInit := ?_
    reachable := constants.1
    linkReachable := sourceLinks.1
    sourceLinks := sourceLinks.2
    targetLinks := targetLinks.2
    constants := constants.2 }
  · intro slot fixed byte bound before
    exact initialized _ ⟨slot,fixed,byte,bound,rfl⟩ before
  · intro parent call suspended location member byte bound
    exact Word.execute_initialized targetCode target _
      (related.suspendedInit parent call suspended location member byte bound)

#print axioms execute
end SPromote.Advance
