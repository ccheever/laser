import S6.Helpers.TemplateContext

-- @ref LLP 0002.003.001#8-the-s6-pilot — nested frame arguments retain actual region reservations and local loans.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Scanners Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]
variable {a : EntryInput} {ctx : Surface.Context}

theorem source_index_path (scope : Scope) (index : Nat)
    (integer : ExprPath layouts p indexExpr scope (Val.nat .size index) scope)
    (buf : scope.context.buffer "b" = .ok (sourceBuffer a)) (hi : index < a.n+64)
    (nowrap : a.source.toNat+(a.n+64) ≤ 2^64)
    (initialized : scope.context.heap.initialized (a.source+BitVec.ofNat 64 index) = true) :
    ExprPath layouts p (.index "b" indexExpr) scope (Val.nat .u8 (byteAt a scope.context.heap.mem index)) scope := by
  exact ExprPath.byteIndex integer (nat_value .size index (by change index < 2^64; omega))
    (full_source_read_field a scope.context index buf hi nowrap initialized)

theorem token_address_surface (a : EntryInput) (ctx : Surface.Context) (i : Nat)
    (field : String) (fld : Field) (buf : ctx.buffer "toks" = .ok (tokenBuffer a))
    (lookup : tokenLayout.fields.find? (·.name == field) = some fld)
    (hi : i < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0) :
    address layouts ctx "toks" i field true = .ok (tokenBuffer a,fld,tokenAddress a i fld.offset) :=
  full_token_address a ctx i field fld buf lookup hi nowrap align

theorem frame_call_path (indexExpr depthExpr : Surface.Expr) (index : Nat) (depth : BitVec 32)
    (indexValue : PureValue (loans := loans) layouts templateProgram
      {ctx with reservations := ("toks",true) :: ctx.reservations} indexExpr (Val.nat .size index))
    (depthValue : PureValue (loans := loans) layouts templateProgram
      {ctx with reservations := ("toks",true) :: ctx.reservations} depthExpr (.scalar .u32 (.bits .w32 depth)))
    (buf : ctx.read "toks" = .ok (.buffer (tokenBuffer a))) (unreserved : ReservationsSafe ctx)
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64)
    (align : a.tokens.toNat % 4 = 0) (readonly : List String) :
    ExprPath layouts templateProgram (.call "frame" [.var "toks",indexExpr,depthExpr]) ⟨ctx,loans,readonly⟩ .unit
      ⟨{ctx with heap := sourceHeap ctx.heap (frameModel a ctx.heap index depth)},loans,readonly⟩ := by
  let bindings : List (String × Val) := [("toks",.buffer (tokenBuffer a)),("at",Val.nat .size index),("depth",.scalar .u32 (.bits .w32 depth))]
  let entry := calleeScope frame ctx bindings
  have args : ArgumentsPath layouts templateProgram frame frame.params [.var "toks",indexExpr,depthExpr]
      [] [] ctx.reservations loans ⟨ctx,loans,readonly⟩ entry ctx [] := by
    apply ArgumentsPath.cons (pv := .buffer (tokenBuffer a)) (root := none)
      (borrowed := ("toks",true) :: ctx.reservations) (borrowedLocals := loans) (PureValue.var buf readonly) rfl
      (by simp [prepareArgument,tokenBuffer,unreserved.1,Expr.root?,Pure.pure,Except.pure])
    apply ArgumentsPath.cons (indexValue readonly) rfl (by rfl)
    apply ArgumentsPath.cons (depthValue readonly) rfl (by rfl)
    exact ArgumentsPath.nil
  have absent : ¬ ("toks",true) ∈ ctx.reservations := by
    intro member
    have hit : ctx.reservations.any (fun r => r.1 == "toks") = true := List.any_eq_true.mpr ⟨_,member,rfl⟩
    rw [unreserved.1] at hit
    cases hit
  have tokens : entry.context.buffer "toks" = .ok (tokenBuffer a) := by
    simp [entry,calleeScope,callEntry,bindings,Surface.Context.buffer,Surface.Context.read,tokenBuffer,absent,
      List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have body : BodyPath layouts templateProgram frame.body entry .normal (frameFinal entry a index depth) :=
    frame_scope_path entry a index depth tokens (by rfl) (by rfl) hi nowrap align
  have heap : (frameFinal entry a index depth).context.heap = sourceHeap ctx.heap (frameModel a ctx.heap index depth) := by
    simp only [frameFinal,tokenStore,entry,calleeScope,callEntry,sourceHeap,frameModel,storeToken,storedState,
      recordAccess,tokenField,State.markInitialized,Ty.bytes,Width.bits]
    rfl
  have copy : copyOut ctx (frameFinal entry a index depth).context [] =
      .ok {ctx with heap := sourceHeap ctx.heap (frameModel a ctx.heap index depth)} := by
    simp [copyOut,callExit,heap,List.foldlM,Pure.pure,Except.pure]
  simpa only [frame] using ExprPath.callNormal (fn := frame) (by rfl) args body copy

theorem frame_invoke_path (indexExpr depthExpr : Surface.Expr) (index : Nat) (depth : BitVec 32)
    (indexValue : PureValue (loans := loans) layouts templateProgram
      {ctx with reservations := ("toks",true) :: ctx.reservations} indexExpr (Val.nat .size index))
    (depthValue : PureValue (loans := loans) layouts templateProgram
      {ctx with reservations := ("toks",true) :: ctx.reservations} depthExpr (.scalar .u32 (.bits .w32 depth)))
    (buf : ctx.read "toks" = .ok (.buffer (tokenBuffer a))) (unreserved : ReservationsSafe ctx)
    (hi : index < a.tokenCapacity) (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (rest : TemplateReplay (loans := loans) layouts templateProgram ss
      {ctx with heap := sourceHeap ctx.heap (frameModel a ctx.heap index depth)} flow final) :
    TemplateReplay (loans := loans) layouts templateProgram (.invoke "frame" [.var "toks",indexExpr,depthExpr] :: ss) ctx flow final :=
  TemplateReplay.invoke (fun readonly _ => frame_call_path indexExpr depthExpr index depth indexValue depthValue buf unreserved hi nowrap align readonly) rest

#print axioms source_index_path
#print axioms token_address_surface
#print axioms frame_call_path
#print axioms frame_invoke_path
end S6.Pilot.ScopeTemplate
