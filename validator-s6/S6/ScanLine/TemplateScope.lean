import S6.ScanLine.CallScope
import S6.ScanLine.FieldsUpdate

/-!
[inferred] Five actual template arguments reserve buffers in written order and
restore the caller's inherited reservation/loan/readonly lists at body entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual template callee scopes.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope}

theorem context_read_borrow (context : Surface.Context) (region name : String) :
    ({context with reservations := (region,false)::context.reservations}).read name = context.read name := by
  unfold Surface.Context.read
  cases found : context.locals.find? (·.1 == name) with
  | none =>
    cases context.buffers.find? (·.name == name) <;> simp [List.any_cons,Bool.and_false,Bind.bind,Except.bind]
  | some pair =>
    rcases pair with ⟨key,value⟩
    cases value <;> simp [List.any_cons,Bool.and_false]

theorem read_borrow_read (read : machineRead s.context s.loans name = .ok value) :
    machineRead (readBorrow s region).context (readBorrow s region).loans name = .ok value := by
  simpa only [readBorrow,machineRead,context_read_borrow] using read

def templateEntry (s : Scope) (a : EntryInput) (begin finish scratch : Nat) : Scope :=
  calleeScope templateEnd s.context [("b",.buffer (sourceBuffer a)),("start",Val.nat .size begin),
    ("limit",Val.nat .size finish),("scratch",Val.nat .size scratch),("toks",.buffer (Simple.tokenBuffer a))]

theorem template_arguments (buffer : machineRead s.context s.loans "b" = .ok (.buffer (sourceBuffer a)))
    (first : machineRead s.context s.loans "i" = .ok (Val.nat .size begin))
    (last : machineRead s.context s.loans "end" = .ok (Val.nat .size finish))
    (scratchRead : machineRead s.context s.loans "scratch_start" = .ok (Val.nat .size scratch))
    (tokens : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)))
    (free : s.context.reservations.any (fun r => r.1 == "toks") = false) :
    ArgumentsPath fullLayouts fullProgram templateEnd templateEnd.params
      [.var "b",.var "i",.var "end",.var "scratch_start",.var "toks"] [] []
      s.context.reservations s.loans s (templateEntry s a begin finish scratch) s.context [] := by
  apply ArgumentsPath.cons (ExprPath.var buffer) rfl (by rfl)
  apply ArgumentsPath.cons (ExprPath.var (read_borrow_read first)) rfl (by rfl)
  apply ArgumentsPath.cons (ExprPath.var (read_borrow_read last)) rfl (by rfl)
  apply ArgumentsPath.cons (ExprPath.var (read_borrow_read scratchRead)) rfl (by rfl)
  refine ArgumentsPath.cons (pv := .buffer (Simple.tokenBuffer a)) (root := none)
    (borrowed := ("toks",true)::("b",false)::s.context.reservations) (borrowedLocals := s.loans)
    (ExprPath.var (read_borrow_read tokens)) rfl ?_ ?_
  · simp [prepareArgument,Simple.tokenBuffer,sourceBuffer,Surface.Expr.root?,readBorrow,List.any_cons,free,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · exact ArgumentsPath.nil

theorem with_heap_read : (withHeap s heap).context.read name = s.context.read name := rfl

theorem fields_with_heap (fields : FieldsAgree s.context state) : FieldsAgree (withHeap s heap).context state := ⟨fields.known,fields.missing⟩

end S6.ScanLine
