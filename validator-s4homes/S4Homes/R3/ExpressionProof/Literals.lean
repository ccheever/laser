import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Results

/-!
[observed] Adapted from `Simulation/Expressions/Literals.lean`; S3 remains unchanged.
[inferred] The literal cases use the actual compact constant recipe, then
transport all source data and evaluation-slot invariants.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar literals use canonical value bits.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 Recipe

open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem compact_noStores (dst : Fin 31) (v : Addr) :
    ∀ i ∈ compactConstant dst v, ∀ state, Arm64.Conformance.stores i state = [] := by
  unfold compactConstant widePart
  split <;> split <;> split
  all_goals
    intro i hi state
    simp only [List.mem_append, List.mem_cons, List.not_mem_nil, or_false] at hi
    repeat' first | (rcases hi with hi | hi) | (subst i)
    all_goals rfl

theorem compact_sp (dst : Fin 31) (v : Addr) (s : Arm64.State) :
    (Lower.execList (compactConstant dst v) s).sp = s.sp := by
  unfold compactConstant widePart
  split <;> split <;> split
  all_goals simp [Arm64.execMoveWide, Arm64.State.write, Arm64.Width.bits, Arm64.State.writeX, dst.isLt]

theorem compact_v (dst : Fin 31) (v : Addr) (s : Arm64.State) :
    (Lower.execList (compactConstant dst v) s).v = s.v := by
  unfold compactConstant widePart
  split <;> split <;> split
  all_goals simp [Arm64.execMoveWide, Arm64.State.write, Arm64.Width.bits, Arm64.State.writeX]

/-- Both Boolean and integer literals satisfy the complete expression
postcondition. Lane literals are ruled out by their failed builder run. -/
theorem literal_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (value : Value)
    (hd : DataRel p image a ir s)
    (hs : Slice image ctx depth (.lit value) start finish)
    (hpc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    Result p image a ir s ctx depth finish value := by
  have hdepth : ¬ depth ≥ 64 := by
    intro hn
    obtain ⟨fresh, output, labels, all, instructions, hb, _⟩ := hs
    have fail : ExpressionProof.expression ctx depth (.lit value) =
        throw (.unsupported "expression nesting exceeds 64 temporaries") := by
      rw [ExpressionProof.expression.eq_def]
      simp only [hn, ite_true]
      rfl
    rw [fail] at hb
    cases hb
  cases value with
  | lane128 v =>
    obtain ⟨fresh, output, labels, all, instructions, hb, _⟩ := hs
    simp [ExpressionProof.expression, hdepth] at hb
    cases hb
  | bool b | bits w b =>
    all_goals
      let value : Value := by first | exact .bool b | exact .bits w b
      have ha : ActionCode (ExpressionProof.expression ctx depth (.lit value))
          (compactConstant 0 (valueBits value)) := by
        simpa [value, valueBits, ExpressionProof.expression, hdepth, show reg 0 = (0 : Arm64.Reg) by rfl] using
          action_constant 0 (valueBits value)
      obtain ⟨hfinish, halign, _, hslice⟩ := slice_action image ctx depth (.lit value)
        start finish _ ha hs
      have he : s.entry.input = a := by obtain ⟨pc, hh⟩ := hd; exact hh.snapshot.1
      apply result_readOnly p image a ir s ctx depth finish value
        (compactConstant 0 (valueBits value)) h.allocation hd
      · exact located_slice image a s start _ (compactConstant_linear _ _) hslice halign he hpc
      · exact compactConstant_safe _ _ _
      · rw [Word.execute_machine, linear_pc _ _ (compactConstant_linear _ _), hpc, hfinish,
          BitVec.ofNat_add, BitVec.add_assoc]
      · rw [Word.execute_machine]; exact compactConstant_value _ _ _
      · rw [Word.execute_machine]; exact compactConstant_mem _ _ _
      · exact execute_initialized_of_noStores _ _ (compact_noStores _ _)
      · rw [Word.execute_machine]; exact compact_sp _ _ _
      · rw [Word.execute_machine]; exact compact_v _ _ _
      · intro r h0 _ _ _
        rw [Word.execute_machine]
        exact compactConstant_other _ _ _ _ h0

#print axioms literal_correct
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
