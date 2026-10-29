import SShape.Split.Control.OrdinaryFacts

/-! [inferred] Conditional branches, direct non-link branches and RET change
only PC. Their live data is carried along the checked actual successor edge.
-- @ref LLP 0002.003#34-producers — separate control-PC selection from data and heap framing.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def pcOnly : Instr → Bool
  | .branch false _ | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => false

 theorem pc_only_register (instruction : Instr) (eligible : pcOnly instruction = true) (state : Arm64.State) (q : Fin 31) :
    (Arm64.exec instruction state).x q = state.x q := by
  cases instruction <;> simp only [pcOnly] at eligible <;> first | contradiction | rfl | skip
  rename_i link off
  cases link <;> first | rfl | contradiction

 theorem pc_only_flags (instruction : Instr) (eligible : pcOnly instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).flags = state.flags := by
  cases instruction <;> simp only [pcOnly] at eligible <;> first | contradiction | rfl | skip
  rename_i link off
  cases link <;> first | rfl | contradiction

 theorem pc_only_free (instruction : Instr) (eligible : pcOnly instruction = true) : nonStoring instruction = true := by
  cases instruction <;> simp only [pcOnly] at eligible <;> first | contradiction | rfl

 theorem pc_only_definitions (index : Nat) (ordinary : ordinary index = true)
    (eligible : pcOnly (Certificate.source index) = true) : (actualEffects index).2 = [] := by
  rw [ordinary_effects index ordinary]
  generalize actual : Certificate.source index = instruction at eligible ⊢
  cases instruction <;> simp only [pcOnly] at eligible <;> first | contradiction | rfl | skip
  rename_i link off
  cases link <;> first | rfl | contradiction

 theorem pc_only_heap (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (left : pcOnly (Certificate.source index) = true) (right : pcOnly (Certificate.target (point index)) = true) :
    Heap run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
  apply no_stores_heap run source target heap _ _ (source_singleton run index source target heap normal)
    (ordinary_target_located run index source target heap normal ordinary)
    (by intro instruction member; cases List.mem_singleton.mp member; exact pc_only_free _ left)
    (by intro instruction member; cases List.mem_singleton.mp member; exact pc_only_free _ right)
  change ReturnOrigin run ((Arm64.exec (Certificate.source index) source.machine).x 30)
    ((Arm64.exec (Certificate.target (point index)) target.machine).x 30)
  rw [pc_only_register _ left source.machine 30,pc_only_register _ right target.machine 30]
  exact heap.link

 theorem pc_only_data (run : Run) (index next : Nat) (source target : FragmentV1Machine.State)
    (normal : Normal run index source target) (ordinary : ordinary index = true)
    (member : next ∈ realNext liveData.calls index)
    (left : pcOnly (Certificate.source index) = true) (right : pcOnly (Certificate.target (point index)) = true) :
    Agree (live next) (Word.exec (Certificate.source index) source).machine (Word.exec (Certificate.target (point index)) target).machine := by
  have carried : ∀ q ∈ live next, q ∈ live index := by
    intro q used
    apply checked_carried index normal.bound next member q used
    rw [pc_only_definitions index ordinary left]
    simp
  constructor
  · intro q used
    change (Arm64.exec (Certificate.source index) source.machine).x q = (Arm64.exec (Certificate.target (point index)) target.machine).x q
    rw [pc_only_register _ left source.machine q,pc_only_register _ right target.machine q]
    exact normal.data.1 q (carried q.val used)
  · intro used
    change (Arm64.exec (Certificate.source index) source.machine).flags = (Arm64.exec (Certificate.target (point index)) target.machine).flags
    rw [pc_only_flags _ left source.machine,pc_only_flags _ right target.machine]
    exact normal.data.2 (carried 32 used)

end SShape.Split.Control
