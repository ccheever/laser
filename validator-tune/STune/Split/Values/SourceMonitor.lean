import STune.Split.Values.SourceReads
import STune.Split.Values.SourceCertified

/-!
[inferred] Every retained clean memory instruction inherits a proved actual
footprint. Stuttering source steps emit no new clean memory obligation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose clean read provenance over the actual source projection.
-/
namespace STune.Split.Values.SourceReads
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean
open SClean.Split.Memory.Cleanup
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] SClean.Position.source SClean.Position.target SClean.Position.point SClean.Position.kept

theorem cursor_primitive (run : CleanRun) (head tail : List Instr) (target : FragmentV1Machine.State)
    (cursor : CleanCursor run (SClean.Split.Memory.Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail)
    (instruction : Instr) (next : cursor.next = some instruction) : Primitive run.a instruction target := by
  obtain ⟨retained,targetEq⟩ := cursor.retained_candidate instruction (by rw [next]; simp)
  have shape := SourceFacts.checked cursor.index cursor.indexBound
  simp only [SourceFacts.shape,retained,↓reduceIte,targetEq] at shape
  cases instruction with
  | memory load size rt rn mode =>
    cases mode with
    | offset offset =>
      by_cases directBase : rn = 6
      · subst rn
        by_cases link : rt = 30
        · simp only [Primitive,link,↓reduceIte]
        · simp only [if_pos rfl] at shape
          have parts := of_decide_eq_true shape
          obtain ⟨rfl,physical,aligned,bounded,notLink⟩ := parts
          have ordinary : rt.toNat ≠ 30 := fun same => link (BitVec.eq_of_toNat_eq same)
          have notLink := notLink.resolve_left ordinary
          let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
          have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; omega
          have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by
            rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
          rw [offsetEq]
          exact direct run.a target load rt slot cursor.machine.targetBase run.entry.frameNoWrap
            (by rw [numeric]; exact notLink)
      · simp only [if_neg directBase] at shape
        have parts := of_decide_eq_true shape
        obtain ⟨sourceEq,rtBound,rnBound,ordinary,scalar⟩ := parts
        let input : Fin 31 := ⟨rt.toNat,rtBound⟩
        let base : Fin 31 := ⟨rn.toNat,rnBound⟩
        have rtEq := SPromote.PrivateForm.register rt rtBound
        have rnEq := SPromote.PrivateForm.register rn rnBound
        have actual : cursor.instruction = .memory load size rt rn (.offset offset) :=
          cursor.sourceShape.symm.trans sourceEq
        have same : cursor.next = some cursor.instruction := by rw [actual]; exact next
        have nonframe : base.val ≠ 6 := fun equal => directBase (BitVec.eq_of_toNat_eq equal)
        rw [rtEq,rnEq] at actual ⊢
        have result := indirect run head tail target cursor split load size input base offset nonframe ordinary scalar actual same
        rw [actual] at result
        exact result
    | reg register extension amount | pre offset | post offset => contradiction
  | _ => trivial

theorem path_append (a : EntryInput) (left right : List Instr) (state : FragmentV1Machine.State) :
    Path a (left++right) state ↔ Path a left state ∧ Path a right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [Path,Word.execute]
  | cons instruction rest ih => simp [Path,Word.execute,ih,and_assoc]

theorem cursor_project (run : CleanRun) (head tail : List Instr) (target : FragmentV1Machine.State)
    (cursor : CleanCursor run (SClean.Split.Memory.Replay.stateAt run head) target) :
    SClean.Split.project (cursor.instruction::tail) (SClean.Split.Memory.Replay.stateAt run head) =
      cursor.next.toList ++ SClean.Split.project tail (Word.exec cursor.instruction (SClean.Split.Memory.Replay.stateAt run head)) := by
  simp only [SClean.Split.project,SClean.Split.Memory.Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC]
  rw [cursor.targetShape]
  cases SClean.Position.kept cursor.index <;> rfl

theorem projected_reads (run : CleanRun) (remaining head : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining)
    (cursor : CleanCursor run (SClean.Split.Memory.Replay.stateAt run head) target) :
    Path run.a (SClean.Split.project remaining (SClean.Split.Memory.Replay.stateAt run head)) target := by
  induction remaining generalizing head target with
  | nil => trivial
  | cons instruction rest ih =>
    have actual := cursor.source_instruction head instruction rest split
    subst instruction
    rw [cursor_project run head rest target cursor,path_append]
    have first : Path run.a cursor.next.toList target := by
      cases next : cursor.next with
      | none => trivial
      | some candidate => exact ⟨cursor_primitive run head rest target cursor split candidate next,trivial⟩
    refine ⟨first,?_⟩
    have execute : Word.execute cursor.next.toList target = optionalState cursor.next target := by cases cursor.next <;> rfl
    rw [execute]
    by_cases done : rest = []
    · subst rest
      trivial
    · obtain ⟨result,after,checked,afterEq,ran⟩ := cursor.symbolic_step
      have nextSplit : run.instructions = (head++[cursor.instruction])++rest := by
        simpa only [List.append_assoc,List.singleton_append] using split
      have control := cursor.control_step result checked
      have graph := control.resolve_right (by
        intro root
        have host : (SClean.Split.Memory.Replay.stateAt run (head++[cursor.instruction])).machine.pc = run.target.machine.x 30 := by
          rw [SClean.Split.Memory.Replay.stateAt_snoc]
          exact root.2.2.1
        exact done (prefix_at_host_ends run _ rest nextSplit host))
      obtain ⟨nextCursor⟩ := cursor.advance head rest split result after checked afterEq ran graph
      have ready : CleanCursor run (SClean.Split.Memory.Replay.stateAt run (head++[cursor.instruction]))
          (optionalState cursor.next target) := by
        rw [SClean.Split.Memory.Replay.stateAt_snoc]
        exact nextCursor
      have finish := ih (head++[cursor.instruction]) (optionalState cursor.next target) nextSplit ready
      rw [SClean.Split.Memory.Replay.stateAt_snoc] at finish
      exact finish

theorem clean_reads (run : CleanRun) : Path run.a run.cleaned run.target := by
  obtain ⟨cursor⟩ := initial_cursor run
  exact projected_reads run run.instructions [] run.target rfl cursor

#print axioms clean_reads
end STune.Split.Values.SourceReads
