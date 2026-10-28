import S6.LexSpans.HeaderLineJoint

/-!
[inferred] The actual root annotations use only named State base, n and count.
Their bounds are already supplied by the checked header or post-break resources.
-- @ref LLP 0002.003.001#8-the-s6-pilot — execute source outer invariant and rank.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem outer_source_invariants (params : Parameters a scope) (fields : Joint.FieldEntry.state scope state)
    (countRead : machineRead scope.context scope.loans "count" = .ok (Val.nat .size count))
    (baseBound : state.base≤a.n) (maxInput : a.n≤16777214) (positive : 1≤count) (slots : count≤5793) :
    ClausesHold fullLayouts fullProgram invariants scope := by
  have baseSmall : state.base<2^64 := by omega
  have nSmall : a.n<2^64 := by omega
  have countSmall : count<2^64 := by omega
  have base := ExprPath.field (layouts := fullLayouts) (p := fullProgram) (state_read (field := "base") fields (by rfl))
  have first := ExprPath.nat_binary (op := .le) base (ExprPath.var params.n) rfl rfl baseSmall nSmall rfl
  have second := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var params.n) (ExprPath.num (k := .size) (n := 16777214) (by decide)) rfl rfl nSmall (by decide) rfl
  have third := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .ge)
    (ExprPath.var countRead) (ExprPath.num (k := .size) (n := 1) (by decide)) rfl rfl countSmall (by decide) rfl
  have fourth := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var countRead) (ExprPath.num (k := .size) (n := 5793) (by decide)) rfl rfl countSmall (by decide) rfl
  intro clause member
  change clause∈[.binary .andThen (.binary .le (.field "s" "base") (.var "n")) (.binary .le (.var "n") (.num .size 16777214)),
    .binary .andThen (.binary .ge (.var "count") (.num .size 1)) (.binary .le (.var "count") (.num .size 5793))] at member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl|rfl
  · exact ExprPath.andThen (expr_result (other := .bool true) first (by simp [baseBound]))
      (expr_result (other := .bool true) second (by simp [maxInput]))
  · exact ExprPath.andThen (expr_result (other := .bool true) third (by simp [positive]))
      (expr_result (other := .bool true) fourth (by simp [slots]))

theorem header_source_invariants (header : Header a head scope) : ClausesHold fullLayouts fullProgram invariants scope := by
  have stack : IndentStack a head.c a.scratch head.count head.s.base := header.ir.1.2.2.2.2.2.2.2.2.2.1
  exact outer_source_invariants header.params header.state header.count header.ir.1.2.1.2.2.2.2.1
    (RootPhysical.root_source header.ir.1.1).1.1.1 stack.1 stack.2.1

theorem exit_source_invariants (info : ExitInfo a c state count consumed) (view : OutputView a c scope state count consumed) :
    ClausesHold fullLayouts fullProgram invariants scope :=
  outer_source_invariants view.params view.fields view.countRead view.ir.2.2.2.1.2.2.2.2.1
    view.ir.1.1.1.1 info.stack.1 info.stack.2.1

theorem header_source_test (header : Header a head scope) :
    ExprPath fullLayouts fullProgram condition scope (.bool (decide (head.s.base<a.n))) scope :=
  size_lt (ExprPath.field (state_read (field := "base") header.state (by rfl))) (ExprPath.var header.params.n)
    (by have hn : a.n≤16777214 := header.ir.1.1.1.1.1; have := header.ir.1.2.1.2.2.2.2.1; omega)
    (by have hn : a.n≤16777214 := header.ir.1.1.1.1.1; omega)

theorem header_source_rank (header : Header a head scope) :
    ExprPath fullLayouts fullProgram rank scope (Val.nat .size (a.n-head.s.base)) scope :=
  size_sub (ExprPath.var header.params.n) (ExprPath.field (state_read (field := "base") header.state (by rfl)))
    (by have hn : a.n≤16777214 := header.ir.1.1.1.1.1; change a.n≤9007199254740991; omega)
    header.ir.1.2.1.2.2.2.2.1

#print axioms outer_source_invariants
end S6.LexSpans
