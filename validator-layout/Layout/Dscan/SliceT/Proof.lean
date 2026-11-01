import Layout.Dscan.Slices
import Layout.Dscan.SliceT.History
import Layout.Dscan.SliceT.Checks

/-! [inferred] Universal old-run typing, with terminal observable tags.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the exact frozen slice with no added execution premise.
-/
namespace Layout.Dscan.SliceT
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem history_at_prefix {c : Candidate} {e : Entry c} (p : Pairing e)
    (run : OldExecution p) (checkedCandidate : check c = true)
    (k : Nat) (within : k ≤ run.fuel) (s : MState)
    (reached : FragmentV1Machine.run k p.initial = some s) :
    HistoryAt p.a.imageBase (history p.initial k) s := by
  induction k generalizing s with
  | zero => exact Or.inl rfl
  | succ k ih =>
    rw [Word.run_add k 1 p.initial] at reached
    cases prior : FragmentV1Machine.run k p.initial with
    | none => simp [prior] at reached
    | some middle =>
      have last : FragmentV1Machine.run 1 middle = some s := by simpa [prior] using reached
      cases decoded : decode (middle.machine.mem.readLE middle.machine.pc 4) with
      | none => simp [FragmentV1Machine.run,FragmentV1Machine.step,Arm64.step,decoded] at last
      | some i =>
        have after : Word.exec i middle = s := by
          simpa [FragmentV1Machine.run,Word.step_eq middle i decoded] using last
        have held := ih (by omega) middle prior
        have advanced := advance_history p run checkedCandidate k (by omega) middle prior i decoded
          (history p.initial k) held
        rw [history_after p.initial middle k i prior decoded,←after]
        exact advanced.2

theorem entry_exit : ExitEnv entryEnv := by
  unfold ExitEnv
  decide +kernel

theorem terminal_entry {c : Candidate} {e : Entry c} (p : Pairing e)
    (run : OldExecution p) (checkedCandidate : check c = true) :
    history p.initial run.fuel = entryEnv := by
  have held := history_at_prefix p run checkedCandidate run.fuel (Nat.le_refl _) run.final run.ran
  rcases held with entry | ⟨_pool,position⟩
  · exact entry
  · have coord : ∃ offset : Nat, offset < 24420 ∧
        run.final.machine.pc = p.a.imageBase+BitVec.ofNat 64 offset := by
      rcases position with pc | pc | pc
      · exact ⟨9352,by decide,pc⟩
      · exact ⟨9356,by decide,pc⟩
      · exact ⟨9360,by decide,pc⟩
    obtain ⟨offset,small,pc⟩ := coord
    have normal : run.final.machine.pc = p.initial.machine.x 30 := by
      have normal := run.normal
      change run.final.machine.pc = run.final.entry.machine.x 30 at normal
      rw [Word.run_entry run.ran,p.artifact.canonical] at normal
      rw [p.artifact.canonical]
      exact normal
    have outside := p.artifact.returnOutside
    have nowrap := p.artifact.noWrap
    rw [p.artifact.extent] at nowrap
    have count : oldImage.words.length = 6105 := SDscan.word_count 4
    rw [count] at nowrap
    have inside : InsideImage oldImage.words p.a.imageBase run.final.machine.pc := by
      unfold InsideImage
      rw [pc,count,Lower.add_toNat p.a.imageBase offset (by omega)]
      constructor <;> omega
    exact False.elim (outside (normal ▸ inside))

/-- [observed] The exact frozen universal TypingSlice, with no extra premises. -/
theorem proof : TypingSlice := by
  intro c checkedCandidate e p run
  refine ⟨{env := history p.initial, initial := rfl, step := ?_, terminal := ?_}⟩
  · intro k before s i reached decoded
    refine ⟨?_,history_after p.initial s k i reached decoded⟩
    exact (advance_history p run checkedCandidate k before s reached i decoded
      (history p.initial k) (history_at_prefix p run checkedCandidate k (by omega) s reached)).1
  · rw [terminal_entry p run checkedCandidate]
    exact entry_exit

#print axioms proof
end Layout.Dscan.SliceT
