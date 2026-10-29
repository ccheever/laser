import STune.Split.Values.SourceReturns

/-!
[inferred] Actual return-origin facts survive source stuttering and transfer
by determinism to the arbitrary clean instruction list in Run.
-- @ref LLP 0002.003#34-producers — close actual clean-return graph membership.
-/
namespace STune.Split.Values.SourceReads
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean
open SClean.Split.Memory.Cleanup
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ReturnsPath (a : EntryInput) (host : Addr) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,state => ReturnPrimitive a host instruction state ∧ ReturnsPath a host rest (Word.exec instruction state)

theorem returns_append (a : EntryInput) (host : Addr) (left right : List Instr) (state : FragmentV1Machine.State) :
    ReturnsPath a host (left++right) state ↔ ReturnsPath a host left state ∧ ReturnsPath a host right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [ReturnsPath,Word.execute]
  | cons instruction rest ih => simp [ReturnsPath,Word.execute,ih,and_assoc]

theorem projected_returns (run : CleanRun) (remaining head : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining)
    (cursor : CleanCursor run (SClean.Split.Memory.Replay.stateAt run head) target) :
    ReturnsPath run.a (run.target.machine.x 30) (SClean.Split.project remaining (SClean.Split.Memory.Replay.stateAt run head)) target := by
  induction remaining generalizing head target with
  | nil => trivial
  | cons instruction rest ih =>
    have actual := cursor.source_instruction head instruction rest split
    subst instruction
    rw [cursor_project run head rest target cursor,returns_append]
    have first : ReturnsPath run.a (run.target.machine.x 30) cursor.next.toList target := by
      cases next : cursor.next with
      | none => trivial
      | some candidate => exact ⟨cursor_return run head target cursor candidate next,trivial⟩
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

theorem clean_returns (run : CleanRun) : ReturnsPath run.a (run.target.machine.x 30) run.cleaned run.target := by
  obtain ⟨cursor⟩ := initial_cursor run
  exact projected_returns run run.instructions [] run.target rfl cursor

theorem source_returns (run : STune.Run) :
    ReturnsPath run.a (run.target.machine.x 30) run.instructions (Reference.state run.a run.target) :=
  transfer (fun a code state => ReturnsPath a (state.machine.x 30) code state) clean_returns run

#print axioms source_returns
end STune.Split.Values.SourceReads
