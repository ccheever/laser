import SClean.Split.Safety.CleanupFacts
import SClean.Split.Safety.CallEdgesComplete

/-!
[inferred] Local control and saved-link provenance are carried only to make
the pool ADR and later access operands meaningful. This is no other row's
proof and assumes no target path premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain relocation-aware PCs in the safety induction.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal

structure CleanupControl (run : Run) (context index : Nat) (source target : FragmentV1Machine.State) : Prop where
  sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point index)
  sourceOrigins : LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30))
    run.a.frames (Links.atRow context index) source.machine
  targetOrigins : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30))
    run.a.frames (Links.atRow context index) target.machine
  reachable : (Links.atRow context index).reachable = true

theorem cleanup_control_initial (run : Run) : CleanupControl run 0 0 (ReferenceEntry.state run.a run.base run.target) run.target := by
  have initial := Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space
  exact ⟨initial.sourcePC,initial.targetPC,initial.sourceOrigins,initial.targetOrigins,initial.linkReachable⟩

theorem cleanup_edge_check (facts : Links.Facts) (row : Demand.Row)
    (checked : Links.rowCheck facts row = true) (reachable : facts.reachable = true) :
    Links.edgeCheck facts row (Position.source row.index) = true := by
  simp only [Links.rowCheck,Bool.and_eq_true] at checked
  have control := checked.2
  rw [reachable] at control
  simp only [Bool.not_true,Bool.false_or,Bool.and_eq_true] at control
  exact control.1

theorem noncall_word_view (frame : Addr) (state : Arm64.State) (instruction : Arm64.Instr)
    (eligible : RegisterControl.supported instruction = true) :
    SPromote.WordView.view 3238 frame (Arm64.exec instruction state) = SPromote.WordView.view 3238 frame state := by
  cases instruction with
  | branch link offset => cases link <;> first | rfl | contradiction
  | branchCond condition offset => rfl
  | compareBranch width nonzero register offset => rfl
  | testBranch nonzero register bit offset => rfl
  | branchReg register returned => rfl
  | _ => contradiction

theorem noncall_origin_frame (values : Nat → Addr) (frame : Addr) (facts : Links.Facts) (state : Arm64.State)
    (instruction : Arm64.Instr) (eligible : RegisterControl.supported instruction = true)
    (holds : LinksSound.Holds values frame facts state) : LinksSound.Holds values frame facts (Arm64.exec instruction state) := by
  intro q tag known
  change SPromote.WordView.view 3238 frame (Arm64.exec instruction state) q = _
  rw [noncall_word_view frame state instruction eligible]
  exact holds q tag known

theorem cleanup_origin_edge (run : Run) (context index nextContext nextIndex : Nat)
    (source target : FragmentV1Machine.State) (instruction : Arm64.Instr) (next : Option Arm64.Instr)
    (checked : Links.edgeCheck (Links.atRow context index) (Demand.rowAt context index) instruction = true)
    (member : (nextContext,nextIndex) ∈ (Demand.rowAt context index).successors)
    (sourceAfter : ∀ q tag, Links.after (Links.atRow context index) (Demand.rowAt context index) instruction q = some tag →
      SPromote.WordView.view 3238 run.a.frames (Word.exec instruction source).machine q =
        ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30) tag)
    (targetAfter : ∀ q tag, Links.after (Links.atRow context index) (Demand.rowAt context index) instruction q = some tag →
      SPromote.WordView.view 3238 run.a.frames (execOptional next target).machine q =
        ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30) tag)
    (sourcePC : (Word.exec instruction source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex))
    (targetPC : (execOptional next target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex)) :
    CleanupControl run nextContext nextIndex (Word.exec instruction source) (execOptional next target) := by
  have origins := JointOrigins.edge _ _ run.a.frames (Links.atRow context index) (Demand.rowAt context index) instruction
    (Word.exec instruction source).machine (execOptional next target).machine checked sourceAfter targetAfter (nextContext,nextIndex) member
  exact ⟨sourcePC,targetPC,origins.2.1,origins.2.2,origins.1⟩

end SClean.Split.Safety
