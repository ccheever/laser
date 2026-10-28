import S6.ScanLine.PunctAdvance

/-!
[inferred] The outer header precedes the mutable kind binding on its first
iteration. Only the permissions actually needed before that binding are kept.
-- @ref LLP 0002.003.001#8-the-s6-pilot — retain arbitrary inherited readonly names.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false

structure LoopScope (a : EntryInput) (s : Scope) (cursor finish : Nat) : Prop where
  view : SourceView a s
  cursor : machineRead s.context s.loans "i" = .ok (Val.nat .size cursor)
  limit : machineRead s.context s.loans "end" = .ok (Val.nat .size finish)
  writeCursor : (s.readonly.contains "i" || s.loans.contains "i") = false
  state : (s.readonly.contains "s" || s.loans.contains "s") = false
  column : (s.readonly.contains "bad_col" || s.loans.contains "bad_col") = false
  locals : Joint.Entry.localsAvailable scanLine s

variable {a : EntryInput} {s t : Scope} {cursor finish next : Nat}

theorem LoopScope.of_cursor (header : CursorScope a s cursor finish) : LoopScope a s cursor finish :=
  ⟨header.view,header.cursor,header.limit,header.writeCursor,header.caller.state,header.caller.column,header.locals⟩

theorem LoopScope.bind_aux (header : LoopScope a s cursor finish)
    (buffer : "b" ≠ name) (index : "i" ≠ name) (limit : "end" ≠ name)
    (state : "s" ≠ name) (column : "bad_col" ≠ name) : LoopScope a (bind s name mutable_ value) cursor finish :=
  ⟨header.view.bind buffer,(read_bind_other index).trans header.cursor,(read_bind_other limit).trans header.limit,
    writable_bind_other header.writeCursor index,writable_bind_other header.state state,writable_bind_other header.column column,header.locals⟩

theorem LoopScope.put_aux (header : LoopScope a s cursor finish)
    (buffer : "b" ≠ name) (index : "i" ≠ name) (limit : "end" ≠ name) : LoopScope a (put s name value) cursor finish :=
  ⟨header.view.put buffer,(read_put_other index).trans header.cursor,(read_put_other limit).trans header.limit,
    header.writeCursor,header.state,header.column,header.locals⟩

theorem LoopScope.put_cursor (header : LoopScope a s cursor finish) : LoopScope a (put s "i" (Val.nat .size next)) next finish :=
  ⟨header.view.put (by decide),read_put_scalar (Bool.or_eq_false_iff.mp header.writeCursor).2,
    (read_put_other (by decide)).trans header.limit,header.writeCursor,header.state,header.column,header.locals⟩

theorem LoopScope.local_effect (header : LoopScope a s cursor finish) (effect : LocalEffect writes s t)
    (buffer : "b" ∉ writes) (index : "i" ∉ writes) (limit : "end" ∉ writes)
    (state : "s" ∉ writes) (column : "bad_col" ∉ writes) : LoopScope a t cursor finish := by
  have sourceRead := (effect.machineRead buffer).trans header.view.read
  refine ⟨⟨?_,header.view.maxInput,header.view.nowrap,?_,sourceRead⟩,
    (effect.machineRead index).trans header.cursor,(effect.machineRead limit).trans header.limit,
    effect.allowed index header.writeCursor,effect.allowed state header.state,effect.allowed column header.column,?_⟩
  · simp [Surface.Context.buffer,context_read_of_machine_read sourceRead,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · intro n bound
    simpa only [effect.heap] using header.view.initialized n bound
  · intro name member
    simpa only [effect.loans] using header.locals name member
end S6.ScanLine
