import SDscan.Split.HelperIdent.CleanupUnknown
import SClean.Split.Memory.Cleanup.Path

/-! [inferred] Carry the source access-class monitor through the existing
actual cleanup cursor; this is an invariant, not a new premise on the row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual-prefix provenance.
-/
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SClean
open SClean.Split.Memory SClean.Split.Memory.Cleanup
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem cleanup_candidate (run : SClean.Split.Run) (head tail : List Instr)
    (target : FragmentV1Machine.State) (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail)
    (candidate : Instr) (member : candidate ∈ cursor.next.toList) :
    Primitive run.a.frames candidate target := by
  obtain ⟨kept,targetEq⟩ := cursor.retained_candidate candidate member
  have shape := clean_shape cursor.index cursor.indexBound kept
  rw [cursor.sourceShape,targetEq] at shape
  rcases memory_shape cursor.instruction candidate shape with memory | empty
  · obtain ⟨load,size,rt,rn,offset,rfl,base⟩ := memory
    rcases base with frame | same
    · subst rn
      trivial
    · have actual := same
      have form := cursor.forms
      rw [actual] at form
      by_cases frame : rn = 6
      · subst rn
        trivial
      · simp only [formCheck,frame,↓reduceIte,decide_eq_true_eq] at form
        let tr : Fin 31 := ⟨rt.toNat,form.1⟩
        let br : Fin 31 := ⟨rn.toNat,form.2.1⟩
        have rtEq : Recipe.reg tr = rt := by simp [Recipe.reg,tr,BitVec.ofNat_toNat]
        have rnEq : Recipe.reg br = rn := by simp [Recipe.reg,br,BitVec.ofNat_toNat]
        have nonframe : br.val ≠ 6 := by
          intro equal
          apply frame
          apply BitVec.eq_of_toNat_eq
          exact equal
        have chosen : cursor.next = some cursor.instruction := by
          cases found : cursor.next with
          | none => simp [found] at member
          | some other =>
            have sameCandidate : other = .memory load size rt rn (.offset offset) := by
              have eq : .memory load size rt rn (.offset offset) = other := by simpa [found] using member
              exact eq.symm
            rw [sameCandidate,actual]
        obtain ⟨result,after,checked,afterEq,ran⟩ := cursor.symbolic_step
        apply primitive_of_events
        intro event eventMember
        simp only [Lower.accesses,Arm64.address,List.mem_singleton] at eventMember
        subst event
        have classified := cleanup_unknown_classified run head tail target cursor split load size tr br offset
          nonframe form.2.2.1 form.2.2.2 (by simpa [rtEq,rnEq] using actual) chosen result checked
        simpa only [←rnEq,Recipe.read_reg] using classified
  · exact no_events _ _ _ (empty target.machine)

theorem cleanup_path (run : SClean.Split.Run) (remaining head : List Instr)
    (target : FragmentV1Machine.State) (split : run.instructions = head++remaining)
    (cursor : Cursor run (Replay.stateAt run head) target) :
    Path run.a.frames (SClean.Split.project remaining (Replay.stateAt run head)) target := by
  induction remaining generalizing head target with
  | nil => trivial
  | cons instruction rest ih =>
    have actual := cursor.source_instruction head instruction rest split
    subst instruction
    obtain ⟨result,after,checked,afterEq,ran⟩ := cursor.symbolic_step
    have current : ∀ candidate ∈ cursor.next.toList, Primitive run.a.frames candidate target :=
      fun candidate member => cleanup_candidate run head rest target cursor split candidate member
    have projectEq : SClean.Split.project (cursor.instruction::rest) (Replay.stateAt run head) =
        cursor.next.toList ++ SClean.Split.project rest (Word.exec cursor.instruction (Replay.stateAt run head)) := by
      simp only [SClean.Split.project,Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC]
      rw [cursor.targetShape]
      cases Position.kept cursor.index <;> rfl
    rw [projectEq,append]
    constructor
    · cases found : cursor.next with
      | none => trivial
      | some candidate => exact ⟨current candidate (by simp [found]),trivial⟩
    · by_cases done : rest = []
      · subst rest
        trivial
      · have nextSplit : run.instructions = (head++[cursor.instruction])++rest := by
          simpa only [List.append_assoc,List.singleton_append] using split
        have control := cursor.control_step result checked
        have graph := control.resolve_right (by
          intro root
          have host : (Replay.stateAt run (head++[cursor.instruction])).machine.pc = run.target.machine.x 30 := by
            rw [Replay.stateAt_snoc]
            exact root.2.2.1
          exact done (prefix_at_host_ends run (head++[cursor.instruction]) rest nextSplit host))
        obtain ⟨nextCursor⟩ := cursor.advance head rest split result after checked afterEq ran graph
        have ready : Cursor run (Replay.stateAt run (head++[cursor.instruction])) (optionalState cursor.next target) := by
          rw [Replay.stateAt_snoc]
          exact nextCursor
        have finished := ih (head++[cursor.instruction]) (optionalState cursor.next target) nextSplit ready
        rw [Replay.stateAt_snoc] at finished
        have optional : Word.execute cursor.next.toList target = optionalState cursor.next target := by
          cases cursor.next <;> rfl
        rw [optional]
        exact finished

theorem cleaned (run : SClean.Split.Run) : Path run.a.frames run.cleaned run.target := by
  obtain ⟨cursor⟩ := initial_cursor run
  exact cleanup_path run run.instructions [] run.target rfl cursor

#print axioms cleaned
end SDscan.Split.HelperIdent.FrameScope
