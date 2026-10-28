import S6.LexSpans.LevelMemory
import S6.LexSpans.SourceHeader
import Validator.Showcase.LexerCore.RootSnapshot.Manual

/-!
[inferred] Full-layout Token addresses and initialized whole-record reads at
arbitrary actual root Scopes, retaining all caller locals and permissions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — manual recovery newline memory boundary.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {ctx : Surface.Context} {s : Scope}

theorem full_token_address
    (read : ctx.buffer "toks" = .ok (Simple.tokenBuffer a))
    (lookup : tokenLayout.fields.find? (·.name == field) = some fld)
    (inside : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (alignment : a.tokens.toNat % 4 = 0)
    (initialized : write = false → initializedRange ctx.heap (Simple.tokenAddress a index fld.offset) fld.ty.bytes = true) :
    address fullLayouts ctx "toks" index field write =
      .ok (Simple.tokenBuffer a,fld,Simple.tokenAddress a index fld.offset) := by
  have member := List.mem_of_find?_eq_some lookup
  have endBound : a.tokens.toNat+index*16+fld.offset+fld.ty.bytes ≤ 2^64 := by
    simp only [tokenLayout,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> simp only [Field.offset,Ty.bytes,Width.bits] <;> omega
  have indexSmall : index < 2^64 := by omega
  have layout : (memoryProgram fullLayouts).layout "Token" = .ok tokenLayout := rfl
  have valid : tokenLayout.valid = true := rfl
  have nat : (Value.bits .w64 (BitVec.ofNat 64 index)).asNat = .ok index := by
    simp [Value.asNat,Width.bits,Nat.mod_eq_of_lt indexSmall,Pure.pure,Except.pure]
  simp only [address,read,accessAddress,Simple.tokenBuffer,Frame.buffer,List.find?,beq_self_eq_true,
    Bool.true_eq_false,↓reduceIte,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Option.toExcept,layout,valid,Bool.not_true,Bool.false_eq_true,lookup,
    Validator.Showcase.FragmentV1.eval,nat]
  cases write with
  | false =>
    simp [tokenLayout,inside,nowrap,alignment,endBound,Simple.tokenAddress,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
    exact initialized rfl
  | true =>
    simp [tokenLayout,inside,nowrap,alignment,endBound,Simple.tokenAddress,
      show (BufferRole.tokens == .source) = false from rfl,
      show (BufferRole.tokens == .constant) = false from rfl,
      show (BufferRole.tokens != .source) = true from rfl,
      show (BufferRole.tokens != .constant) = true from rfl,
      Bind.bind,Except.bind,Pure.pure,Except.pure]


def tokenValues (token : Token) : List (String × Val) :=
  [("start",.scalar .u32 (.bits .w32 token.start)),("end",.scalar .u32 (.bits .w32 token.finish)),
   ("line",.scalar .u32 (.bits .w32 token.line)),("col_kind",.scalar .u32 (.bits .w32 token.colKind))]

theorem token_field_read (read : s.context.buffer "toks" = .ok (Simple.tokenBuffer a))
    (lookup : tokenLayout.fields.find? (·.name == field) = some fld)
    (inside : i < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (alignment : a.tokens.toNat % 4 = 0)
    (initialized : initializedRange s.context.heap (Simple.tokenAddress a i fld.offset) fld.ty.bytes = true) :
    readField fullLayouts s.context "toks" i field =
      fieldValue fld.ty (fld.ty.read s.context.heap.mem (Simple.tokenAddress a i fld.offset)) := by
  simp only [readField,full_token_address read lookup inside nowrap alignment (fun _ => initialized),
    Bind.bind,Except.bind]

theorem token_record_read (params : Parameters a scope) (buffers : RootBuffers a c)
    (heap : Joint.Entry.heap c scope) (tokPrefix : TokenPrefix a c count) (inside : i < count) :
    readRecord fullLayouts scope.context "toks" i =
      .ok (.record (tokenValues (readToken c.state.mem a.tokens i))) := by
  have tokens := RootSplit.Structural.root_tokens buffers
  have nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64 := Simple.token_nowrap tokens
  have alignment : a.tokens.toNat % 4 = 0 :=
    (buffers.1.1.2.2.2.2.2.2.1 _ (Simple.tokenRegion_member a)).2.2
  have read := buffer_of_machine_read params.tokens
  have index : i < a.tokenCapacity := by have := tokPrefix.1; omega
  have initialized : ∀ off ∈ [0,4,8,12],
      initializedRange scope.context.heap (Simple.tokenAddress a i off) 4 = true := by
    intro off member
    have offBound : off ≤ 12 := by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; omega
    apply List.all_eq_true.mpr
    intro j hj
    have bound : j < 4 := List.mem_range.mp hj
    have value := tokPrefix.2.1 (16*i+(off+j)) (by omega)
    rw [heap.2] at value
    simpa only [Simple.tokenAddress,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,
      Nat.mul_comm,BitVec.add_assoc,Nat.zero_add] using value
  have r0 := token_field_read (s := scope) read (fld := Simple.tokenField "start" 0) (field := "start") rfl index nowrap alignment (initialized 0 (by simp))
  have r4 := token_field_read (s := scope) read (fld := Simple.tokenField "end" 4) (field := "end") rfl index nowrap alignment (initialized 4 (by simp))
  have r8 := token_field_read (s := scope) read (fld := Simple.tokenField "line" 8) (field := "line") rfl index nowrap alignment (initialized 8 (by simp))
  have r12 := token_field_read (s := scope) read (fld := Simple.tokenField "col_kind" 12) (field := "col_kind") rfl index nowrap alignment (initialized 12 (by simp))
  simp only [readRecord,read,Surface.lift,Except.mapError,Bind.bind,Except.bind]
  change (show Surface.EvalM Val from do
    let fields ← tokenLayout.fields.mapM fun (fld : Field) => do
      pure (fld.name,← readField fullLayouts scope.context "toks" i fld.name)
    pure (.record fields)) = _
  simp only [tokenLayout,List.mapM,List.mapM.loop,r0,r4,r8,r12,Simple.tokenField,Ty.read,
    fieldValue,Bind.bind,Except.bind,Pure.pure,Except.pure,Width.bits,BitVec.setWidth_eq]
  simp only [←heap.1,tokenValues,readToken,Simple.tokenAddress,
    Simple.token_address_base,Simple.token_address_offset,BitVec.ofNat_add,BitVec.ofNat_toNat,
    BitVec.setWidth_eq,Nat.mul_comm,BitVec.add_assoc,BitVec.add_zero]
  rfl

theorem record_index_source {layouts : List Layout} {p : Surface.Program}
    (integer : ExprPath layouts p expr s value s)
    (nat : value.asNat = .ok i) (read : readRecord layouts s.context name i = .ok record) :
    ExprPath layouts p (.recordIndex name expr) s record s := by
  intro stack
  exact .next rfl (path_trans (integer (.index name none true::stack))
    (.next (by simp [machineStep,Scope.machine,Machine.accept,Machine.next,nat,lift,read,
      Except.mapError,Bind.bind,Except.bind]) .refl))

theorem token_store_source (params : Parameters a scope)
    (lookup : tokenLayout.fields.find? (·.name == field) = some (Simple.tokenField field off))
    (inside : i < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (alignment : a.tokens.toNat % 4 = 0)
    (integer : ExprPath fullLayouts fullProgram indexExpr scope (Val.nat .size i) scope)
    (rhs : ExprPath fullLayouts fullProgram rhsExpr scope (.scalar .u32 (.bits .w32 value)) scope) :
    ScanLine.Prefix fullLayouts fullProgram [.set (.element "toks" indexExpr field) rhsExpr] scope .normal
      (storeField scope (Simple.tokenAddress a i off) (Simple.tokenField field off) (.bits .w32 value)) := by
  intro suffix flow final rest
  apply BodyPath.setElement integer (nat_value .size i (by change i < 2^64; omega))
    (full_token_address (buffer_of_machine_read params.tokens) lookup inside nowrap alignment (write := true) (by intro bad; cases bad)) rhs
    (storeField_scalar rfl)
  exact rest

#print axioms full_token_address
#print axioms token_record_read
end S6.LexSpans
