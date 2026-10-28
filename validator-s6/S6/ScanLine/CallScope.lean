import S6.ScanLine.CursorScope
import S6.ScanLine.Calls
import Validator.Showcase.LexerLeaf.Scanners.ReadCall

/-!
[inferred] Shared argument, buffer-read and caller-heap adapters preserve actual
loans, reservations and readonly lists. No helper body is executed here.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual source scopes at callee joints.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope} {context : Surface.Context} {frame : Frame} {ir : State}

theorem except_bind_ok (success : (first >>= next : Except ε β) = .ok value) :
    ∃ x, first = .ok x ∧ next x = .ok value := by
  cases first with
  | error e => cases success
  | ok x => exact ⟨x,rfl,success⟩

theorem read_loans_free (read : machineRead context loans name = .ok value) : loans.contains name = false := by
  unfold machineRead at read
  split at read
  · cases read
  · exact Bool.eq_false_iff.mpr (by assumption)

theorem buffer_readable (read : context.read name = .ok (.buffer descriptor)) :
    context.reservations.any (fun r => r.1 == descriptor.region && r.2) = false := by
  unfold Surface.Context.read at read
  cases found : context.locals.find? (·.1 == name) with
  | none =>
    cases buffer : context.buffers.find? (·.name == name) with
    | none => simp [found,buffer,Option.toExcept,lift,Except.mapError,Bind.bind,Except.bind] at read
    | some descriptor =>
      simp only [found,buffer,Option.toExcept,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure] at read
      split at read
      · cases read
      · cases read; exact Bool.eq_false_iff.mpr (by assumption)
  | some pair =>
    rcases pair with ⟨key,value⟩
    cases value <;> simp only [found,Bind.bind,Except.bind,Pure.pure,Except.pure] at read
    all_goals first
      | cases read
      | (split at read
         · cases read
         · cases read; exact Bool.eq_false_iff.mpr (by assumption))

def readBorrow (s : Scope) (region : String) : Scope :=
  {s with context := {s.context with reservations := (region,false)::s.context.reservations}}

theorem read_borrow_scalar (read : machineRead s.context s.loans name = .ok (.scalar kind value)) :
    machineRead (readBorrow s region).context (readBorrow s region).loans name = .ok (.scalar kind value) := by
  have available := read_loans_free read
  have preserved := read_reserve_scalar s.context name ((region,false)::s.context.reservations)
    (context_read_of_machine_read read)
  simpa only [readBorrow,machineRead,available,Bool.false_eq_true,↓reduceIte] using preserved

def sliceEntry (surface : Surface.Function) (s : Scope) (a : EntryInput)
    (firstName lastName : String) (first last : Nat) : Scope :=
  calleeScope surface s.context [("b",.buffer (sourceBuffer a)),
    (firstName,Val.nat .size first),(lastName,Val.nat .size last)]

theorem slice_arguments (params : surface.params =
      [⟨"b",.bytes,false⟩,⟨firstName,.int .size,false⟩,⟨lastName,.int .size,false⟩])
    (buffer : machineRead s.context s.loans "b" = .ok (.buffer (sourceBuffer a)))
    (firstValue : ExprPath fullLayouts fullProgram firstExpr (readBorrow s "b") (Val.nat .size first) (readBorrow s "b"))
    (lastValue : ExprPath fullLayouts fullProgram lastExpr (readBorrow s "b") (Val.nat .size last) (readBorrow s "b")) :
    ArgumentsPath fullLayouts fullProgram surface surface.params [.var "b",firstExpr,lastExpr] [] []
      s.context.reservations s.loans s (sliceEntry surface s a firstName lastName first last) s.context [] := by
  rw [params]
  apply ArgumentsPath.cons (ExprPath.var buffer) rfl (by rfl)
  apply ArgumentsPath.cons firstValue rfl (by rfl)
  apply ArgumentsPath.cons lastValue rfl (by rfl)
  exact ArgumentsPath.nil

def withHeap (s : Scope) (heap : State) : Scope := {s with context := {s.context with heap}}

theorem machine_read_heap : machineRead (withHeap s heap).context (withHeap s heap).loans name =
    machineRead s.context s.loans name := rfl

theorem CursorScope.withHeap (header : CursorScope a s pos finish)
    (initialized : heap.initialized = s.context.heap.initialized) : CursorScope a (withHeap s heap) pos finish := by
  refine ⟨⟨header.view.buffer,header.view.maxInput,header.view.nowrap,?_,header.view.read⟩,
    header.cursor,header.limit,header.writeCursor,
    ⟨header.caller.state,header.caller.column,header.caller.kind⟩,header.locals⟩
  intro index bound
  change heap.initialized _ = true
  rw [initialized]
  exact header.view.initialized index bound

theorem shared_heap (shared : SharedStateAgree scanLineFn frame ir s.context)
    (memory : heap.mem = s.context.heap.mem) (initialized : heap.initialized = s.context.heap.initialized) :
    SharedStateAgree scanLineFn frame ir (withHeap s heap).context :=
  ⟨by simpa only [withHeap,memory] using shared.1,
    by simpa only [withHeap,initialized] using shared.2.1,shared.2.2⟩

theorem shared_alloc_read_effect (shared : SharedStateAgree scanLineFn frame before context)
    (effect : AllocReadEffect Scan.scanReadonly frame before after_) :
    SharedStateAgree scanLineFn frame after_ context := by
  refine ⟨effect.memory.trans shared.1,effect.initialized.trans shared.2.1,?_⟩
  intro param member names inout_ name named
  obtain ⟨value,source,read⟩ := shared.2.2 param member names inout_ name named
  refine ⟨value,source,(effect.params name ?_).trans read⟩
  rw [←Scan.scan_readonly]
  exact List.mem_flatMap.mpr ⟨param,member,by simpa only [inout_,paramNames] using named⟩

end S6.ScanLine
