import S6.ScanLine.PunctAdvance
import S6.ScanLine.TemplateScope
import S6.ScanLine.Arithmetic

/-!
[inferred] Emit snapshots the actual State record, including its current field
order. Its arguments reserve toks before taking the State loan; both inherited
permission lists are restored by the ordinary call-return rule.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose emit at the real, unnormalized Scope.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {ctx : Surface.Context}

theorem fields_record (fields : FieldsAgree ctx state) :
    ∃ actual, ctx.read "s" = .ok (.record actual) ∧
      ∀ name, getField (.record actual) name = getField (.record (stateFields state)) name := by
  obtain ⟨actual,read⟩ := record_of_field (fields "ntok" (Val.nat .size state.ntok) (by simp [stateFields]))
  refine ⟨actual,read,?_⟩
  intro name
  by_cases named : name ∈ stateNames
  · have member : ∃ value, (name,value) ∈ stateFields state := by
      simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
      rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [stateFields]
    obtain ⟨value,member⟩ := member
    have known := fields name value member
    simp only [read,Bind.bind,Except.bind] at known
    simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
    rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ <;> exact known
  · simpa only [read,Bind.bind,Except.bind] using fields.missing name named

theorem fields_of_lookup (read : ctx.read "s" = .ok (.record actual))
    (agree : ∀ name, getField (.record actual) name = getField (.record (stateFields state)) name) :
    FieldsAgree ctx state := by
  constructor
  · intro name value member
    simp only [read,Bind.bind,Except.bind,agree]
    simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false,Prod.mk.injEq] at member
    rcases member with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩ <;> rfl
  · intro name _
    simp only [read,Bind.bind,Except.bind,agree]

theorem read_reserve_record (read : ctx.read name = .ok (.record fields)) :
    ({ctx with reservations := reservations} : Surface.Context).read name = .ok (.record fields) := by
  unfold Surface.Context.read at read ⊢
  cases found : ctx.locals.find? (·.1 == name) with
  | none =>
    cases bf : ctx.buffers.find? (·.name == name) <;>
      simp [found,bf,Surface.lift,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError] at read
    split at read <;> cases read
  | some pair =>
    rcases pair with ⟨n,v⟩
    cases v <;> simp only [found,Bind.bind,Except.bind,Pure.pure,Except.pure] at read ⊢
    all_goals first | exact read | (split at read <;> cases read)

def emitBorrow (s : Scope) : Scope :=
  {s with context := {s.context with reservations := ("toks",true)::s.context.reservations}}

theorem emit_borrow_scalar (read : machineRead s.context s.loans name = .ok (.scalar kind value)) :
    machineRead (emitBorrow s).context (emitBorrow s).loans name = .ok (.scalar kind value) := by
  simp only [emitBorrow,machineRead,read_loans_free read,Bool.false_eq_true,↓reduceIte]
  exact read_reserve_scalar _ _ _ (context_read_of_machine_read read)

def emitScope (s : Scope) (a : EntryInput) (actual : List (String × Val)) (kind first last col : Nat) : Scope :=
  calleeScope emit s.context [("toks",.buffer (Simple.tokenBuffer a)),("kind",Val.nat .u32 kind),
    ("begin",Val.nat .size first),("end",Val.nat .size last),("col",Val.nat .size col),("s",.record actual)]

def emitColumnExpr : Surface.Expr :=
  .binary .add (.binary .sub (.var "begin") (.field "s" "base")) (.num .size 1)

def emitArgs : List Surface.Expr := [.var "toks",.var "kind",.var "begin",.var "i",emitColumnExpr,.var "s"]

theorem emit_arguments
    (tokens : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)))
    (kindRead : machineRead s.context s.loans "kind" = .ok (Val.nat .u32 kind))
    (firstRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size first))
    (lastRead : machineRead s.context s.loans "i" = .ok (Val.nat .size last))
    (column : ExprPath fullLayouts fullProgram emitColumnExpr (emitBorrow s) (Val.nat .size col) (emitBorrow s))
    (stateRead : machineRead s.context s.loans "s" = .ok (.record actual))
    (writable : s.readonly.contains "s" = false)
    (free : s.context.reservations.any (fun r => r.1 == "toks") = false) :
    ArgumentsPath fullLayouts fullProgram emit emit.params emitArgs [] [] s.context.reservations s.loans s
      (emitScope s a actual kind first last col) s.context [("s","s")] := by
  have noLoan : "s" ∉ s.loans := by simpa using read_loans_free stateRead
  have noReadonly : "s" ∉ s.readonly := by simpa using writable
  have reserved : machineRead (emitBorrow s).context (emitBorrow s).loans "s" = .ok (.record actual) := by
    simp only [emitBorrow,machineRead,read_loans_free stateRead,Bool.false_eq_true,↓reduceIte]
    exact read_reserve_record (context_read_of_machine_read stateRead)
  apply ArgumentsPath.cons (pv := .buffer (Simple.tokenBuffer a)) (root := none)
    (borrowed := ("toks",true)::s.context.reservations) (borrowedLocals := s.loans) (ExprPath.var tokens) rfl (by
    simp [prepareArgument,Simple.tokenBuffer,free,Surface.Expr.root?,Bind.bind,Except.bind,Pure.pure,Except.pure])
  apply ArgumentsPath.cons (ExprPath.var (emit_borrow_scalar kindRead)) rfl rfl
  apply ArgumentsPath.cons (ExprPath.var (emit_borrow_scalar firstRead)) rfl rfl
  apply ArgumentsPath.cons (ExprPath.var (emit_borrow_scalar lastRead)) rfl rfl
  apply ArgumentsPath.cons column rfl rfl
  apply ArgumentsPath.cons (pv := .record actual) (root := some "s")
    (borrowed := ("toks",true)::s.context.reservations) (borrowedLocals := "s"::s.loans) (ExprPath.var reserved) rfl (by
    simp [prepareArgument,Surface.Expr.root?,emitBorrow,noLoan,noReadonly,Bind.bind,Except.bind,Pure.pure,Except.pure])
  exact ArgumentsPath.nil

theorem emit_column_source (fields : FieldsAgree s.context state)
    (available : s.loans.contains "s" = false)
    (firstRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size first))
    (ordered : state.base ≤ first) (bound : first+1 ≤ IntTy.size.max) :
    ExprPath fullLayouts fullProgram emitColumnExpr (emitBorrow s)
      (Val.nat .size (first-state.base+1)) (emitBorrow s) := by
  obtain ⟨actual,read,agree⟩ := fields_record fields
  have reserved : machineRead (emitBorrow s).context (emitBorrow s).loans "s" = .ok (.record actual) := by
    simp only [emitBorrow,machineRead,available,Bool.false_eq_true,↓reduceIte]
    exact read_reserve_record read
  have base : ExprPath fullLayouts fullProgram (.field "s" "base") (emitBorrow s)
      (Val.nat .size state.base) (emitBorrow s) := by
    apply ExprPath.field
    simp only [reserved,Bind.bind,Except.bind,agree]
    rfl
  exact size_add (size_sub (ExprPath.var (emit_borrow_scalar firstRead)) base
    (by change first+1 ≤ 9007199254740991 at bound; change first ≤ 9007199254740991; omega) ordered)
    (ExprPath.num (k := .size) (n := 1) (by decide))
    (by change first+1 ≤ 9007199254740991 at bound; change first-state.base+1 ≤ 9007199254740991; omega)

#print axioms fields_record
#print axioms emit_arguments
end S6.ScanLine
