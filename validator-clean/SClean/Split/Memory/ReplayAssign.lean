import SClean.Split.Memory.ReplayPure

/-!
[inferred] A replayed write needs equal assigned values only when its result
is ordinary data at the next PC. Relocated LR and pool pointers stay explicit.
-- @ref LLP 0002.003#34-producers — preserve all demanded scalar data without equating code pointers.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem assign_registers (source target : Arm64.State) (before after : Nat → Prop)
    (related : Registers before source target) (destination : Fin 31) (left right : Addr)
    (value : ¬after destination.val → left = right)
    (carry : ∀ r : Fin 31, ¬after r.val → r ≠ destination → ¬before r.val) :
    Registers after (source.writeX (Recipe.reg destination) left)
      (target.writeX (Recipe.reg destination) right) := by
  refine ⟨?_,?_,?_⟩
  · intro r tracked
    by_cases same : r = destination
    · subst r
      rw [Recipe.write_reg_same,Recipe.write_reg_same]
      exact value tracked
    · rw [Recipe.write_reg_other _ _ _ _ same,Recipe.write_reg_other _ _ _ _ same]
      exact related.data r (carry r tracked same)
  · simpa only [Arm64.State.writeX,Recipe.reg_toNat,destination.isLt,↓reduceDIte] using related.flags
  · simpa only [Arm64.State.writeX,Recipe.reg_toNat,destination.isLt,↓reduceDIte] using related.stack

theorem registers_withPC (source target : Arm64.State) (ignored : Nat → Prop)
    (related : Registers ignored source target) (left right : Addr) :
    Registers ignored {source with pc := left} {target with pc := right} :=
  ⟨related.data,related.flags,related.stack⟩

theorem pure_registers_demanded (instruction : Arm64.Instr) (summary : SPromote.Static.Effects)
    (source target : Arm64.State) (before after : Nat → Prop)
    (related : Registers before source target)
    (supported : SPromote.PureSound.supported instruction = true)
    (effects : SPromote.Static.effects instruction = some summary)
    (reserved : ReservedInstruction instruction)
    (inputs : (32 ∈ summary.definitions ∨
      ∃ r : Fin 31, ¬after r.val ∧ r.val ∈ summary.definitions) →
        SPromote.PureSound.EqualInputs summary.uses source target)
    (carry : ∀ r : Fin 31, ¬after r.val → r.val ∉ summary.definitions → ¬before r.val) :
    Registers after (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  have noWriteback : SPromote.SummarySound.NoWriteback instruction := by
    cases instruction <;> simp_all only [SPromote.PureSound.supported,
      SPromote.SummarySound.NoWriteback,Bool.false_eq_true]
  refine ⟨?_,?_,(reserved source).1.trans (related.stack.trans (reserved target).1.symm)⟩
  · intro r tracked
    by_cases written : r.val ∈ summary.definitions
    · exact SPromote.PureSound.output_congr instruction summary effects supported
        source target (inputs (Or.inr ⟨r,tracked,written⟩)) related.stack r written
    · exact (SPromote.SummarySound.register_frame instruction summary effects noWriteback source r written).trans
        ((related.data r (carry r tracked written)).trans
          (SPromote.SummarySound.register_frame instruction summary effects noWriteback target r written).symm)
  · by_cases written : 32 ∈ summary.definitions
    · exact SPromote.PureSound.flags_congr instruction summary effects supported
        source target (inputs (Or.inl written)) related.stack written
    · exact (SPromote.ScalarFrame.flags_frame instruction summary effects supported source written).trans
        (related.flags.trans (SPromote.ScalarFrame.flags_frame instruction summary effects supported target written).symm)

#print axioms assign_registers
#print axioms pure_registers_demanded
end SClean.Split.Memory.Replay
