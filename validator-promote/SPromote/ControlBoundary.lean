import SPromote.Advance
import SPromote.ContextControl
import SPromote.OriginMachine

/-!
[inferred] Conditional and ordinary branches preserve all non-PC resources.
-- @ref LLP 0002.003#118-s4-the-route — share full-machine control framing without equating raw code pointers.
-/
namespace SPromote.ControlBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def supported : Arm64.Instr → Bool
  | .branch false _ | .branchCond .. | .compareBranch .. | .testBranch .. => true
  | _ => false

theorem control (instruction : Arm64.Instr) (eligible : supported instruction = true) :
    ControlFrame.supported instruction = true := by
  cases instruction with
  | branch link offset => cases link <;> simp_all [supported,ControlFrame.supported]
  | _ => cases eligible <;> first | rfl | contradiction

theorem definitions (position : Nat) (row : Context.Row) (instruction : Arm64.Instr)
    (eligible : supported instruction = true) (valid : Checked.RowValid position row instruction) : row.definitions = [] := by
  have effects := valid.effects
  have shape : ∃ uses, Context.demandEffects row instruction = some ⟨uses,[]⟩ := by
    cases instruction with
    | branch link offset => cases link <;> first | exact ⟨_,rfl⟩ | contradiction
    | branchCond condition offset => exact ⟨_,rfl⟩
    | compareBranch width nonzero register offset => exact ⟨_,rfl⟩
    | testBranch nonzero register bit offset => exact ⟨_,rfl⟩
    | _ => contradiction
  obtain ⟨uses,same⟩ := shape
  rw [same] at effects
  exact (congrArg Static.Effects.definitions (Option.some.inj effects)).symm

theorem frame (instruction : Arm64.Instr) (eligible : supported instruction = true) (state : Arm64.State)
    (index point : Nat) :
    (Arm64.exec instruction state).x = state.x ∧ (Arm64.exec instruction state).sp = state.sp ∧
    (Arm64.exec instruction state).v = state.v ∧
    (Arm64.exec (TargetCheck.relocated index point instruction) state).x = state.x ∧
    (Arm64.exec (TargetCheck.relocated index point instruction) state).sp = state.sp ∧
    (Arm64.exec (TargetCheck.relocated index point instruction) state).v = state.v := by
  cases instruction with
  | branch link offset => cases link <;> first | exact ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩ | contradiction
  | branchCond condition offset => exact ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  | compareBranch width nonzero register offset => exact ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  | testBranch nonzero register bit offset => exact ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  | _ => contradiction

theorem origins (values : Nat → Addr) (base : Addr) (facts : Links.Facts) (row : Context.Row)
    (instruction : Arm64.Instr) (eligible : supported instruction = true) (state : Arm64.State)
    (index point : Nat) (holds : Links.Holds values base facts state) :
    (∀ location tag, Links.after facts row instruction location = some tag →
      Links.view base (Arm64.exec instruction state) location = values tag) ∧
    (∀ location tag, Links.after facts row instruction location = some tag →
      Links.view base (Arm64.exec (TargetCheck.relocated index point instruction) state) location = values tag) := by
  cases instruction with
  | branch link offset => cases link <;> first | exact ⟨holds,holds⟩ | contradiction
  | branchCond condition offset => exact ⟨holds,holds⟩
  | compareBranch width nonzero register offset => exact ⟨holds,holds⟩
  | testBranch nonzero register bit offset => exact ⟨holds,holds⟩
  | _ => contradiction

theorem no_stores (instruction : Arm64.Instr) (eligible : supported instruction = true) (state : Arm64.State)
    (index point : Nat) :
    Arm64.Conformance.stores instruction state = [] ∧
    Arm64.Conformance.stores (TargetCheck.relocated index point instruction) state = [] := by
  cases instruction with
  | branch link offset => cases link <;> first | exact ⟨rfl,rfl⟩ | contradiction
  | branchCond condition offset => exact ⟨rfl,rfl⟩
  | compareBranch width nonzero register offset => exact ⟨rfl,rfl⟩
  | testBranch nonzero register bit offset => exact ⟨rfl,rfl⟩
  | _ => contradiction

theorem execute (frame code host : Addr) (context index next : Nat)
    (source target : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (valid : Checked.RowValid position row instruction) (eligible : supported instruction = true)
    (rawShape : Static.effects instruction = some ⟨raw.uses,raw.definitions⟩)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw instruction next = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row instruction = true)
    (member : (context,next) ∈ row.successors)
    (sourcePC : (Word.exec instruction source).machine.pc = (code+72)+BitVec.ofNat 64 (4*next))
    (targetPC : (Word.exec (TargetCheck.relocated index (Target.point index) instruction) target).machine.pc =
      code+BitVec.ofNat 64 (4*Target.point next))
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context next (Word.exec instruction source)
      (Word.exec (TargetCheck.relocated index (Target.point index) instruction) target) := by
  let targetInstruction := TargetCheck.relocated index (Target.point index) instruction
  have left := ControlBoundary.frame instruction eligible source.machine index (Target.point index)
  have right := ControlBoundary.frame instruction eligible target.machine index (Target.point index)
  have placed := ContextControl.related position row frame 3238 source.machine target.machine instruction valid
    (control instruction eligible) index (Target.point index) (definitions position row instruction eligible valid)
    (by simpa only [rowAt,rowContext] using related.live)
  have sourceFrame := MemoryFrame.no_stores (Boundary.DataByte frame code) instruction source (no_stores instruction eligible source.machine index (Target.point index)).1
  have targetFrame := MemoryFrame.no_stores (Boundary.DataByte frame code) targetInstruction target (no_stores instruction eligible target.machine index (Target.point index)).2
  apply Advance.execute frame code host context index next source target instruction [targetInstruction]
    position row raw valid rowContext related rawShape (by
      cases instruction with
      | branch link offset => cases link <;> trivial
      | _ => trivial) constantEdge linkEdge member sourcePC targetPC
  · simpa only [rowContext,Word.exec,Word.execute,targetInstruction] using placed
  · exact congrFun left.1 6 |>.trans related.sourceBase
  · exact congrFun right.2.2.2.1 6 |>.trans related.targetBase
  · exact left.2.1.trans (related.stack.trans right.2.2.2.2.1.symm)
  · exact left.2.2.1.trans (related.vectors.trans right.2.2.2.2.2.symm)
  · exact ⟨(congrFun left.1 18).trans (related.reserved.1.trans (congrFun right.2.2.2.1 18).symm),
      (congrFun left.1 29).trans (related.reserved.2.trans (congrFun right.2.2.2.1 29).symm)⟩
  · exact MemoryFrame.pair_frame _ source target _ _
      (fun address member => ⟨related.memory address member,related.initialized address member⟩) sourceFrame targetFrame
  · apply Initialization.common_writes _ source target instruction targetInstruction
      ((no_stores instruction eligible source.machine index (Target.point index)).1.trans (no_stores instruction eligible target.machine index (Target.point index)).2.symm)
      (Initialization.retained_of_slots frame source target related.retainedInit)
  · exact (origins _ frame _ row instruction eligible source.machine index (Target.point index) related.sourceLinks).1
  · exact (origins _ frame _ row instruction eligible target.machine index (Target.point index) related.targetLinks).2

#print axioms execute
end SPromote.ControlBoundary
