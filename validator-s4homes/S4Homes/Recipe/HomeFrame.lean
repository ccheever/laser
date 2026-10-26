import S4Homes.Recipe.HomeOperand
import S4Homes.R3.ExpressionProof.ReadOnly
import S4Homes.R3.ExpressionProof.Results

/-!
[inferred] Direct home operands preserve all evaluation slots, initialized
bits, public memory, caller bindings and the LHS. Only x1/x16/x17 and PC vary.
-- @ref LLP 0002.003#118-s4-the-route — omit a temporary store without weakening any boundary footprint.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1.Recipe
open Simulation.Expressions (compactLoad_noStores compactLoad_sp compactLoad_v compactLoad_linear)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem homeOperand_mem (layout : FunctionFrame) (home : Home) (s : Arm64.State) :
    (Lower.execList (homeOperandCode layout home) s).mem = s.mem := by
  unfold homeOperandCode
  split
  · rw [Lower.execList_append, compactMemoryAt_load_mem _ .x _ _ _ (by decide),
      compactMemoryAt_load_mem _ .x _ _ _ (by decide)]
  · cases home.register with
    | some r => simp only [Lower.execList_cons, Lower.execList_nil, move_correct, write_reg_mem]
    | none => exact compactMemoryAt_load_mem _ .x _ _ _ (by decide)

theorem homeOperand_sp (layout : FunctionFrame) (home : Home) (s : Arm64.State) :
    (Lower.execList (homeOperandCode layout home) s).sp = s.sp := by
  unfold homeOperandCode
  split
  · rw [Lower.execList_append, compactLoad_sp _ .x _ _ _ (by decide),
      compactLoad_sp _ .x _ _ _ (by decide)]
  · cases home.register with
    | some r => simp only [Lower.execList_cons, Lower.execList_nil, move_correct, write_reg_sp]
    | none => exact compactLoad_sp _ .x _ _ _ (by decide)

theorem homeOperand_v (layout : FunctionFrame) (home : Home) (s : Arm64.State) :
    (Lower.execList (homeOperandCode layout home) s).v = s.v := by
  unfold homeOperandCode
  split
  · rw [Lower.execList_append, compactLoad_v _ .x _ _ _ (by decide),
      compactLoad_v _ .x _ _ _ (by decide)]
  · cases home.register with
    | some r => simp [Lower.execList_cons, Lower.execList_nil, move_correct, Arm64.State.writeX, reg_toNat]
    | none => exact compactLoad_v _ .x _ _ _ (by decide)

theorem homeOperand_linear (layout : FunctionFrame) (home : Home) :
    FragmentV1.Recipe.linear (homeOperandCode layout home) = true := by
  unfold homeOperandCode
  split
  · simp only [linear_append, compactLoad_linear, Bool.true_and]
  · cases home.register with
    | some r => rfl
    | none => exact compactLoad_linear _ _ _ _

theorem homeOperand_noStores (layout : FunctionFrame) (home : Home) :
    ∀ i ∈ homeOperandCode layout home, ∀ state, Arm64.Conformance.stores i state = [] := by
  unfold homeOperandCode
  split
  · intro i member state
    rcases List.mem_append.mp member with member | member
    · exact compactLoad_noStores _ _ _ _ i member state
    · exact compactLoad_noStores _ _ _ _ i member state
  · cases home.register with
    | some r =>
      intro i member state
      have same := List.mem_singleton.mp member
      subst i
      rfl
    | none => exact compactLoad_noStores _ _ _ _

theorem homeOperand_initialized (layout : FunctionFrame) (home : Home) (s : FragmentV1Machine.State) :
    (Word.execute (homeOperandCode layout home) s).initialized = s.initialized :=
  R3.ExpressionProof.execute_initialized_of_noStores _ _ (homeOperand_noStores layout home)

theorem homeOperand_dataRel (p : Program) (image : Image)
    (allocation : AllocationValid p image.allocation) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : DataRel p image a ir s)
    (layout : FunctionFrame) (home : Home) :
    DataRel p image a ir (Word.execute (homeOperandCode layout home) s) := by
  apply R3.ExpressionProof.dataRel_readOnly p image a ir s _ allocation related
  · rw [Word.execute_machine]; exact homeOperand_mem _ _ _
  · exact homeOperand_initialized _ _ _
  · exact Word.execute_entry _ _
  · rw [Word.execute_machine]; exact homeOperand_sp _ _ _
  · rw [Word.execute_machine]; exact homeOperand_v _ _ _
  · intro r _ h1 h16 h17
    rw [Word.execute_machine]
    exact homeOperand_other _ _ _ r h1 h16 h17

#print axioms homeOperand_dataRel
#print axioms homeOperand_initialized
end Validator.Lower.FragmentV1.S4Homes.Recipe
