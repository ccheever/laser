import SClean.Split.Safety.CleanupControlDemand
import SClean.Split.Safety.TwinPosition

/-!
[inferred] The literal control-map certificate transports actual successors.
Shared branch predicates are separate semantic premises of this local rule.
-- @ref LLP 0002.003#34-producers — carry PCs through the shrinking map without assuming its injectivity.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

def controlMapping (index : Nat) (source target : Arm64.Instr) (kept : Bool) : Bool :=
  match source with
  | .branch .. | .branchCond .. | .testBranch .. | .branchReg .. | .adr .. =>
    kept && decide (target = Position.relocate index source)
  | .compareBranch _ _ _ offset =>
    !kept || decide (target = Position.relocate index source) ||
      decide (target = .branch false (Position.displacement index offset))
  | _ => true

theorem cleanup_control_mapping (index : Nat) (bound : index < 8985) (instruction : Arm64.Instr)
    (actual : Position.source index = instruction) :
    controlMapping index instruction (Position.target (Position.point index)) (Position.kept index) = true := by
  have checked := PositionSound.row_checked index bound
  simp only [Position.rowCheck,Bool.and_eq_true] at checked
  have control := checked.2
  change controlMapping index (Position.source index) (Position.target (Position.point index)) (Position.kept index) = true at control
  rw [actual] at control
  exact control

theorem cleanup_selected_pc (run : Run) (index next : Nat) (source target : Arm64.State) (offset : Addr) (predicate : Bool)
    (bound : index < 8985) (nextBound : next < 8985) (kept : Position.kept index = true)
    (sourcePC : source.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point index))
    (nextPC : (if predicate then source.pc+offset else source.pc+4) = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    (if predicate then target.pc+Position.displacement index offset else target.pc+4) =
      run.a.imageBase+BitVec.ofNat 64 (4*Position.point next) := by
  cases predicate with
  | true =>
    simp only [↓reduceIte] at nextPC ⊢
    have destination := relative_destination _ source index next offset nextBound sourcePC nextPC
    rw [targetPC]
    exact ControlExecution.relative run.a.imageBase index next offset nextBound destination
  | false =>
    simp only [Bool.false_eq_true,↓reduceIte] at nextPC ⊢
    have same := source_sequential_index _ source index next bound nextBound sourcePC nextPC
    rw [same,targetPC]
    exact ControlExecution.sequential run.a.imageBase index bound kept

theorem cleanup_conditional_successor (base : Addr) (index next : Nat) (source : Arm64.State) (offset : Addr) (predicate : Bool)
    (bound : index < 8985) (nextBound : next < 8985)
    (sourcePC : source.pc = base+BitVec.ofNat 64 (4*index))
    (nextPC : (if predicate then source.pc+offset else source.pc+4) = base+BitVec.ofNat 64 (4*next)) :
    next ∈ [index+1,(BitVec.ofNat 64 (4*index)+offset).toNat/4] := by
  cases predicate with
  | true =>
    simp only [↓reduceIte] at nextPC
    have destination := relative_destination base source index next offset nextBound sourcePC nextPC
    apply List.mem_cons_of_mem
    apply List.mem_singleton.mpr
    rw [destination]
    omega
  | false =>
    simp only [Bool.false_eq_true,↓reduceIte] at nextPC
    have same := source_sequential_index base source index next bound nextBound sourcePC nextPC
    rw [same]
    exact List.mem_cons_self

end SClean.Split.Safety
