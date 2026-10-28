import S6.ScanLine.CursorValues
import S6.ScanLine.LocalEffect
import S6.ScanLine.LoopPrefix
import S6.ScanLine.Loop

/-!
[inferred] One finite predicate scan composes the actual source test, cursor
increment and annotations. Its endpoint is a rank-recursive value, not a history.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic cursor-loop composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

def cursorWalk (accept : Nat → Bool) (pos : Nat) : Nat → Nat
  | 0 => pos
  | remaining+1 => if accept pos then cursorWalk accept (pos+1) remaining else pos

def cursorEnd (accept : Nat → Bool) (pos finish : Nat) : Nat :=
  cursorWalk accept pos (finish-pos)

theorem cursor_end_stop (stop : (decide (pos < finish) && accept pos) = false)
    (ordered : pos ≤ finish) : cursorEnd accept pos finish = pos := by
  by_cases inside : pos < finish
  · have rejected : accept pos = false := by simpa only [inside,decide_true,Bool.true_and] using stop
    obtain ⟨n,hn⟩ := Nat.exists_eq_succ_of_ne_zero (show finish-pos ≠ 0 by omega)
    simp only [cursorEnd,hn,cursorWalk,rejected,Bool.false_eq_true,↓reduceIte]
  · have same : finish-pos = 0 := by omega
    simp only [cursorEnd,same,cursorWalk]

theorem cursor_end_next (inside : pos < finish) (accepted : accept pos = true) :
    cursorEnd accept pos finish = cursorEnd accept (pos+1) finish := by
  have difference : finish-pos = (finish-(pos+1))+1 := by omega
  simp only [cursorEnd,difference,cursorWalk,accepted,↓reduceIte]

def cursorBody : List Surface.Stmt := [.addAssign (.local "i") (.num .size 1)]

theorem cursor_loop_prefix (a : EntryInput) (finish : Nat) (memory : State)
    (accept : Nat → Bool) (test : Surface.Expr)
    (tests : ∀ (s : Scope) (pos : Nat), CursorScope a s pos finish → pos ≤ finish →
      s.context.heap = memory →
      ExprPath fullLayouts fullProgram test s (.bool (decide (pos < finish) && accept pos)) s)
    (bound : finish ≤ a.n) :
    ∀ (pos : Nat) (s : Scope) (previous : Option Int),
      CursorScope a s pos finish → pos ≤ finish → s.context.heap = memory →
      (∀ old, previous = some old → ((finish-pos : Nat) : Int) < old) →
      ∃ final, LoopPrefix fullLayouts fullProgram test invariants rank cursorBody previous s .normal final ∧
        CursorScope a final (cursorEnd accept pos finish) finish ∧
        LocalEffect ["i"] s final ∧ pos ≤ cursorEnd accept pos finish ∧ cursorEnd accept pos finish ≤ finish := by
  suffices ∀ n pos s previous, finish-pos = n → CursorScope a s pos finish → pos ≤ finish →
      s.context.heap = memory →
      (∀ old, previous = some old → ((finish-pos : Nat) : Int) < old) →
      ∃ final, LoopPrefix fullLayouts fullProgram test invariants rank cursorBody previous s .normal final ∧
        CursorScope a final (cursorEnd accept pos finish) finish ∧
        LocalEffect ["i"] s final ∧ pos ≤ cursorEnd accept pos finish ∧ cursorEnd accept pos finish ≤ finish by
    intro pos s previous header ordered heap smaller
    exact this _ pos s previous rfl header ordered heap smaller
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro pos s previous eq header ordered heap smaller
    have hn := header.view.maxInput
    by_cases admitted : (decide (pos < finish) && accept pos) = true
    · have facts : decide (pos < finish) = true ∧ accept pos = true := by
        simpa only [Bool.and_eq_true] using admitted
      have inside := of_decide_eq_true facts.1
      let middle := put s "i" (Val.nat .size (pos+1))
      have updated : CursorScope a middle (pos+1) finish := header.put_cursor _
      have bodyPath : BodyPath fullLayouts fullProgram cursorBody s .normal middle :=
        (add_local_size header.cursor header.writeCursor (by change pos+1 ≤ 9007199254740991; omega)
          (by decide) Prefix.nil).to_path
      have localStep : LocalEffect ["i"] s middle := LocalEffect.put (by simp)
      obtain ⟨final,tail,finalHeader,effect,lower,upper⟩ :=
        ih (finish-(pos+1)) (by omega) (pos+1) middle (some ((finish-pos : Nat) : Int)) rfl updated (by omega)
          (localStep.heap.trans heap) (by intro old equal; cases equal; omega)
      have endpoint := cursor_end_next inside facts.2
      rw [← endpoint] at finalHeader lower upper
      refine ⟨final,?_,finalHeader,localStep.trans effect,by omega,upper⟩
      exact LoopPrefix.next (expr_result (tests s pos header ordered heap) (by rw [admitted]))
        (cursor_rank header ordered bound) (Surface.size_asInt _ (by omega))
        (previous_valid _ _ smaller) bodyPath (Or.inl rfl)
        (cursor_invariants updated (by omega) bound) tail
    · have stopped := Bool.eq_false_iff.mpr admitted
      have endpoint := cursor_end_stop stopped ordered
      refine ⟨s,LoopPrefix.stop (expr_result (tests s pos header ordered heap) (by rw [stopped])),?_,
        LocalEffect.refl,?_,?_⟩
      · simpa only [endpoint] using header
      · rw [endpoint]; exact Nat.le_refl _
      · simpa only [endpoint] using ordered

theorem cursor_loop_source (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n)
    (tests : ∀ (t : Scope) (cursor : Nat), CursorScope a t cursor finish → cursor ≤ finish →
      t.context.heap = s.context.heap →
      ExprPath fullLayouts fullProgram test t (.bool (decide (cursor < finish) && accept cursor)) t) :
    ∃ final, Prefix fullLayouts fullProgram [.annotatedLoop test invariants rank cursorBody] s .normal final ∧
      CursorScope a final (cursorEnd accept pos finish) finish ∧ LocalEffect ["i"] s final ∧
      pos ≤ cursorEnd accept pos finish ∧ cursorEnd accept pos finish ≤ finish := by
  obtain ⟨final,path,after_,effect,lower,upper⟩ :=
    cursor_loop_prefix a finish s.context.heap accept test tests bound pos s none header ordered rfl
      (by intro old eq; cases eq)
  exact ⟨final,Prefix.annotatedLoop (cursor_invariants header ordered bound) path,after_,effect,lower,upper⟩

#print axioms cursor_loop_source
end S6.ScanLine
