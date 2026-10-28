import S6.ScanLine.CursorLoop
import Validator.Showcase.LexerCore.ScanDecimal.Endpoint

/-!
[observed] The three decimal source loops have the same constructor tree.
[inferred] The generic cursor composition and S3's endpoint certificate pair
them without any branch history or new helper proof.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose all decimal digit scans through one rule.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

def digitTest : Surface.Expr := .binary .andThen condition (.call "digit" [.index "b" (.var "i")])
def digitLoop : Surface.Stmt := .annotatedLoop digitTest invariants rank cursorBody

theorem digit_loop_first_shape : (decimal[0]?).getD .breakLoop = digitLoop := rfl

theorem digit_test (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram digitTest s
      (.bool (decide (pos < finish) && digitByte (byteAt a s.context.heap.mem pos))) s := by
  by_cases inside : pos < finish
  · have left := expr_result (other := .bool true) (cursor_test header ordered bound) (by simp only [inside,decide_true])
    have byte := header.view.index (.var "i") (ExprPath.var header.cursor) (by omega)
    have right := digit_call_path (ls := fullLayouts) (p := fullProgram) rfl
      (BitVec.isLt (s.context.heap.mem (a.source+BitVec.ofNat 64 pos))) byte
    simpa only [digitTest,inside,decide_true,Bool.true_and,byteAt] using
      ExprPath.shortNext left right (Or.inl rfl) rfl
  · have left := expr_result (other := .bool false) (cursor_test header ordered bound) (by simp only [inside,decide_false])
    simpa only [digitTest,inside,decide_false,Bool.false_and] using
      ExprPath.shortStop (rhs := .call "digit" [.index "b" (.var "i")]) left (Or.inl rfl) rfl

theorem digit_walk (a : EntryInput) (memory : Mem) (remaining pos : Nat) :
    cursorWalk (fun i => digitByte (byteAt a memory i)) pos remaining =
      ScanDecimal.scanDigits a memory pos remaining := by
  induction remaining generalizing pos with
  | zero => rfl
  | succ n ih => simp only [cursorWalk,ScanDecimal.scanDigits,ih]

theorem digit_loop_source (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ final, Prefix fullLayouts fullProgram [digitLoop] s .normal final ∧
      CursorScope a final (ScanDecimal.endpoint a s.context.heap.mem pos finish) finish ∧
      LocalEffect ["i"] s final ∧
      pos ≤ ScanDecimal.endpoint a s.context.heap.mem pos finish ∧
      ScanDecimal.endpoint a s.context.heap.mem pos finish ≤ finish := by
  have tests : ∀ t cursor, CursorScope a t cursor finish → cursor ≤ finish → t.context.heap = s.context.heap →
      ExprPath fullLayouts fullProgram digitTest t
        (.bool (decide (cursor < finish) && digitByte (byteAt a s.context.heap.mem cursor))) t := by
    intro t cursor ht ordered heap
    simpa only [heap] using digit_test ht ordered bound
  have endEq : cursorEnd (fun i => digitByte (byteAt a s.context.heap.mem i)) pos finish =
      ScanDecimal.endpoint a s.context.heap.mem pos finish := digit_walk a _ _ _
  simpa only [digitLoop,endEq] using cursor_loop_source header ordered bound tests

theorem digit_loop_joint (_callees : Callees) (k : ScanDecimal.Loop) (c : Config)
    (facts : ScanDecimal.Facts a c pos finish) (header : CursorScope a s pos finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ (t : Config) (final : Scope),
      Checked lexerS3 a (ScanDecimal.loopCode k) c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect ScanDecimal.keep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram [digitLoop] s .normal final ∧
      CursorScope a final (ScanDecimal.endpoint a c.state.mem pos finish) finish ∧
      LocalEffect ["i"] s final ∧ SharedStateAgree scanLineFn c.frame t.state final.context ∧
      t.frame.read t.state "i@1393" = .ok (u64 (ScanDecimal.endpoint a c.state.mem pos finish)) := by
  obtain ⟨t,checked,frame,effect,read⟩ := ScanDecimal.digit_loop_exact k a c pos finish facts ordered bound
  obtain ⟨final,path,after_,localEffect,lower,upper⟩ := digit_loop_source header ordered bound
  have endpointEq : ScanDecimal.endpoint a s.context.heap.mem pos finish =
      ScanDecimal.endpoint a c.state.mem pos finish := by rw [shared.1]
  refine ⟨t,final,checked,frame,effect,path,by simpa only [endpointEq] using after_,localEffect,?_,read⟩
  exact shared_read_effect (localEffect.shared_scan (by simp) (by simp) shared)
    (restrict_read effect (fun _ member => List.mem_append_left _ member))

#print axioms digit_loop_source
#print axioms digit_loop_joint
end S6.ScanLine
