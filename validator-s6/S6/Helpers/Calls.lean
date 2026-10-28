import S6.Helpers.Memory

-- @ref LLP 0002.003.001#8-the-s6-pilot — preserve the caller's actual reservations through read-only buffer calls.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem read_buffer_permission {ctx : Surface.Context} (read : ctx.read name = .ok (.buffer descriptor)) :
    ctx.reservations.any (fun r => r.1 == descriptor.region && r.2) = false := by
  unfold Surface.Context.read at read
  cases found : ctx.locals.find? (·.1 == name) with
  | none =>
    cases buffer : ctx.buffers.find? (·.name == name) with
    | none => simp [found,buffer,lift,Option.toExcept,Except.mapError,Bind.bind,Except.bind] at read
    | some b =>
      simp only [found,buffer,lift,Option.toExcept,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure] at read
      split at read
      · cases read
      · cases read; rename_i clear; exact Bool.eq_false_iff.mpr clear
  | some pair =>
    rcases pair with ⟨key,value⟩
    cases value <;> simp only [found,Bind.bind,Except.bind,Pure.pure,Except.pure] at read
    all_goals first | cases read | skip
    split at read
    · cases read
    · cases read; rename_i clear; exact Bool.eq_false_iff.mpr clear

theorem machine_read_reserve_scalar
    (read : machineRead ctx loans name = .ok (.scalar kind value)) :
    machineRead {ctx with reservations := reservations} loans name = .ok (.scalar kind value) := by
  unfold machineRead at read ⊢
  split at read
  · cases read
  · rename_i clear
    simp only [clear,↓reduceIte]
    exact read_reserve_scalar ctx name reservations read

theorem at_scope_path (scope : Scope) (a : EntryInput) (ir : Config) (i : BitVec 64)
    (source : Source a ir) (mem : ir.state.mem = scope.context.heap.mem)
    (init : ir.state.initialized = scope.context.heap.initialized)
    (bufRead : machineRead scope.context scope.loans "b" = .ok (.buffer (sourceBuffer a)))
    (indexRead : machineRead scope.context scope.loans "i" = .ok (Val.nat .size i.toNat)) :
    BodyPath fullLayouts fullProgram atFn.body scope
      (.returned (Val.nat .u8 (if i.toNat < a.n+64 then byteAt a ir.state.mem i.toNat else 0))) scope := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have test : ExprPath fullLayouts fullProgram (.binary .lt (.var "i") (.len "b")) scope
      (.bool (i.toNat < a.n+64)) scope := by
    apply ExprPath.nat_binary (ExprPath.var indexRead)
      (ExprPath.len bufRead (by change a.n+64 ≤ 9007199254740991; omega)) rfl rfl i.isLt
      (by change a.n+64 < 2^64; omega)
    rfl
  apply BodyPath.branch test
  by_cases hi : i.toNat < a.n+64
  · simp only [hi,decide_true,↓reduceIte,List.append_nil]
    apply BodyPath.result
    apply ExprPath.byteIndex (ExprPath.var indexRead) (nat_value .size i.toNat i.isLt)
    simpa only [mem] using full_source_read_field a scope.context i.toNat (buffer_of_machine_read bufRead)
      hi (source_nowrap source) (by rw [← init]; exact source_initialized source _ hi)
  · simp only [hi,decide_false,Bool.false_eq_true,↓reduceIte,List.append_nil]
    change BodyPath fullLayouts fullProgram [.result (.num .u8 0)] scope (.returned (Val.nat .u8 0)) scope
    exact BodyPath.result (ExprPath.num (by decide))

theorem at_scope_call (scope : Scope) (a : EntryInput) (ir : Config) (index : Nat)
    (source : Source a ir) (mem : ir.state.mem = scope.context.heap.mem)
    (init : ir.state.initialized = scope.context.heap.initialized)
    (bufferRead : machineRead scope.context scope.loans "b" = .ok (.buffer (sourceBuffer a)))
    (indexValue : ExprPath fullLayouts fullProgram indexExpr
      {scope with context := {scope.context with reservations := ("b",false) :: scope.context.reservations}}
      (Val.nat .size index)
      {scope with context := {scope.context with reservations := ("b",false) :: scope.context.reservations}})
    (small : index < 2^64) :
    ExprPath fullLayouts fullProgram (.call "at" [.var "b",indexExpr]) scope
      (Val.nat .u8 (if index < a.n+64 then byteAt a ir.state.mem index else 0)) scope := by
  let bindings : List (String × Val) := [("b",.buffer (sourceBuffer a)),("i",Val.nat .size index)]
  let entry := calleeScope atFn scope.context bindings
  have args : ArgumentsPath fullLayouts fullProgram atFn atFn.params [.var "b",indexExpr] [] []
      scope.context.reservations scope.loans scope entry scope.context [] := by
    apply ArgumentsPath.cons (ExprPath.var bufferRead) rfl (by rfl)
    apply ArgumentsPath.cons indexValue rfl (by rfl)
    exact ArgumentsPath.nil
  have clear := read_buffer_permission (context_read_of_machine_read bufferRead)
  have absent : ¬ ("b",true) ∈ scope.context.reservations := by
    intro member
    have hit : scope.context.reservations.any (fun r => r.1 == (sourceBuffer a).region && r.2) = true := List.any_eq_true.mpr ⟨("b",true),member,(show ("b" == (sourceBuffer a).region && true) = true from rfl)⟩
    rw [clear] at hit
    cases hit
  have read : machineRead entry.context entry.loans "b" = .ok (.buffer (sourceBuffer a)) := by
    simp [entry,calleeScope,callEntry,machineRead,bindings,Surface.Context.read,List.find?,sourceBuffer,
      absent,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have body := at_scope_path entry a ir (BitVec.ofNat 64 index) source mem init read
    (by simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small] using
      (show machineRead entry.context entry.loans "i" = .ok (Val.nat .size index) from rfl))
  have copy : copyOut scope.context entry.context [] = .ok scope.context := by rfl
  simpa only [atFn,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small] using
    ExprPath.call (fn := atFn) (by rfl) args body copy

#print axioms read_buffer_permission
#print axioms machine_read_reserve_scalar
#print axioms at_scope_path
#print axioms at_scope_call
end S6.Pilot
