import S6.SurfaceEmitFacts

-- @ref LLP 0002.003#4-sequence-gates-and-cost — finite source execution of both emit branches.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface
open Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem emit_store_step (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat)
    (field : String) (off : Nat) (rhs : Surface.Expr) (value : BitVec 32)
    (hi : s.ntok < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0)
    (lookup : tokenLayout.fields.find? (·.name == field) = some (tokenField field off))
    (rhsEval : Surface.eval layouts predicates 32 (emitContext a heap s kind begin finish col) rhs =
      .ok (.scalar .u32 (.bits .w32 value)))
    (rest : ErasedExec layouts predicates ss
      (emitContext a (storedState heap (tokenBuffer a) (tokenField field off)
        (tokenAddress a s.ntok off) (.bits .w32 value) default) s kind begin finish col) flow final) :
    ErasedExec layouts predicates (.set (.element "toks" (.field "s" "ntok") field) rhs :: ss)
      (emitContext a heap s kind begin finish col) flow final := by
  apply record_store_scalarization (fuel := 32) (i := s.ntok) (b := tokenBuffer a)
    (fld := tokenField field off) (addr := tokenAddress a s.ntok off) (value := .bits .w32 value)
  · rfl
  · omega
  · exact token_address_surface a _ s.ntok field _ (by rfl) lookup hi nowrap align
  · exact rhsEval
  · rfl
  · exact rest

theorem emit_increment (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat)
    (hsize : s.ntok+1 ≤ 9007199254740991) :
    ErasedExec layouts predicates [.addAssign (.field "s" "ntok") (.num .size 1)]
      (emitContext a heap s kind begin finish col) .normal
      (emitContext a heap {s with ntok := s.ntok+1} kind begin finish col) := by
  apply ErasedExec.addAssign (fuel := 1) (dst := .field "s" "ntok")
    (x := Val.nat .size s.ntok) (y := Val.nat .size 1) (v := Val.nat .size (s.ntok+1))
  · rfl
  · rfl
  · rfl
  · rw [size_add_range s.ntok 1 (by omega) (by decide)]
    simp [IntTy.max,hsize]
  · rfl
  · exact .nil

theorem emit_source_completion (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat)
    (hnref : s.nref < 2^64) (hsize : s.ntok+1 ≤ 9007199254740991)
    (hindex : s.nref = 0 → s.ntok < a.tokenCapacity)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (hbegin : begin ≤ 4294967295) (hfinish : finish ≤ 4294967295)
    (hcol : col ≤ 16777215) :
    ErasedExec layouts predicates emit.body (emitContext a heap s kind begin finish col) .normal
      (emitContext a (emitModel a heap s kind begin finish col)
        {s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)} kind begin finish col) := by
  have test : Surface.eval layouts predicates 3 (emitContext a heap s kind begin finish col)
      (.binary .eq (.field "s" "nref") (.num .size 0)) = .ok (.bool (s.nref == 0)) := by
    simp [Surface.eval,emitContext,stateFields,Surface.Context.read,getField,checkedBinary,IntTy.signed,
      Val.nat,Value.asNat,IntTy.width,IntTy.max,Width.bits,Surface.lift,Except.mapError,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Option.toExcept,List.find?,
      show (IntTy.size != .size) = false from rfl,Nat.mod_eq_of_lt hnref]
  apply ErasedExec.branch (fuel := 3) test
  by_cases hz : s.nref = 0
  · simp only [hz,beq_self_eq_true,↓reduceIte,List.append_nil,emitBody]
    apply emit_store_step (a := a) (s := s) (kind := kind) (begin := begin) (finish := finish) (col := col) (field := "start") (off := 0) (value := BitVec.ofNat 32 begin) (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
    · exact conversion_eval _ "begin" begin 29 (by rfl) (by omega) hbegin
    apply emit_store_step (a := a) (s := s) (kind := kind) (begin := begin) (finish := finish) (col := col) (field := "end") (off := 4) (value := BitVec.ofNat 32 finish) (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
    · exact conversion_eval _ "end" finish 29 (by rfl) (by omega) hfinish
    apply emit_store_step (a := a) (s := s) (kind := kind) (begin := begin) (finish := finish) (col := col) (field := "line") (off := 8) (value := BitVec.ofNat 32 s.line) (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
    · rfl
    apply emit_store_step (a := a) (s := s) (kind := kind) (begin := begin) (finish := finish) (col := col) (field := "col_kind") (off := 12) (value := BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind) (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
    · exact packed_eval a _ s kind begin finish col 22 hcol
    have increment := emit_increment a
      (storeToken a heap s.ntok (emittedToken s kind begin finish col) default default default default)
      s kind begin finish col hsize
    refine Eq.mp ?_ increment
    congr 1 <;> simp only [emitModel,hz,ite_true,storeToken,emittedToken,storedState,recordAccess,
        State.markInitialized,emitContext,heapView] <;> rfl
  · simp only [hz,beq_iff_eq,↓reduceIte,List.append_nil,emitModel,Nat.add_zero]
    exact .nil

#print axioms emit_source_completion
end S6.Pilot
