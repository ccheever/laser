import S6.ScanLine.LoopScope
import S6.ScanLine.Invariant
import S6.ScanLine.LoopPrefix
import S6.ScanLine.LoopValues

/-!
[inferred] A single full header carries both machine states and all observations
through the outer rank induction. It is an invariant, not a history.
-- @ref LLP 0002.003.001#8-the-s6-pilot — outer loop joint invariant.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

structure LoopHeader (a : EntryInput) (initial : LexState) (start finish available : Nat)
    (c : Config) (s : Scope) (current : LexState) (cursor bad : Nat) : Prop where
  live : LiveFrame scanLineFn c
  inv : ScanInvariant a c initial current start finish cursor available
  flags : ScanFlags initial current
  initialBounds : initial.depth ≤ start ∧ initial.base ≤ start
  endInput : Inputs c [("end@1289",u64 finish)]
  source : LoopScope a s cursor finish
  fields : FieldsAgree s.context current
  badRead : s.context.read "bad_col" = .ok (Val.nat .u32 bad)
  tokensRead : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a))
  free : s.context.reservations.any (fun r => r.1 == "toks") = false
  shared : SharedStateAgree scanLineFn c.frame c.state s.context

variable {a : EntryInput} {initial current : LexState} {start finish available cursor bad : Nat} {c t : Config} {s : Scope}

theorem LoopHeader.with_todo (header : LoopHeader a initial start finish available c s current cursor bad)
    (todo : List Task) : LoopHeader a initial start finish available {c with todo} s current cursor bad :=
  ⟨Split.live_todo header.live _,header.inv,header.flags,header.initialBounds,header.endInput,header.source,header.fields,
    header.badRead,header.tokensRead,header.free,header.shared⟩

theorem LoopHeader.after_admission (header : LoopHeader a initial start finish available c s current cursor bad)
    (path : CoreRules.ReadPath lexerS3 a Scan.scanReadonly c t)
    (inv : ScanInvariant a t initial current start finish cursor available)
    (endInput : Inputs t [("end@1289",u64 finish)]) :
    LoopHeader a initial start finish available t s current cursor bad := by
  have live := read_path_live path header.live
  obtain ⟨_,_,_,_,frame,callers,effect⟩ := path
  refine ⟨live,inv,header.flags,header.initialBounds,endInput,header.source,header.fields,
    header.badRead,header.tokensRead,header.free,?_⟩
  simpa only [frame] using shared_read_effect header.shared effect

theorem outer_test (header : LoopScope a s cursor finish) (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram condition s (.bool (decide (cursor < finish))) s := by
  apply ExprPath.nat_binary (op := .lt) (ExprPath.var header.cursor) (ExprPath.var header.limit) rfl rfl
    (by have := header.view.maxInput; change cursor < 2^64; omega)
    (by have := header.view.maxInput; change finish < 2^64; omega)
  rfl

theorem outer_invariants (header : LoopScope a s cursor finish) (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ClausesHold fullLayouts fullProgram invariants s := by
  intro clause member
  change clause ∈ [.binary .andThen (.binary .le (.var "i") (.var "end")) (.binary .le (.var "end") (.len "b"))] at member
  cases List.mem_singleton.mp member
  have hn := header.view.maxInput
  have first := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var header.cursor) (ExprPath.var header.limit) rfl rfl
    (by change cursor < 2^64; omega) (by change finish < 2^64; omega) rfl
  have length : ExprPath fullLayouts fullProgram (.len "b") s (Val.nat .size (a.n+64)) s :=
    ExprPath.len header.view.read (by change a.n+64 ≤ 9007199254740991; omega)
  have last := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var header.limit) length rfl rfl (by change finish < 2^64; omega) (by change a.n+64 < 2^64; omega) rfl
  exact ExprPath.andThen (expr_result (other := .bool true) first (by simp [ordered]))
    (expr_result (other := .bool true) last (by simp [show finish ≤ a.n+64 by omega]))

theorem outer_rank (header : LoopScope a s cursor finish) (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram rank s (Val.nat .size (finish-cursor)) s := by
  apply ExprPath.nat_binary (op := .sub) (ExprPath.var header.limit) (ExprPath.var header.cursor) rfl rfl
    (by have := header.view.maxInput; change finish < 2^64; omega)
    (by have := header.view.maxInput; change cursor < 2^64; omega)
  simp only [ordered,↓reduceIte]
end S6.ScanLine
