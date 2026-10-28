import S6.ScanLine.Scope

/-!
[inferred] One source-buffer view and scalar API are shared by decimal, quoted
and hexadecimal scans. All bounds and initialization bits remain explicit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared read and arithmetic adapters.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {layouts : List Layout} {p : Surface.Program}
variable {s : Scope} {a : EntryInput} {c : Config}

theorem expr_result (path : ExprPath layouts p e s value t) (same : value = other) :
    ExprPath layouts p e s other t := by cases same; exact path

structure SourceView (a : EntryInput) (s : Scope) : Prop where
  buffer : s.context.buffer "b" = .ok (sourceBuffer a)
  maxInput : a.n ≤ 16777214
  nowrap : a.source.toNat+(a.n+64) ≤ 2^64
  initialized : ∀ i, i < a.n+64 → s.context.heap.initialized (a.source+BitVec.ofNat 64 i) = true
  read : machineRead s.context s.loans "b" = .ok (.buffer (sourceBuffer a))

theorem SourceView.of_shared (source : Source a c)
    (read : machineRead s.context s.loans "b" = .ok (.buffer (sourceBuffer a)))
    (init : c.state.initialized = s.context.heap.initialized) : SourceView a s := by
  have buffer : s.context.buffer "b" = .ok (sourceBuffer a) := by
    simp [Surface.Context.buffer,context_read_of_machine_read read,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact ⟨buffer,source.1.1.1,Simple.source_nowrap source,
    fun i bound => by rw [←init]; exact Simple.source_initialized source i bound,read⟩

theorem SourceView.put (view : SourceView a s) (different : "b" ≠ name) :
    SourceView a (put s name value) :=
  ⟨(buffer_put_other different).trans view.buffer,view.maxInput,view.nowrap,view.initialized,
    (read_put_other different).trans view.read⟩

theorem SourceView.bind (view : SourceView a s) (different : "b" ≠ name) :
    SourceView a (bind s name mutable_ value) :=
  ⟨(buffer_bind_other different).trans view.buffer,view.maxInput,view.nowrap,view.initialized,
    (read_bind_other different).trans view.read⟩

theorem SourceView.index (view : SourceView a s) (indexExpr : Surface.Expr)
    (value : ExprPath fullLayouts fullProgram indexExpr s (Val.nat .size i) s) (bound : i < a.n+64) :
    ExprPath fullLayouts fullProgram (.index "b" indexExpr) s
      (Val.nat .u8 (byteAt a s.context.heap.mem i)) s := by
  apply ExprPath.byteIndex value (nat_value .size i (by change i < 2^64; have := view.maxInput; omega))
  exact full_source_read_field a s.context i view.buffer bound view.nowrap (view.initialized i bound)

theorem nat_eq [Unsigned kind]
    (left : ExprPath layouts p lhs s (Val.nat kind x) s)
    (right : ExprPath layouts p rhs s (Val.nat kind y) s)
    (hx : x < 2^kind.width.bits) (hy : y < 2^kind.width.bits) :
    ExprPath layouts p (.binary .eq lhs rhs) s (.bool (x == y)) s :=
  ExprPath.nat_binary left right rfl rfl hx hy rfl

theorem nat_ne [Unsigned kind]
    (left : ExprPath layouts p lhs s (Val.nat kind x) s)
    (right : ExprPath layouts p rhs s (Val.nat kind y) s)
    (hx : x < 2^kind.width.bits) (hy : y < 2^kind.width.bits) :
    ExprPath layouts p (.binary .ne lhs rhs) s (.bool (x != y)) s :=
  ExprPath.nat_binary left right rfl rfl hx hy rfl

theorem local_eq_num [Unsigned kind]
    (read : machineRead s.context s.loans name = .ok (Val.nat kind x))
    (hx : x < 2^kind.width.bits) (literal : y ≤ kind.max) (hy : y < 2^kind.width.bits) :
    ExprPath layouts p (.binary .eq (.var name) (.num kind y)) s (.bool (x == y)) s :=
  nat_eq (ExprPath.var read) (ExprPath.num literal) hx hy

theorem local_ne_num [Unsigned kind]
    (read : machineRead s.context s.loans name = .ok (Val.nat kind x))
    (hx : x < 2^kind.width.bits) (literal : y ≤ kind.max) (hy : y < 2^kind.width.bits) :
    ExprPath layouts p (.binary .ne (.var name) (.num kind y)) s (.bool (x != y)) s :=
  nat_ne (ExprPath.var read) (ExprPath.num literal) hx hy

theorem add_local_size
    (read : machineRead s.context s.loans name = .ok (Val.nat .size n))
    (allowed : (s.readonly.contains name || s.loans.contains name) = false)
    (bound : n+amount ≤ IntTy.size.max) (literal : amount ≤ IntTy.size.max)
    (rest : Prefix layouts p ss (put s name (Val.nat .size (n+amount))) flow final) :
    Prefix layouts p (.addAssign (.local name) (.num .size amount) :: ss) s flow final := by
  apply Prefix.addLocal (v := Val.nat .size (n+amount)) allowed
    (context_read_of_machine_read read) (ExprPath.num literal)
  · have max : IntTy.size.max = 9007199254740991 := rfl
    exact (size_add_range n amount (by omega) (by omega)).trans (by simp [bound])
  · exact rest

end S6.ScanLine
