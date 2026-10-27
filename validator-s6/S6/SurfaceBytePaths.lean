import S6.SurfacePredicatePaths

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact source reads retain byte and initialization guards.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem source_read_field (a : EntryInput) (c : Surface.Context) (index : Nat)
    (buf : c.buffer "b" = .ok (sourceBuffer a)) (hi : index < a.n+64)
    (nowrap : a.source.toNat + (a.n+64) ≤ 2^64)
    (initialized : c.heap.initialized (a.source+BitVec.ofNat 64 index) = true) :
    readField layouts c "b" index "value" =
      .ok (.scalar .u8 (.bits .w8 (c.heap.mem (a.source+BitVec.ofNat 64 index)))) := by
  have ix : index < 2^64 := by omega
  have addr : BitVec.ofNat 64 (a.source.toNat+index) = a.source+BitVec.ofNat 64 index := by
    simp only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have bound : a.source.toNat+index ≤ 18446744073709551615 := by omega
  have access : address layouts c "b" index "value" false =
      .ok (sourceBuffer a, ⟨"value",0,.int .w8 .unsigned⟩,a.source+BitVec.ofNat 64 index) := by
    simp [address,memoryProgram,buf,accessAddress,lift,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Except.mapError,Frame.buffer,sourceBuffer,layouts,Validator.Showcase.FragmentV1.Program.layout,sourceLayout,
      Layout.valid,Ty.valid,Option.toExcept,List.find?,Nat.mod_one,bound,
      Validator.Showcase.FragmentV1.eval,Value.asNat,Ty.bytes,Width.bits,
      Nat.mod_eq_of_lt ix,hi,nowrap,addr,initialized,initializedRange]
    rfl
  simp only [readField,access,fieldValue,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Hoare.Symbolic.read_byte]

theorem source_index_path (scope : Scope) (index : Nat)
    (integer : ExprPath layouts p indexExpr scope (Val.nat .size index) scope)
    (buf : scope.context.buffer "b" = .ok (sourceBuffer a)) (hi : index < a.n+64)
    (nowrap : a.source.toNat+(a.n+64) ≤ 2^64)
    (initialized : scope.context.heap.initialized (a.source+BitVec.ofNat 64 index) = true) :
    ExprPath layouts p (.index "b" indexExpr) scope
      (Val.nat .u8 (byteAt a scope.context.heap.mem index)) scope := by
  apply ExprPath.byteIndex integer
    (nat_value .size index (by change index < 2^64; omega))
  simpa only [Val.nat,IntTy.width,byteAt,Width.bits,BitVec.ofNat_toNat,BitVec.setWidth_eq] using
    source_read_field a scope.context index buf hi nowrap initialized

theorem at_body_path (scope : Scope) (index : Nat)
    (bufRead : machineRead scope.context scope.loans "b" = .ok (.buffer (sourceBuffer a)))
    (indexRead : machineRead scope.context scope.loans "i" = .ok (Val.nat .size index))
    (buf : scope.context.buffer "b" = .ok (sourceBuffer a))
    (hi : index < a.n+64) (hn : a.n ≤ 16777214)
    (nowrap : a.source.toNat+(a.n+64) ≤ 2^64)
    (initialized : scope.context.heap.initialized (a.source+BitVec.ofNat 64 index) = true) :
    BodyPath layouts p atFn.body scope
      (.returned (Val.nat .u8 (byteAt a scope.context.heap.mem index))) scope := by
  have test : ExprPath layouts p (.binary .lt (.var "i") (.len "b")) scope (.bool true) scope := by
    apply ExprPath.nat_binary (ExprPath.var indexRead) (ExprPath.len bufRead (by change a.n+64 ≤ 9007199254740991; omega)) rfl rfl
      (by change index < 2^64; omega) (by change a.n+64 < 2^64; omega)
    simp [sourceBuffer,hi]
  apply BodyPath.branch test
  exact BodyPath.result (source_index_path scope index (ExprPath.var indexRead) buf hi nowrap initialized)

theorem at_call_path (scope : Scope) (index : Nat)
    (lookup : p.find? (·.name == "at") = some atFn)
    (bufferArg : ExprPath layouts p bufferExpr scope (.buffer (sourceBuffer a)) scope)
    (indexArg : ExprPath layouts p indexExpr
      {scope with context := {scope.context with reservations := ("b",false) :: scope.context.reservations}}
      (Val.nat .size index)
      {scope with context := {scope.context with reservations := ("b",false) :: scope.context.reservations}})
    (unreserved : scope.context.reservations = [])
    (hi : index < a.n+64) (hn : a.n ≤ 16777214)
    (nowrap : a.source.toNat+(a.n+64) ≤ 2^64)
    (initialized : scope.context.heap.initialized (a.source+BitVec.ofNat 64 index) = true) :
    ExprPath layouts p (.call "at" [bufferExpr,indexExpr]) scope
      (Val.nat .u8 (byteAt a scope.context.heap.mem index)) scope := by
  let bindings : List (String × Val) := [("b",.buffer (sourceBuffer a)),("i",Val.nat .size index)]
  let entry := calleeScope atFn scope.context bindings
  have args : ArgumentsPath layouts p atFn atFn.params [bufferExpr,indexExpr] [] []
      scope.context.reservations scope.loans scope entry scope.context [] := by
    apply ArgumentsPath.cons bufferArg rfl (by rfl)
    apply ArgumentsPath.cons indexArg rfl (by rfl)
    exact ArgumentsPath.nil
  have bufRead : machineRead entry.context entry.loans "b" = .ok (.buffer (sourceBuffer a)) := by
    simp [entry,calleeScope,callEntry,machineRead,bindings,Context.read,unreserved,List.find?,sourceBuffer,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have ibuf : entry.context.buffer "b" = .ok (sourceBuffer a) := by
    change entry.context.read "b" >>= (fun v => match v with | .buffer b => pure b | _ => throw (.invalid "expected buffer descriptor")) = _
    change entry.context.read "b" = .ok (.buffer (sourceBuffer a)) at bufRead
    simp [bufRead,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have body := at_body_path (p := p) entry index bufRead (by rfl) ibuf hi hn nowrap initialized
  have copy : copyOut scope.context entry.context [] = .ok scope.context := by
    simp [copyOut,callExit,entry,calleeScope,callEntry,List.foldlM,Pure.pure,Except.pure]
  simpa only [entry,calleeScope,callEntry,atFn] using ExprPath.call (fn := atFn) lookup args body copy

end S6.Pilot
