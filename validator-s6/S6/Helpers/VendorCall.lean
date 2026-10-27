import S6.Helpers.VendorPrefix

-- @ref LLP 0002.003.001#8-the-s6-pilot — identifier callee replay at the caller's inherited reservation set.
namespace S6.Pilot.VendorScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Scanners Hoare Hoare.Symbolic
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {start limit finish : Nat}
variable {loans : List String} [ClearLoans loans]

theorem ident_call (h : Data a ir ctx start limit) (prefixLen : Nat) (small : prefixLen ≤ 8)
    (read : ctx.read "prefix" = .ok (Val.nat .size prefixLen)) (hl : start+prefixLen ≤ limit) (hf : finish ≤ limit)
    (history : Prefix (fun i => identAdmit a ir.state.mem i limit) (start+prefixLen) finish)
    (stop : identAdmit a ir.state.mem finish limit = false) :
    PureValue (loans := loans) fullLayouts fullProgram ctx
      (.call "ident_end" [.var "b",.binary .add (.var "start") (.var "prefix"),.var "limit"])
      (Val.nat .size finish) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have sum reservations : PureValue (loans := loans) fullLayouts fullProgram {ctx with reservations := reservations}
      (.binary .add (.var "start") (.var "prefix")) (Val.nat .size (start+prefixLen)) :=
    pure_nat_add (ls := fullLayouts) (p := fullProgram) (PureValue.var (read_reserve_scalar _ _ _ h.first))
      (PureValue.var (read_reserve_scalar _ _ _ read)) (by change start<2^64;have hi:=h.bounds.2;omega)
      (by change prefixLen<2^64;omega) (by change start+prefixLen≤9007199254740991;have hi:=h.bounds.2;omega)
  intro readonly
  let scope : Scope := ⟨ctx,loans,readonly⟩
  let bindings : List (String × Val) := [("b",.buffer (sourceBuffer a)),("start",Val.nat .size (start+prefixLen)),("limit",Val.nat .size limit)]
  let entry := calleeScope identEnd ctx bindings
  have args : ArgumentsPath fullLayouts fullProgram identEnd identEnd.params
      [.var "b",.binary .add (.var "start") (.var "prefix"),.var "limit"] [] [] ctx.reservations loans scope entry ctx [] := by
    apply ArgumentsPath.cons (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) h.buffer readonly) rfl (by rfl)
    apply ArgumentsPath.cons (sum _ readonly) rfl (by rfl)
    apply ArgumentsPath.cons (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) (read_reserve_scalar _ _ _ h.last) readonly) rfl (by rfl)
    exact ArgumentsPath.nil
  have clear := read_buffer_permission h.buffer
  have absent : ¬ ("b",true) ∈ ctx.reservations := by
    intro member
    have hit : ctx.reservations.any (fun r => r.1 == (sourceBuffer a).region && r.2) = true :=
      List.any_eq_true.mpr ⟨("b",true),member,rfl⟩
    rw [clear] at hit
    cases hit
  have buf : machineRead entry.context entry.loans "b" = .ok (.buffer (sourceBuffer a)) := by
    simp [entry,calleeScope,callEntry,bindings,machineRead,Surface.Context.read,List.find?,sourceBuffer,absent,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have data : IdentScopeData a ir entry (start+prefixLen) limit :=
    ⟨h.source,h.memory.symm,h.initialized.symm,buf,(by rfl),(by rfl),(by rfl)⟩
  have body := ident_scope_path data h.bounds.2 hf history stop
  have heap : (identScopeAt entry finish).context.heap = ctx.heap := rfl
  have copy : copyOut ctx (identScopeAt entry finish).context [] = .ok ctx := by
    simp [copyOut,callExit,heap,List.foldlM,Pure.pure,Except.pure]
  simpa only [identEnd] using ExprPath.call (fn := identEnd) (by rfl) args body copy

#print axioms ident_call
end S6.Pilot.VendorScope
