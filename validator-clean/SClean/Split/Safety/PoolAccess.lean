import SClean.Split.Safety.PoolAddress

/-!
[inferred] Source pool geometry is now a closed consequence of Run. Target
pool initialization holds at every projected prefix by monotonicity of ghosts.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect globally guarded source reads to actual target permission.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Expressions Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def sourceAt (run : Run) (head : List Arm64.Instr) : FragmentV1Machine.State :=
  Word.execute head (ReferenceEntry.state run.a run.base run.target)

def targetAt (run : Run) (head : List Arm64.Instr) : FragmentV1Machine.State :=
  Word.execute (project head (ReferenceEntry.state run.a run.base run.target)) run.target

theorem source_pool_pc (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) (atPool : sourceIndex (sourceAt run head) = 4996) :
    (sourceAt run head).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*4996) := by
  have located := run.located
  rw [split,Word.located_append] at located
  obtain ⟨index,bound,_,pc⟩ := source_instruction _ _ located.2.1
  have coordinate := sourceIndex_of_pc (sourceAt run head) index bound pc
  rw [atPool] at coordinate
  subst index
  have entry : (sourceAt run head).entry.input.imageBase = BitVec.ofNat 64 run.base := by
    rw [sourceAt,Word.execute_entry]
    rfl
  change (sourceAt run head).machine.pc = (sourceAt run head).entry.input.imageBase+BitVec.ofNat 64 (4*4996) at pc
  rw [entry] at pc
  exact pc

theorem source_pool_address (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) (atPool : sourceIndex (sourceAt run head) = 4996) :
    (sourceAt run head).machine.x 0 =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+(sourceAt run head).machine.x 9 := by
  have history := source_prefix_history run head tail instruction split
  change GuardHistory (sourceIndex (sourceAt run head)) (sourceAt run head).machine at history
  rw [atPool] at history
  have address := guarded_source_address _ history
  rw [source_pool_pc run head tail instruction split atPool] at address
  bv_omega

theorem source_pool_inside (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) (atPool : sourceIndex (sourceAt run head) = 4996) :
    (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat ≤ ((sourceAt run head).machine.x 0).toNat ∧
      ((sourceAt run head).machine.x 0).toNat < (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat+309 := by
  have bound := source_pool_bound run head tail instruction split atPool
  have initial := Boundary.initial run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space
  change ((sourceAt run head).machine.x 9).toNat < 309 at bound
  have numeric : (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+(sourceAt run head).machine.x 9).toNat =
      (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat+((sourceAt run head).machine.x 9).toNat := by
    rw [BitVec.toNat_add,Nat.mod_eq_of_lt (by have nowrap := initial.sourcePoolNoWrap; omega)]
  rw [source_pool_address run head tail instruction split atPool,numeric]
  omega

theorem target_pool_initialized (run : Run) (head : List Arm64.Instr) (byte : Nat) (bound : byte < 309) :
    (targetAt run head).initialized (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte) = true := by
  have initial := Boundary.initial run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space
  exact Word.execute_initialized _ _ _ (initial.pool byte bound).2.2

theorem relocated_run_pool_read (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) (atPool : sourceIndex (sourceAt run head) = 4996)
    (environment : Environment) (left right : Term)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940)
      (run.a.imageBase+BitVec.ofNat 64 24108))
    (shape : Symbolic.poolAddress left right = true)
    (sourceAddress : left.eval environment = (sourceAt run head).machine.x 0) :
    FragmentV1Machine.AccessAllowed (targetAt run head) ⟨true,right.eval environment,1⟩ := by
  have initial := Boundary.initial run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space
  apply relocated_pool_read run.a (targetAt run head) environment _ _ left right bases shape
  · rw [sourceAddress]
    exact source_pool_inside run head tail instruction split atPool
  · rw [targetAt,Word.execute_entry]
    exact initial.targetRegions
  · exact PoolGeometry.clean_pools _ _ run.entry
  · exact initial.targetPoolNoWrap
  · exact target_pool_initialized run head

end SClean.Split.Safety
