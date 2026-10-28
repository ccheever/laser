import S6.LexSpans.PhysicalSource
import S6.ScanLine.ScalarPredicateCall
import S6.ScanLine.Closed
import S6.ScanLine.Local

/-!
[inferred] The leading-space source loop uses the supplied space joint, checks
its annotations, and records tabs through the actual conditional assignment.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual leading-space source body and rank.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def spaceCondition : Surface.Expr := .binary .andThen (.binary .lt (.var "pos") (.var "end"))
  (.call "space" [.index "b" (.var "pos")])
def spaceInvariants : List Surface.Expr :=
  [.binary .andThen (.binary .le (.var "pos") (.var "end")) (.binary .le (.var "end") (.len "b"))]
def spaceRank : Surface.Expr := .binary .sub (.var "end") (.var "pos")
def tabStatement : Surface.Stmt :=
  .branch (.binary .eq (.index "b" (.var "pos")) (.num .u8 9)) [.set (.local "tab") (.boolean true)] []
def spaceBody : List Surface.Stmt := [tabStatement,
  .addAssign (.local "pos") (.num .size 1)]

structure SpaceSource (a : EntryInput) (s : Scope) (cursor finish : Nat) (tab : Bool) : Prop where
  params : Parameters a s
  view : SourceView a s
  cursorRead : machineRead s.context s.loans "pos" = .ok (Val.nat .size cursor)
  limit : machineRead s.context s.loans "end" = .ok (Val.nat .size finish)
  tabRead : machineRead s.context s.loans "tab" = .ok (.bool tab)
  writableCursor : (s.readonly.contains "pos" || s.loans.contains "pos") = false
  writableTab : (s.readonly.contains "tab" || s.loans.contains "tab") = false

def tabScope (s : Scope) (flag : Bool) : Scope := {s with context := if flag then s.context.set "tab" (.bool true) else s.context}
def spaceScope (s : Scope) (cursor : Nat) (flag : Bool) : Scope :=
  put (tabScope s flag) "pos" (Val.nat .size (cursor+1))

