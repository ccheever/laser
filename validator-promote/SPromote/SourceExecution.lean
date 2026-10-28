import SPromote.SourcePlacement
import Validator.Lower.FragmentV1.Paths

/-!
[inferred] A completed encoded source run exposes its actual decoded path.
At a related PC, placement identifies its instruction with the checked source
row, without requiring a separately assumed source location trace.
-- @ref LLP 0002.003#118-s4-the-route — connect real source execution to the source-step simulation.
-/
namespace SPromote.SourceExecution
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem path (fuel : Nat) (source final : FragmentV1Machine.State) (run : FragmentV1Machine.run fuel source = some final) :
    ∃ instructions, instructions.length = fuel ∧ Word.Decodes instructions source ∧ Word.execute instructions source = final := by
  induction fuel generalizing source with
  | zero => exact ⟨[],rfl,trivial,Option.some.inj run⟩
  | succ fuel ih =>
    cases decoded : Arm64.decode (source.machine.mem.readLE source.machine.pc 4) with
    | none => simp [FragmentV1Machine.run,FragmentV1Machine.step,Arm64.step,decoded] at run
    | some instruction =>
      have tail : FragmentV1Machine.run fuel (Word.exec instruction source) = some final := by
        simpa [FragmentV1Machine.run,Word.step_eq source instruction decoded] using run
      obtain ⟨instructions,length,decodes,executed⟩ := ih (Word.exec instruction source) tail
      exact ⟨instruction::instructions,by simp only [List.length_cons,length],⟨decoded,decodes⟩,executed⟩

theorem safe_tail (a : EntryInput) (fuel : Nat) (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (decoded : Arm64.decode (source.machine.mem.readLE source.machine.pc 4) = some instruction)
    (safe : FragmentV1Machine.DataSafe a (fuel+1) source) :
    FragmentV1Machine.DataSafe a fuel (Word.exec instruction source) := by
  refine ⟨safe.1,?_⟩
  intro k bound state run next decodedNext event member
  have combined : FragmentV1Machine.run (k+1) source = some state := by
    change (FragmentV1Machine.step source).bind (FragmentV1Machine.run k) = some state
    rw [Word.step_eq source instruction decoded]
    exact run
  exact safe.2 (k+1) (by omega) state combined next decodedNext event member

theorem safe (a : EntryInput) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (decoded : Word.Decodes instructions source) (dataSafe : FragmentV1Machine.DataSafe a instructions.length source) :
    Word.Safe instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction tail ih =>
    refine ⟨?_,ih (Word.exec instruction source) decoded.2 (safe_tail a tail.length source instruction decoded.1 dataSafe)⟩
    intro event member
    exact dataSafe.2 0 (by simp) source rfl instruction decoded.1 event member

theorem in_code (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (decoded : Word.Decodes instructions source)
    (fetched : FragmentV1Machine.FetchedPCsValid SInline.inlineRecipeImage.words SInline.inlineRecipeImage.codeBitmap instructions.length source) :
    Word.InCode SInline.inlineRecipeImage.toArtifact instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction tail ih =>
    refine ⟨fetched 0 (by simp) source.machine rfl,?_⟩
    apply ih (Word.exec instruction source) decoded.2
    intro k bound state run
    have combined : Arm64.run (k+1) source.machine = some state := by
      simpa [Arm64.run,Arm64.step,decoded.1,Word.exec] using run
    exact fetched (k+1) (by simp only [List.length_cons]; omega) state combined


theorem current (source : FragmentV1Machine.State) (code : Addr) (index : Nat) (instruction : Arm64.Instr)
    (bound : index < 8967) (entryCode : source.entry.input.imageBase = code+72)
    (pc : source.machine.pc = (code+72)+BitVec.ofNat 64 (4*index))
    (placed : FragmentV1Machine.Placed SInline.inlineRecipeImage.words source.entry.input.imageBase source.machine.mem)
    (decoded : Arm64.decode (source.machine.mem.readLE source.machine.pc 4) = some instruction) :
    Context.sourceInstruction index = instruction := by
  have inside : index < SInline.inlineRecipeImage.intentions.length := by rw [SourcePlacement.instruction_count]; exact bound
  have wordBound : index < SInline.inlineRecipeImage.words.length := by
    have count := SourcePlacement.placement.2.1
    have upper := SourcePlacement.placement.2.2.1
    omega
  have code := SourcePlacement.placement.2.2.2.2.2.2.1 index inside
  rw [pc,←entryCode,placed index wordBound] at decoded
  have exactDecode : Arm64.decode SInline.inlineRecipeImage.words[index] = some SInline.inlineRecipeImage.intentions[index] := by
    simpa only [List.getElem!_eq_getElem?_getD,List.getElem?_eq_getElem wordBound,Option.getD_some] using code
  have same : SInline.inlineRecipeImage.intentions[index] = instruction := Option.some.inj (exactDecode.symm.trans decoded)
  rw [SourceLookup.instruction index bound,List.getElem?_eq_getElem inside,Option.getD_some,same]

#print axioms path
#print axioms safe
#print axioms current
end SPromote.SourceExecution
