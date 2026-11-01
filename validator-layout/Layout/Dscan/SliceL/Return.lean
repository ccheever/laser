import Layout.Dscan.SliceL.Execution
import Layout.Dscan.SliceL.Resume

/-! [inferred] RET consumes a related opaque link. An internal raw new link
can name an inserted B, so this slice emits RET; B before returning Related.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — normalize internal continuations and preserve the final external return boundary.
-/
namespace Layout.Dscan.SliceL
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem ret (adapters : AdapterSlice) (c : Candidate) (h : check c = true)
    (e : Entry c) (p : Pairing e) (run : OldExecution p) (typing : Typing run)
    (k : Nat) (s t s' : MState) (before : k < run.fuel)
    (rel : Related run typing k s t)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.branchReg 30 true))
    (step : FragmentV1Machine.step s = some s') : Advance run typing k s' t := by
  obtain ⟨b, member, j, inside, oldPC, newPC, oldDecoded, facts⟩ :=
    adapters c h p.a.imageBase e.a.imageBase s.machine t.machine.pc
      (.branchReg 30 true) (rel.pc before) rel.oldPlaced decoded
  have last := link_terminator facts j inside (.branchReg 30 true) oldDecoded rfl
  have oldWord : b.oldStart+j = b.oldStart+b.words-1 := by omega
  have newWord : b.newStart+j = b.newStart+b.words-1 := by omega
  rw [oldWord] at oldDecoded oldPC
  rw [newWord] at newPC
  have retained := link_instruction facts (.branchReg 30 true) oldDecoded rfl
  have edit : b.edit = .unchanged := by
    rcases retained with ⟨edit, _⟩ | ⟨edit, _⟩
    · exact edit
    · have good := facts.checked
      simp [Layout.block, edit, oldDecoded, ordinary, conditional] at good
  have instructionChecked := (facts.unchanged edit).1
  have newBound : b.newStart+b.words-1 < c.map.newCodeWords := by
    have bound := facts.newBound
    have positive := facts.positive
    simp only [Block.newWords, edit] at bound
    omega
  have newDecoded := instruction_ret c.map oldWords c.words
    (b.oldStart+b.words-1) (b.newStart+b.words-1) oldDecoded instructionChecked
  have fetched := fetch_checked c.words e.a.imageBase t.machine rel.newPlaced
    (b.newStart+b.words-1) _ newPC newDecoded
  have path := segment_ret e h t rel.newEntry _ newBound newPC fetched
  have checkedSite := (typing.step k before s (.branchReg 30 true) rel.reached decoded).1
  have typed : tag (typing.env k) 30 = .link := by
    simpa [siteCheck, site, checkRule] using checkedSite
  have links : p.resume (s.machine.readX 30) (t.machine.readX 30) := by
    have values := rel.state.read_kind 30 (by decide)
    rw [typed] at values
    exact values
  have nextEnv := (typing.step k before s (.branchReg 30 true) rel.reached decoded).2
  have after : s' = {s with machine := {s.machine with pc := s.machine.readX 30}} := by
    have eq := Option.some.inj (step.symm.trans (Word.step_eq s _ decoded))
    exact eq.trans (exec_ret s)
  subst s'
  have reached := reached_next rel step
  have boundary := old_boundary run (k+1) (by omega) _ reached
  have done : ∀ next : Addr,
      (k+1 < run.fuel → CodeRel c.map p.a.imageBase e.a.imageBase (s.machine.readX 30) next) →
      (k+1 = run.fuel → next = e.initial.machine.x 30) →
      Related run typing (k+1)
        {s with machine := {s.machine with pc := s.machine.readX 30}}
        {t with machine := {t.machine with pc := next}} := by
    intro next pc returned
    apply finish (t' := {t with machine := {t.machine with pc := next}})
      before rel step rfl rfl rfl rfl rfl
    · rw [nextEnv]
      exact rel.state.pc _ _
    · exact pc
    · exact returned
  rcases resume_internal h _ _ _ _ _ links with external |
    ⟨callBlock, callMember, oldLink, newLink, small, dst, mapped, continuation⟩
  · have final : k+1 = run.fuel := by
      by_cases final : k+1 = run.fuel
      · exact final
      · have inside := boundary.1 (by omega)
        change InsideImage oldImage.words p.a.imageBase (s.machine.readX 30) at inside
        rw [external.1] at inside
        exact False.elim (p.artifact.returnOutside inside)
    refine ⟨[.branchReg 30 true], by decide, path, ?_⟩
    simp only [Word.execute, exec_ret, exec]
    apply done (t.machine.readX 30)
    · intro prior
      omega
    · intro _
      exact external.2.trans (congrFun p.gp 30)
  · have interior : k+1 < run.fuel := by
      by_cases final : k+1 = run.fuel
      · have inside := old_inside p h _ small
        rw [← oldLink] at inside
        exact False.elim ((boundary.2 final).2 inside)
      · omega
    rcases continuation with ⟨callEdit, direct⟩ | ⟨callEdit, jump⟩
    · have successor : CodeRel c.map p.a.imageBase e.a.imageBase
          (s.machine.readX 30) (t.machine.readX 30) := by
        refine ⟨_, dst, small, mapped, oldLink, ?_⟩
        rw [direct]
        exact newLink
      refine ⟨[.branchReg 30 true], by decide, path, ?_⟩
      simp only [Word.execute, exec_ret, exec]
      apply done (t.machine.readX 30) (fun _ => successor)
      intro final
      omega
    · let middle := Word.exec (.branchReg 30 true) t
      have middlePC : middle.machine.pc = e.a.imageBase+
          BitVec.ofNat 64 (4*(callBlock.newStart+callBlock.words-1+1)) := newLink
      have middlePlaced : Placed c.words.toList e.a.imageBase middle.machine.mem := rel.newPlaced
      have rawBound : callBlock.newStart+callBlock.words-1+1 < c.map.newCodeWords := by
        have bounds := block_bounds h callBlock callMember
        have positive := bounds.1
        have bound := bounds.2.2
        simp only [Block.newWords, callEdit] at bound
        omega
      obtain ⟨off, jumpDecoded, targetEq⟩ := jumpTo_decoded c.words _ dst jump
      have jumpFetched := fetch_checked c.words e.a.imageBase middle.machine middlePlaced
        _ (.branch false off) middlePC jumpDecoded
      have jumpPath := segment_branch e h middle
        (by simpa only [middle, Word.exec_entry] using rel.newEntry)
        _ rawBound middlePC false off jumpFetched
      have combined : Segment c [.branchReg 30 true, .branch false off] t :=
        segment_append path jumpPath
      have trampoline := trampoline_step c.words e.a.imageBase
        (callBlock.newStart+callBlock.words-1+1) dst jump middle middlePlaced middlePC
      have executed : Word.exec (.branch false off) middle =
          {t with machine := {t.machine with pc := e.a.imageBase+BitVec.ofNat 64 dst}} := by
        have ran := Word.run_of_decodes [.branch false off] middle ⟨jumpFetched, trivial⟩
        have eq := Option.some.inj (ran.symm.trans trampoline)
        simpa only [Word.execute, middle, exec_ret, exec] using eq
      refine ⟨[.branchReg 30 true, .branch false off], by simp, combined, ?_⟩
      change Related run typing (k+1) _ (Word.exec (.branch false off) middle)
      rw [executed]
      apply done (e.a.imageBase+BitVec.ofNat 64 dst)
      · intro _
        exact ⟨_, dst, small, mapped, oldLink, rfl⟩
      · intro final
        omega

end Layout.Dscan.SliceL
