import SClean.Split.Safety.CallerProvenance
import SClean.Split.Safety.CleanupHeap

/-!
[inferred] Both caller permission provenance and the guarded pool extent are
closed facts about Run's actual source prefix.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — supply the source access facts consumed by local cleanup rows.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

structure AccessFacts (run : Run) (index : Nat) (source : FragmentV1Machine.State) : Prop where
  caller : index ≠ 4996 → ∀ event ∈ Lower.accesses (Position.source index) source.machine, FixedRange run.a event
  pool : index = 4996 →
    (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat ≤ (source.machine.x 0).toNat ∧
      (source.machine.x 0).toNat < (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat+309

theorem source_access_facts (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) (index : Nat)
    (coordinate : sourceIndex (sourceAt run head) = index) (actual : Position.source index = instruction) :
    AccessFacts run index (sourceAt run head) := by
  constructor
  · intro notPool
    rw [actual]
    exact source_caller_range run head tail instruction split (coordinate ▸ notPool)
  · intro atPool
    exact source_pool_inside run head tail instruction split (coordinate.trans atPool)

theorem represented_register (tracked : Nat → Prop) (values : Nat → Expressions.Term)
    (environment : Interpretation.Environment) (frame : Addr) (source : Arm64.State)
    (holds : Interpretation.Represents tracked values environment frame source) (register : Fin 31)
    (member : tracked register.val) : (values register.val).eval environment = source.x register := by
  have value := holds register.val member (by simp [Interpretation.valid,SPromote.WordView.valid,register.isLt])
  simpa only [Interpretation.view,show register.val ≠ 33 by have := register.isLt; omega,
    ↓reduceIte,SPromote.WordView.view,register.isLt,↓reduceDIte] using value

theorem source_pool_base_register (index : Nat) (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (actual : Position.source index = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
    (atPool : index = 4996) : base = 0 := by
  have site : Position.source 4996 = .memory true .b 0 0 (.offset 0) := by decide +kernel
  rw [atPool] at actual
  have same := actual.symm.trans site
  have address := congrArg (fun instruction => match instruction with | .memory _ _ _ base _ => base | _ => 31) same
  change Recipe.reg base = (0 : Arm64.Reg) at address
  apply Fin.ext
  change base.val = 0
  have numeric := congrArg BitVec.toNat address
  simpa only [Recipe.reg_toNat,show (0 : Arm64.Reg).toNat = 0 from rfl] using numeric

end SClean.Split.Safety
