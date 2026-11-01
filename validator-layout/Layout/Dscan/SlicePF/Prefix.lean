import Layout.Dscan.SlicePF.StaticFacts
import Layout.Dscan.SlicePF.Tags

/-! [inferred] Apply finite checks to any actual old prefix, including native interiors.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — fetch from safety-preserved placement before using static facts.
-/
namespace Layout.Dscan.SlicePF
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false


theorem current_check {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (checked : check c = true) (k : Nat) (before : k < run.fuel)
    (s : MState) (i : Instr) (reached : FragmentV1Machine.run k p.initial = some s)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i) :
    instructionCheck i = true := by
  obtain ⟨offset,bound,aligned,pc⟩ := run.code_offset checked k before s reached
  have oldCode : c.map.oldCodeWords = 4423 := by
    simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1.1
  rw [oldCode] at bound
  let index := offset/4
  have indexBound : index < 4423 := by dsimp only [index]; omega
  have offsetEq : 4*index = offset := by dsimp only [index]; omega
  have count : oldImage.words.length = 6105 := SDscan.word_count 4
  have placed := SafetyFrames.placed_prefix_of_entry lexerS3 oldImage.toArtifact
    p.a p.memory p.initial s p.contract p.artifact run.fuel k (by omega) run.dataSafe reached
  have fetched := placed index (by omega)
  rw [pc,←offsetEq,fetched] at decoded
  have word := SDscan.Split.Line.word_getter 4 index (by omega)
  change oldImage.words[index]! = SDscan.WordTransport.wordAt 4 index at word
  rw [getElem!_pos oldImage.words index (by omega)] at word
  apply instruction_checked index indexBound i
  rw [←word]
  exact decoded

theorem prefix_frame {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (typing : Typing run) (checked : check c = true)
    (k : Nat) (bound : k ≤ run.fuel) (s : MState)
    (reached : FragmentV1Machine.run k p.initial = some s) :
    s.machine.x 6 = p.a.frames ∧ tag (typing.env k) 6 = .data := by
  induction k generalizing s with
  | zero =>
    have same : p.initial = s := Option.some.inj reached
    subst s
    exact ⟨p.machine.2.2.2.2.2.2.2.2,by rw [typing.initial]; rfl⟩
  | succ k ih =>
    change FragmentV1Machine.run (k+1) p.initial = some s at reached
    rw [Word.run_add k 1 p.initial] at reached
    cases ranPrefix : FragmentV1Machine.run k p.initial with
    | none => simp [ranPrefix] at reached
    | some middle =>
      have last : FragmentV1Machine.run 1 middle = some s := by
        simpa only [ranPrefix,Option.bind_some] using reached
      have prior := ih (by omega) middle ranPrefix
      cases decoded : decode (middle.machine.mem.readLE middle.machine.pc 4) with
      | none => simp [FragmentV1Machine.run,FragmentV1Machine.step,Arm64.step,decoded] at last
      | some i =>
        have stepped : Word.exec i middle = s := by
          simpa [FragmentV1Machine.run,Word.step_eq middle i decoded] using last
        have forms := current_check run checked k (by omega) middle i ranPrefix decoded
        simp only [instructionCheck,Bool.and_eq_true,decide_eq_true_eq] at forms
        have frame := SDscan.Split.Line.effects_frame i forms.1.1 middle.machine 6 forms.1.2
        have update := (typing.step k (by omega) middle i ranPrefix decoded).2
        constructor
        · rw [←stepped]
          exact frame.trans prior.1
        · rw [update]
          exact siteAfter_data6 _ i prior.2 forms.2.1

#print axioms current_check
#print axioms prefix_frame
end Layout.Dscan.SlicePF
