import S6.ScanLine.ScalarPredicateCall
import S6.ScanLine.CursorLoop
import S6.ScanLine.ColorLoopExact

/-!
[inferred] The selected color loop shares the generic cursor rule with decimal
scans. Its predicate call consumes Callees.hex, including exact heap restoration.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source/IR hex-loop composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def hexTest : Surface.Expr := .binary .andThen condition (.call "hex" [.index "b" (.var "i")])
def hexLoop : Surface.Stmt := .annotatedLoop hexTest invariants rank cursorBody

theorem color_loop_source_shape : (color[1]?).getD .breakLoop = hexLoop := rfl

theorem hex_test (callees : Callees) (a : EntryInput) (s : Scope) (pos finish : Nat)
    (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram hexTest s
      (.bool (decide (pos < finish) && hexByte (byteAt a s.context.heap.mem pos))) s := by
  by_cases inside : pos < finish
  · have left := expr_result (other := .bool true) (cursor_test header ordered bound) (by simp only [inside,decide_true])
    have byte := header.view.index (.var "i") (ExprPath.var header.cursor) (by omega)
    have right := scalar_predicate_call callees a .hex (s.context.heap.mem (a.source+BitVec.ofNat 64 pos)) s byte
    simpa only [hexTest,inside,decide_true,Bool.true_and,byteAt,ScalarPredicate.surface,ScalarPredicate.meaning,show hexFn.name = "hex" from rfl] using
      ExprPath.shortNext left right (Or.inl rfl) rfl
  · have left := expr_result (other := .bool false) (cursor_test header ordered bound) (by simp only [inside,decide_false])
    simpa only [hexTest,inside,decide_false,Bool.false_and] using
      ExprPath.shortStop (rhs := .call "hex" [.index "b" (.var "i")]) left (Or.inl rfl) rfl

theorem hex_loop_source (callees : Callees) (a : EntryInput) (s : Scope) (pos finish : Nat)
    (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ final, Prefix fullLayouts fullProgram [hexLoop] s .normal final ∧
      CursorScope a final (cursorEnd (fun i => hexByte (byteAt a s.context.heap.mem i)) pos finish) finish ∧
      LocalEffect ["i"] s final ∧
      pos ≤ cursorEnd (fun i => hexByte (byteAt a s.context.heap.mem i)) pos finish ∧
      cursorEnd (fun i => hexByte (byteAt a s.context.heap.mem i)) pos finish ≤ finish := by
  apply cursor_loop_source header ordered bound
  intro t cursor ht le heap
  simpa only [heap] using hex_test callees a t cursor finish ht le bound

theorem hex_loop_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (pos finish : Nat)
    (facts : ColorFrame a finish c pos) (header : CursorScope a s pos finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ (t : Config) (final : Scope),
      Checked lexerS3 a colorLoop c .normal [] t ∧ t.frame = c.frame ∧
      CoreRules.ReadEffect quoteKeep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram [hexLoop] s .normal final ∧
      CursorScope a final (cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish) finish ∧
      LocalEffect ["i"] s final ∧ SharedStateAgree scanLineFn c.frame t.state final.context ∧
      t.frame.read t.state "i@1393" = .ok (u64 (cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish)) ∧
      pos ≤ cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish ∧
      cursorEnd (fun i => hexByte (byteAt a c.state.mem i)) pos finish ≤ finish := by
  obtain ⟨t,checked,frame,effect,after⟩ := color_loop_exact a c pos finish facts ordered bound
  obtain ⟨final,path,headerFinal,localEffect,lower,upper⟩ := hex_loop_source callees a s pos finish header ordered bound
  have same : s.context.heap.mem = c.state.mem := shared.1.symm
  refine ⟨t,final,checked,frame,effect,path,by simpa only [same] using headerFinal,localEffect,?_,?_,?_,?_⟩
  · exact shared_read_effect (localEffect.shared_scan (by simp) (by simp) shared)
      (restrict_read effect (fun _ member => List.mem_append_left _ member))
  · exact after.inputs ("i@1393",_) (by simp [colorEnv,u64])
  · simpa only [same] using lower
  · simpa only [same] using upper

#print axioms hex_loop_joint
end S6.ScanLine