theorem space_test_source (helpers : Joint.HelpersReady) (header : SpaceSource a s cursor finish tab)
    (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram spaceCondition s
      (.bool (RootPhysical.Space.test a s.context.heap.mem finish cursor)) s := by
  have hn := header.view.maxInput
  have left := size_lt (layouts := fullLayouts) (p := fullProgram) (ExprPath.var header.cursorRead) (ExprPath.var header.limit)
    (by change cursor < 2^64; omega) (by change finish < 2^64; omega)
  have byte := header.view.index _ (ExprPath.var header.cursorRead) (by omega : cursor < a.n+64)
  have right := scalar_predicate_call (callees_of_helpers helpers) a .space
    (s.context.heap.mem (a.source+BitVec.ofNat 64 cursor)) s byte
  have joined := ExprPath.andThen left right
  simpa only [spaceCondition,RootPhysical.Space.test,ScalarPredicate.surface,ScalarPredicate.meaning,
    spaceByte,byteAt,show spaceFn.name = "space" from rfl,byte_beq_nat _ (by decide : 32 < 256),byte_beq_nat _ (by decide : 9 < 256)] using joined

theorem space_invariants_source (header : SpaceSource a s cursor finish tab)
    (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ClausesHold fullLayouts fullProgram spaceInvariants s := by
  intro clause member
  cases List.mem_singleton.mp member
  have hn := header.view.maxInput
  have left := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var header.cursorRead) (ExprPath.var header.limit) rfl rfl
    (by change cursor < 2^64; omega) (by change finish < 2^64; omega) rfl
  have length := ExprPath.len (layouts := fullLayouts) (p := fullProgram) header.params.source
    (by change a.n+64 ≤ 9007199254740991; omega)
  have right := ExprPath.nat_binary (op := .le) (ExprPath.var header.limit) length rfl rfl
    (by change finish < 2^64; omega) (by change a.n+64 < 2^64; omega) rfl
  exact ExprPath.andThen (expr_result (other := .bool true) left (by simp [ordered]))
    (expr_result (other := .bool true) right (by simp [sourceBuffer,show finish ≤ a.n+64 by omega]))

theorem space_rank_source (header : SpaceSource a s cursor finish tab)
    (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram spaceRank s (Val.nat .size (finish-cursor)) s :=
  size_sub (ExprPath.var header.limit) (ExprPath.var header.cursorRead)
    (by have := header.view.maxInput; change finish ≤ 9007199254740991; omega) ordered

theorem tab_scope_effect : LocalEffect ["tab"] s (tabScope s flag) := by
  cases flag
  · exact LocalEffect.refl
  · exact LocalEffect.put (by simp)

theorem space_scope_effect : LocalEffect ["pos","tab"] s (spaceScope s cursor flag) :=
  (tab_scope_effect.widen (by intro name member; simp_all)).trans (LocalEffect.put (by simp))

theorem SpaceSource.advance (header : SpaceSource a s cursor finish tab) :
    SpaceSource a (spaceScope s cursor flag) (cursor+1) finish (tab || flag) := by
  have paramSame : ∀ name ∈ parameterNames, name ∉ ["pos","tab"] := by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp
  have noPos := (Bool.or_eq_false_iff.mp header.writableCursor).2
  have noTab := (Bool.or_eq_false_iff.mp header.writableTab).2
  refine ⟨header.params.local space_scope_effect paramSame,?_,?_,?_,?_,header.writableCursor,header.writableTab⟩
  · cases flag
    · exact header.view.put (by decide)
    · exact (header.view.put (by decide : "b" ≠ "tab")).put (by decide)
  · exact read_put_scalar noPos
  · exact (space_scope_effect.machineRead (by decide : "end" ∉ ["pos","tab"])).trans header.limit
  · cases flag
    · simpa [spaceScope,tabScope,ScanLine.put] using (read_put_other (value := Val.nat .size (cursor+1)) (by decide : "tab" ≠ "pos")).trans header.tabRead
    · simpa [spaceScope,tabScope,ScanLine.put] using (read_put_other (value := Val.nat .size (cursor+1)) (by decide : "tab" ≠ "pos")).trans (read_put_bool (b := true) noTab)

theorem space_body_source (header : SpaceSource a s cursor finish tab)
    (inside : cursor < finish) (bound : finish ≤ a.n) :
    ScanLine.Prefix fullLayouts fullProgram spaceBody s .normal
      (spaceScope s cursor (s.context.heap.mem (a.source+BitVec.ofNat 64 cursor) == 9#8)) := by
  have hn := header.view.maxInput
  have test := byte_index_eq header.view (ExprPath.var header.cursorRead) (by omega : cursor < a.n+64)
    (by decide : 9 ≤ IntTy.u8.max) (by decide : 9 < 256)
  have test' : ExprPath fullLayouts fullProgram (.binary .eq (.index "b" (.var "pos")) (.num .u8 9)) s
      (.bool (s.context.heap.mem (a.source+BitVec.ofNat 64 cursor) == 9#8)) s := by
    simpa only [byteAt,byte_beq_nat _ (by decide : 9 < 256)] using test
  have tabPath : ScanLine.Prefix fullLayouts fullProgram [tabStatement] s .normal
      (tabScope s (s.context.heap.mem (a.source+BitVec.ofNat 64 cursor) == 9#8)) := by
    apply ScanLine.Prefix.branch test'
    cases h : (s.context.heap.mem (a.source+BitVec.ofNat 64 cursor) == 9#8)
    · exact ScanLine.Prefix.nil
    · exact ScanLine.Prefix.setLocal header.writableTab (ExprPath.boolean (b := true)) ScanLine.Prefix.nil
  have middle : SpaceSource a (tabScope s (s.context.heap.mem (a.source+BitVec.ofNat 64 cursor) == 9#8)) cursor finish
      (tab || (s.context.heap.mem (a.source+BitVec.ofNat 64 cursor) == 9#8)) := by
    cases h : (s.context.heap.mem (a.source+BitVec.ofNat 64 cursor) == 9#8)
    · simpa [tabScope] using header
    · exact ⟨header.params.local tab_scope_effect (by intro name member; simp [parameterNames] at member; rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp),
        header.view.put (by decide),(read_put_other (by decide : "pos" ≠ "tab")).trans header.cursorRead,
        (read_put_other (by decide : "end" ≠ "tab")).trans header.limit,(by simpa [tabScope,ScanLine.put] using (read_put_bool (s := s) (b := true) (Bool.or_eq_false_iff.mp header.writableTab).2)),
        header.writableCursor,header.writableTab⟩
  exact tabPath.append (add_local_size middle.cursorRead middle.writableCursor
    (by change cursor+1 ≤ 9007199254740991; omega) (by decide) ScanLine.Prefix.nil)

#print axioms space_body_source
end S6.LexSpans
