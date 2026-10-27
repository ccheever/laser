import S6.SurfaceEmitRun
import S6.SurfacePaths

-- @ref LLP 0002.003#4-sequence-gates-and-cost — exact permissions and complete State effects for emit.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def emitScope (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat)
    (readonly : List String) : Scope := ⟨emitContext a heap s kind begin finish col,[],readonly⟩

theorem conversion_path (scope : Scope) (name : String) (n : Nat)
    (read : machineRead scope.context scope.loans name = .ok (Val.nat .size n))
    (hn64 : n < 2^64) (hn32 : n ≤ 4294967295) :
    ExprPath ls p (conversion name) scope (.scalar .u32 (.bits .w32 (BitVec.ofNat 32 n))) scope := by
  have convert : applyUnary .tryU32 (Val.nat .size n) = .ok (.option32 (some (BitVec.ofNat 32 n))) := by
    simp [applyUnary,Val.asInt,Val.nat,Value.asInt,integer,IntTy.signed,IntTy.width,Width.bits,
      lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Nat.mod_eq_of_lt hn64,show (Signedness.unsigned == .signed) = false from rfl,show (n : Int) ≤ 4294967295 by omega,IntTy.max]
  apply ExprPath.unary (expr := .unwrap (.tryU32 (.var name))) (op := .unwrap)
    (ExprPath.unary (expr := .tryU32 (.var name)) (op := .tryU32) (ExprPath.var read) convert (by intro stack; rfl))
    (by rfl) (by intro stack; rfl)

