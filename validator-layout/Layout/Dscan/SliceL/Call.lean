import Layout.Dscan.SliceL.Execution
import Layout.Dscan.SliceL.Resume

/-! [inferred] BL writes raw continuation links related by Resume; its taken
edge uses bounded CodeRel. Inserted continuation jumps run only upon RET.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — replay calls with opaque link values and actual checked branch targets.
-/
namespace Layout.Dscan.SliceL
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem call (adapters : AdapterSlice) (c : Candidate) (h : check c = true)
    (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run)
    (k : Nat) (s t s' : MState) (off : Addr) (before : k < run.fuel)
    (rel : Related run typing k s t)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.branch true off))
    (step : FragmentV1Machine.step s = some s') : Advance run typing k s' t := by
  obtain ⟨b, member, j, inside, oldPC, newPC, oldDecoded, facts⟩ :=
    adapters c h p.a.imageBase e.a.imageBase s.machine t.machine.pc
      (.branch true off) (rel.pc before) rel.oldPlaced decoded
  have last := link_terminator facts j inside (.branch true off) oldDecoded rfl
  have oldWord : b.oldStart+j = b.oldStart+b.words-1 := by omega
  have newWord : b.newStart+j = b.newStart+b.words-1 := by omega
  rw [oldWord] at oldDecoded oldPC
  rw [newWord] at newPC
  have retained := link_instruction facts (.branch true off) oldDecoded rfl
  have instructionChecked := retained.elim (fun x => x.2) (fun x => x.2)
  have newBound : b.newStart+b.words-1 < c.map.newCodeWords := by
    have bound := facts.newBound
    have positive := facts.positive
    rcases retained with ⟨edit, _⟩ | ⟨edit, _⟩ <;>
      simp only [Block.newWords, edit] at bound <;> omega
  obtain ⟨off', newDecoded, targets⟩ := instruction_call c.map oldWords c.words
    (b.oldStart+b.words-1) (b.newStart+b.words-1) off oldDecoded instructionChecked
  have fetched := fetch_checked c.words e.a.imageBase t.machine rel.newPlaced
    (b.newStart+b.words-1) _ newPC newDecoded
  have path := segment_branch e h t rel.newEntry _ newBound newPC true off' fetched
  have links : p.resume (s.machine.pc+4) (t.machine.pc+4) :=
    call_guard_checked oldWords c.map p.a.imageBase e.a.imageBase
      (p.initial.machine.x 30) b member off oldDecoded s.machine t.machine oldPC newPC
  have semantic := live_rule_sound (SPromote.Context.links.map (BitVec.ofNat 64)).toArray
    (typing.env k) (.branch true off) (.branch true off') .call rfl
    p.policy p.resume s.initialized s.machine t.machine rel.state links trivial
  have nextEnv := (typing.step k before s (.branch true off) rel.reached decoded).2
  have mapped : c.map.relocate (target (4*(b.oldStart+b.words-1)) off) =
      some (target (4*(b.newStart+b.words-1)) off') := by
    simp only [codeTarget, Bool.and_eq_true, beq_iff_eq] at targets
    exact targets.2
  have small : target (4*(b.oldStart+b.words-1)) off < 4*c.map.oldCodeWords := by
    apply leader_bound h
    exact (Bool.and_eq_true_iff.mp targets).1
  have successor : CodeRel c.map p.a.imageBase e.a.imageBase
      (exec (.branch true off) s.machine).pc (exec (.branch true off') t.machine).pc := by
    refine ⟨_, _, small, mapped, ?_, ?_⟩
    · change s.machine.pc+off = _
      rw [oldPC, target_at_base]
    · change t.machine.pc+off' = _
      rw [newPC, target_at_base]
  have after : s' = {s with machine := exec (.branch true off) s.machine} := by
    have eq := Option.some.inj (step.symm.trans (Word.step_eq s _ decoded))
    exact eq.trans (exec_branch true off s)
  subst s'
  have reached := reached_next rel step
  have interior : k+1 < run.fuel := by
    have within : k+1 ≤ run.fuel := by omega
    by_cases final : k+1 = run.fuel
    · have boundary := (old_boundary run (k+1) within _ reached).2 final
      have inside : InsideImage oldImage.words p.a.imageBase
          (exec (.branch true off) s.machine).pc := by
        simpa only [exec, oldPC, target_at_base] using old_inside p h _ small
      exact False.elim (boundary.2 inside)
    · omega
  refine ⟨[.branch true off'], by simp, path, ?_⟩
  simp only [Word.execute, exec_branch]
  apply finish (t' := {t with machine := exec (.branch true off') t.machine})
    before rel step rfl rfl rfl rfl rfl
  · rw [nextEnv]
    exact semantic
  · intro _
    exact successor
  · intro final
    omega

end Layout.Dscan.SliceL
