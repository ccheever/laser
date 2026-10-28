import SClean.Split.Control.Invariant
import SClean.JointOrigins
import SClean.InitialOrigins
import SClean.ReturnSelection
import SClean.LinkRows

/-!
[inferred] A row outcome names the actual successor coordinate or the host
return. Origins describe relocated code addresses independently of data.
-- @ref LLP 0002.003#34-producers — retain return-matched graph coordinates in actual control execution.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal Links.proposal SPromote.Target.bundle bundle

def PCs (run : Run) (index : Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) : Prop :=
  (∀ placement, (sources placement).machine.pc = BitVec.ofNat 64 placement.val+BitVec.ofNat 64 (4*index)) ∧
    target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point index)

def Routed (run : Run) (row : Demand.Row) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) : Prop :=
  ∃ next : Nat × Nat, next ∈ row.successors ∧ PCs run next.2 sources target

def Finished (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) : Prop :=
  (∀ placement, (sources placement).machine.pc = host run) ∧ target.machine.pc = host run

theorem checked_successor (row : Demand.Row) (instruction : Arm64.Instr)
    (valid : DemandSound.Valid row instruction) (next : Nat × Nat)
    (member : next ∈ Demand.successors row instruction) : next ∈ row.successors :=
  Eq.mpr (congrArg (fun edges => next ∈ edges) valid.successors) member

structure Origins (run : Run) (context index : Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) : Prop where
  reachable : (Links.atRow context index).reachable = true
  source : ∀ placement, LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 placement.val) (host run))
    run.a.frames (Links.atRow context index) (sources placement).machine
  target : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (host run))
    run.a.frames (Links.atRow context index) target.machine

def AfterOrigins (run : Run) (facts : Links.Facts) (row : Demand.Row) (instruction : Arm64.Instr)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State) : Prop :=
  (∀ placement, ∀ q tag, Links.after facts row instruction q = some tag →
    SPromote.WordView.view 3238 run.a.frames (sources placement).machine q =
      ControlExecution.origin (BitVec.ofNat 64 placement.val) (host run) tag) ∧
  (∀ q tag, Links.after facts row instruction q = some tag →
    SPromote.WordView.view 3238 run.a.frames target.machine q =
      ControlExecution.targetOrigin run.a.imageBase (host run) tag)

theorem initial_pcs (run : Run) : PCs run 0 (reference run) run.target := by
  refine ⟨?_,?_⟩
  · intro placement
    change BitVec.ofNat 64 placement.val = BitVec.ofNat 64 placement.val+BitVec.ofNat 64 (4*0)
    simp
  · rw [PositionFacts.root]
    exact run.entry.pc

theorem initial_origins (run : Run) : Origins run 0 0 (reference run) run.target := by
  refine ⟨InitialOrigins.reachable,?_,?_⟩
  · intro placement
    apply InitialOrigins.holds
    change host run = run.target.machine.x 30
    exact host_initial run
  · apply InitialOrigins.holds
    change host run = run.target.machine.x 30
    exact host_initial run

theorem Origins.edge {run context index sources target} (origins : Origins run context index sources target)
    (row : Demand.Row) (instruction : Arm64.Instr) (nextSources : Placement run → FragmentV1Machine.State)
    (nextTarget : FragmentV1Machine.State)
    (checked : Links.rowCheck (Links.atRow context index) row = true)
    (after : AfterOrigins run (Links.atRow context index) row instruction nextSources nextTarget)
    (sourceInstruction : Position.source row.index = instruction)
    (next : Nat × Nat) (member : next ∈ row.successors) :
    Origins run next.1 next.2 nextSources nextTarget := by
  have edge : Links.edgeCheck (Links.atRow context index) row instruction = true := by
    simp only [Links.rowCheck,Bool.and_eq_true] at checked
    have control := checked.2
    simp only [origins.reachable,Bool.not_true,Bool.false_or,Bool.and_eq_true] at control
    rw [sourceInstruction] at control
    exact control.1
  let anchor : Placement run := ⟨run.base,run.space⟩
  have result := JointOrigins.edge _ _ run.a.frames _ row instruction (nextSources anchor).machine nextTarget.machine edge
    (after.1 anchor) after.2 next member
  refine ⟨result.1,?_,result.2.2⟩
  intro placement
  exact (LinksSound.edge _ row instruction _ run.a.frames (nextSources placement).machine edge
    (after.1 placement) next member).2

theorem selected_located (run : Run) (index : Nat) (bound : index < 8985)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (entry : target.entry = run.target.entry) (pc : PCs run index sources target) :
    Word.Located cleanImage (selected index).toList target := by
  unfold selected
  split
  · rename_i kept
    refine ⟨⟨Position.point index,?_,target_lookup index bound kept,?_⟩,trivial⟩
    · rw [DecodeFacts.instruction_count]
      exact target_bound index bound kept
    · rw [pc.2,entry,run.entry.canonical]
      rfl
  · trivial

theorem source_index (run : Run) (placement : Placement run) (index : Nat) (bound : index < 8985)
    (source : FragmentV1Machine.State) (certified : Certified run placement source)
    (pc : source.machine.pc = BitVec.ofNat 64 placement.val+BitVec.ofNat 64 (4*index)) :
    sourceIndex source = index := by
  apply sourceIndex_of_pc source index bound
  rw [certified.1]
  exact pc

#print axioms initial_origins
#print axioms selected_located
end SClean.Split.Control