theorem packed_path (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat)
    (readonly : List String) (hc : col ≤ 16777215) :
    ExprPath layouts p (.binary .bitOr (.binary .shl (conversion "col") (.num .i53 8)) (.var "kind"))
      (emitScope a heap s kind begin finish col readonly)
      (.scalar .u32 (.bits .w32 (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind)))
      (emitScope a heap s kind begin finish col readonly) := by
  apply ExprPath.binary (x := Val.nat .u32 (256*col)) (y := Val.nat .u32 kind)
  · exact ExprPath.binary
      (conversion_path _ "col" col (by rfl) (by omega) (by omega))
      (ExprPath.num (by decide)) rfl rfl
      ((u32_shift8_range col (by omega)).trans (by simp [show col*256 ≤ 4294967295 by omega]))
  · exact ExprPath.var (by rfl)
  · rfl
  · rfl
  · change checkedBinary .bitOr (Val.nat .u32 (256*col)) (Val.nat .u32 kind) = _
    have hpack := (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind).isLt
    have hpack' : 256*col % 4294967296 ||| kind % 4294967296 ≤ 4294967295 := by
      simp only [BitVec.toNat_or,BitVec.toNat_ofNat,Nat.reducePow] at hpack
      omega
    simp [checkedBinary,IntTy.signed,Val.nat,Value.asNat,Surface.lift,Except.mapError,
      Bind.bind,Except.bind,Pure.pure,Except.pure,IntTy.width,IntTy.max,Width.bits,
      unsigned_or32,hpack',show (IntTy.u32 != .u32) = false from rfl]

theorem emit_store_path (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat)
    (field : String) (off : Nat) (rhs : Surface.Expr) (value : BitVec 32) (readonly : List String)
    (hi : s.ntok < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0)
    (lookup : tokenLayout.fields.find? (·.name == field) = some (tokenField field off))
    (rhsPath : ExprPath layouts p rhs (emitScope a heap s kind begin finish col readonly)
      (.scalar .u32 (.bits .w32 value)) (emitScope a heap s kind begin finish col readonly))
    (rest : BodyPath layouts p ss (emitScope a
      (storedState heap (tokenBuffer a) (tokenField field off) (tokenAddress a s.ntok off)
        (.bits .w32 value) default) s kind begin finish col readonly) flow final) :
    BodyPath layouts p (.set (.element "toks" (.field "s" "ntok") field) rhs :: ss)
      (emitScope a heap s kind begin finish col readonly) flow final := by
  apply BodyPath.setElement (iv := Val.nat .size s.ntok) (n := s.ntok)
    (buf := tokenBuffer a) (fld := tokenField field off) (addr := tokenAddress a s.ntok off)
    (v := .scalar .u32 (.bits .w32 value))
  · exact ExprPath.field (by rfl)
  · simp [Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,
      Nat.mod_eq_of_lt (show s.ntok < 2^64 by omega),Pure.pure,Except.pure]
  · exact token_address_surface a _ s.ntok field _ (by rfl) lookup hi nowrap align
  · exact rhsPath
  · rfl
  · exact rest

theorem emit_increment_path (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat)
    (readonly : List String) (mutableState : readonly.contains "s" = false)
    (hsize : s.ntok+1 ≤ 9007199254740991) :
    BodyPath layouts p [.addAssign (.field "s" "ntok") (.num .size 1)]
      (emitScope a heap s kind begin finish col readonly) .normal
      (emitScope a heap {s with ntok := s.ntok+1} kind begin finish col readonly) := by
  apply BodyPath.addField (x := Val.nat .size s.ntok) (y := Val.nat .size 1)
    (v := Val.nat .size (s.ntok+1))
  · simpa only [emitScope,List.contains_nil,Bool.or_false] using mutableState
  · rfl
  · rfl
  · exact ExprPath.num (by decide)
  · exact (size_add_range s.ntok 1 (by omega) (by decide)).trans (by simp [IntTy.max,hsize])
  · rfl
  · exact BodyPath.nil

theorem emit_source_path (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col : Nat)
    (readonly : List String) (mutableState : readonly.contains "s" = false)
    (hnref : s.nref < 2^64) (hsize : s.ntok+1 ≤ 9007199254740991)
    (hindex : s.nref = 0 → s.ntok < a.tokenCapacity)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (hbegin : begin ≤ 4294967295) (hfinish : finish ≤ 4294967295) (hcol : col ≤ 16777215) :
    BodyPath layouts p emit.body (emitScope a heap s kind begin finish col readonly) .normal
      (emitScope a (emitModel a heap s kind begin finish col)
        {s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)} kind begin finish col readonly) := by
  have test : checkedBinary .eq (Val.nat .size s.nref) (Val.nat .size 0) = .ok (.bool (s.nref == 0)) := by
    simp [checkedBinary,IntTy.signed,Val.nat,Value.asNat,IntTy.width,IntTy.max,Width.bits,
      lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
      show (IntTy.size != .size) = false from rfl,Nat.mod_eq_of_lt hnref]
  apply BodyPath.branch (ExprPath.binary (ExprPath.field (by rfl)) (ExprPath.num (by decide)) rfl rfl test)
  by_cases hz : s.nref = 0
  · simp only [hz,beq_self_eq_true,↓reduceIte,List.append_nil,emitBody]
    apply emit_store_path (field := "start") (off := 0) (value := BitVec.ofNat 32 begin)
      (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
      (rhsPath := conversion_path _ "begin" begin (by rfl) (by omega) hbegin)
    apply emit_store_path (field := "end") (off := 4) (value := BitVec.ofNat 32 finish)
      (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
      (rhsPath := conversion_path _ "end" finish (by rfl) (by omega) hfinish)
    apply emit_store_path (field := "line") (off := 8) (value := BitVec.ofNat 32 s.line)
      (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
      (rhsPath := ExprPath.field (by rfl))
    apply emit_store_path (field := "col_kind") (off := 12)
      (value := BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind)
      (hi := hindex hz) (nowrap := nowrap) (align := align) (lookup := by rfl)
      (rhsPath := packed_path a _ s kind begin finish col readonly hcol)
    have increment := emit_increment_path (p := p) a
      (storeToken a heap s.ntok (emittedToken s kind begin finish col) default default default default)
      s kind begin finish col readonly mutableState hsize
    refine Eq.mp ?_ increment
    congr 1 <;> simp only [emitModel,hz,ite_true,storeToken,emittedToken,storedState,recordAccess,
      State.markInitialized,emitScope,emitContext,heapView] <;> rfl
  · simp only [hz,beq_iff_eq,↓reduceIte,List.append_nil,emitModel,Nat.add_zero]
    exact BodyPath.nil

#print axioms emit_source_path
end S6.Pilot
