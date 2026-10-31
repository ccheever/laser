import SDscan.Split.HelperIdent.CallerFields
import SDscan.Split.HelperIdent.Alpha

/-! [inferred] Caller fragments retain their exact physical fetch addresses.
-- @ref LLP 0002.003#34-producers — pin caller branches and both image copies.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
open SShape.Split.Values.MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
local instance callerLocatedInhabited : Inhabited Instr := ⟨.branch false 0⟩

theorem caller_one_located (image : Image) (pins : CallerInImage image) (length : image.intentions.length = 4359)
    (offset : Nat) (bound : offset < 118) (i : Instr) (literal : callerCode[offset]! = i)
    (s : FragmentV1Machine.State) (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(2127+offset))) :
    Word.Located image [i] s := by
  exact ⟨⟨2127+offset,by rw [length]; omega,(pins ⟨offset,bound⟩).trans (congrArg some literal),pc⟩,trivial⟩

theorem caller_guard_located (image : Image) (pins : CallerInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (pc : s.machine.pc = s.entry.input.imageBase+(8508#64)) : Word.Located image callerGuard s := by
  have split : callerGuard = callerSlice 0 4++[one_target_instruction% 2131] := by decide +kernel
  rw [split]
  exact caller_final_located image pins length 0 4 (by decide) _ (by decide +kernel) s (by decide +kernel) (by decide +kernel) pc

 theorem caller_copy_located (image : Image) (pins : CallerInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (offset count : Nat) (ops : List (Copy 3238))
    (literal : ops.map Copy.instruction = callerSlice offset count) (bound : offset+count ≤ 118)
    (linear : Recipe.linear (ops.map Copy.instruction) = true)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(2127+offset))) : Word.Located image (ops.map Copy.instruction) s := by
  rw [literal] at linear ⊢
  exact caller_slice_located image pins length offset count bound s linear pc

 theorem gate_target_located (band : Fin 9) (s : FragmentV1Machine.State)
    (pcs : PCs s.entry.input.imageBase (Alpha.gateStop band.val) (Alpha.gatePlan band.val) s.machine) :
    Word.Located localImage (instructions (Alpha.gatePlan band.val)) s ∧
    (Word.execute (instructions (Alpha.gatePlan band.val)) s).machine.pc =
      s.entry.input.imageBase+BitVec.ofNat 64 (4*Alpha.gateStop band.val) := by
  apply Alpha.plan_located localImage _ s s.entry.input.imageBase _ rfl ?_ pcs
  intro index i member
  have finite : ∀ b : Fin 9, ∀ item ∈ Alpha.gatePlan b.val,
      2178 ≤ item.1 ∧ item.1 ≤ 2194 := by decide +kernel
  have range := finite band (index,i) member
  have literal := of_decide_eq_true (List.all_eq_true.mp (Alpha.gate_valid band) (index,i) member)
  refine ⟨by rw [local_instruction_count]; omega,?_⟩
  rw [Lookup.target index (by omega),code_unchanged index (by omega) (by simp [changedAt]; omega)]
  exact congrArg some literal.2

 theorem gate_frame : ∀ band : Fin 9,
    (instructions (Alpha.gatePlan band.val)).all SShape.Split.Values.Scan.readOnly = true ∧
    ∀ q ∈ callerRoots, (instructions (Alpha.gatePlan band.val)).all (SClean.RegisterPath.keeps q) = true := by decide +kernel

#print axioms gate_target_located
end SDscan.Split.HelperIdent
