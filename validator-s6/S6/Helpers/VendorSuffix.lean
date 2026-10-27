import S6.Helpers.VendorCall
import S6.Helpers.VendorAfter
import S6.Helpers.Scalar

-- @ref LLP 0002.003.001#8-the-s6-pilot — whitespace history and final equality lookahead at the actual source Scope.
namespace S6.Pilot.VendorScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Scanners Hoare Hoare.Symbolic
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {entry : Scope} {start limit finish cursor : Nat}

def loopScope (entry : Scope) (cursor : Nat) : Scope :=
  {entry with context := entry.context.set "j" (Val.nat .size cursor),readonly := entry.readonly.filter (· != "j")}
def condition : Surface.Expr := .binary .andThen (.binary .lt (.var "j") (.var "limit")) (.call "space" [.index "b" (.var "j")])
def invariant : Surface.Expr := .binary .andThen (.binary .le (.var "j") (.var "limit")) (.binary .le (.var "limit") (.len "b"))
def rank : Surface.Expr := .binary .sub (.var "limit") (.var "j")
def body : List Surface.Stmt := [.addAssign (.local "j") (.num .size 1)]
def afterExpr : Surface.Expr := .binary .andThen (.binary .andThen (.binary .lt (.var "j") (.var "limit"))
  (.binary .eq (.index "b" (.var "j")) (.num .u8 61)))
  (.binary .ne (.call "at" [.var "b",.binary .add (.var "j") (.num .size 1)]) (.num .u8 61))
def after : List Surface.Stmt := [.branch afterExpr [.result (.var "end")] [.result (.var "start")]]
def suffix : List Surface.Stmt := [.letMut "j" (.var "end"),.annotatedLoop condition [invariant] rank body] ++ after

variable [ClearLoans entry.loans]

theorem cursor_path (h : Data a ir entry.context start limit) :
    machineRead (loopScope entry cursor).context entry.loans "j" = .ok (Val.nat .size cursor) := by
  simp only [loopScope,machineRead,ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "j"),Bool.false_eq_true,↓reduceIte]
  exact read_set_scalar _ _ _ _

theorem loop_index (h : Data a ir entry.context start limit) (hc : cursor ≤ limit) :
    ExprPath fullLayouts fullProgram (.index "b" (.var "j")) (loopScope entry cursor)
      (Val.nat .u8 (byteAt a ir.state.mem cursor)) (loopScope entry cursor) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  apply ExprPath.byteIndex (ExprPath.var (cursor_path h)) (nat_value .size cursor (by change cursor<2^64;have hi:=h.bounds.2;omega))
  have buf : (loopScope entry cursor).context.buffer "b" = .ok (sourceBuffer a) := by
    simp [loopScope,Surface.Context.buffer,read_set_other _ _ _ _ (by decide : "b" ≠ "j"),h.buffer,Bind.bind,Except.bind,Pure.pure,Except.pure]
  simpa only [loopScope,Surface.Context.set,h.memory] using full_source_read_field a (loopScope entry cursor).context cursor buf
    (by have hi:=h.bounds.2;omega) (source_nowrap h.source)
    (by simpa only [loopScope,Surface.Context.set,h.initialized] using source_initialized h.source cursor (by have hi:=h.bounds.2;omega))

theorem limit_read (h : Data a ir entry.context start limit) :
    machineRead (loopScope entry cursor).context entry.loans "limit" = .ok (Val.nat .size limit) := by
  simp only [loopScope,machineRead,ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "limit"),Bool.false_eq_true,↓reduceIte]
  exact (read_set_other _ _ _ _ (by decide)).trans h.last

theorem less_path (h : Data a ir entry.context start limit) (hc : cursor ≤ limit) :
    ExprPath fullLayouts fullProgram (.binary .lt (.var "j") (.var "limit")) (loopScope entry cursor)
      (.bool (cursor<limit)) (loopScope entry cursor) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  exact ExprPath.nat_binary (ExprPath.var (cursor_path h)) (ExprPath.var (limit_read h)) rfl rfl
    (by change cursor<2^64;have hi:=h.bounds.2;omega) (by change limit<2^64;have hi:=h.bounds.2;omega) rfl

theorem space_call_path (small : n < 256) (arg : ExprPath fullLayouts fullProgram actual scope (Val.nat .u8 n) scope) :
    ExprPath fullLayouts fullProgram (.call "space" [actual]) scope (.bool (spaceByte n)) scope := by
  have body (s : Scope) (read : machineRead s.context s.loans "c" = .ok (Val.nat .u8 n)) :
      BodyPath fullLayouts fullProgram spaceFn.body s (.returned (.bool (spaceByte n))) s := by
    exact BodyPath.result (ExprPath.orElse
      (ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (n := 32) (by decide)) rfl rfl small (by decide) rfl)
      (ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (n := 9) (by decide)) rfl rfl small (by decide) rfl))
  exact ExprPath.callScalar (fn := spaceFn) (by rfl) rfl arg (body _ (by rfl)) rfl

theorem condition_path (h : Data a ir entry.context start limit) (hc : cursor ≤ limit) :
    ExprPath fullLayouts fullProgram condition (loopScope entry cursor) (.bool (vendorAdmit a ir.state.mem cursor limit)) (loopScope entry cursor) :=
  ExprPath.andThen (less_path h hc) (space_call_path (ir.state.mem _).isLt (loop_index h hc))

theorem invariant_path (h : Data a ir entry.context start limit) (hc : cursor ≤ limit) :
    ClausesHold fullLayouts fullProgram [invariant] (loopScope entry cursor) := by
  intro clause member
  have same : clause = invariant := by simpa using member
  subst clause
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have hi := h.bounds.2
  have buf : machineRead (loopScope entry cursor).context entry.loans "b" = .ok (.buffer (sourceBuffer a)) := by
    simp only [loopScope,machineRead,ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "b"),Bool.false_eq_true,↓reduceIte]
    exact (read_set_other _ _ _ _ (by decide)).trans h.buffer
  apply ExprPath.andThen (a := true) (b := true)
  · exact ExprPath.nat_binary (ExprPath.var (cursor_path h)) (ExprPath.var (limit_read h)) rfl rfl
      (by change cursor<2^64;omega) (by change limit<2^64;omega) (by simp [hc])
  · exact ExprPath.nat_binary (ExprPath.var (limit_read h)) (ExprPath.len (descriptor := sourceBuffer a) buf (by change a.n+64≤9007199254740991;omega))
      rfl rfl (by change limit<2^64;omega) (by change a.n+64<2^64;omega) (by simp [sourceBuffer,show limit≤a.n+64 by omega])

theorem rank_path (h : Data a ir entry.context start limit) (hc : cursor ≤ limit) :
    ExprPath fullLayouts fullProgram rank (loopScope entry cursor) (Val.nat .size (limit-cursor)) (loopScope entry cursor) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have hi := h.bounds.2
  exact ExprPath.nat_binary (ExprPath.var (limit_read h)) (ExprPath.var (cursor_path h)) rfl rfl
    (by change limit<2^64;omega) (by change cursor<2^64;omega) (by simp [hc])

theorem increment_path (h : Data a ir entry.context start limit) (hc : cursor < limit) :
    BodyPath fullLayouts fullProgram body (loopScope entry cursor) .normal (loopScope entry (cursor+1)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have hi := h.bounds.2
  apply BodyPath.addLocal (n := "j") (x := Val.nat .size cursor) (y := Val.nat .size 1) (v := Val.nat .size (cursor+1))
  · simp [loopScope,show "j" ∉ entry.loans by simpa using ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "j")]
  · exact read_set_scalar _ _ _ _
  · exact ExprPath.num (by decide)
  · exact (size_add_range cursor 1 (by omega) (by decide)).trans (by simp [IntTy.max,show cursor+1≤9007199254740991 by omega])
  · have same : (loopScope entry cursor).context.set "j" (Val.nat .size (cursor+1)) = (loopScope entry (cursor+1)).context := by
      simp [loopScope]
    rw [same]
    exact BodyPath.nil

theorem after_path (h : Data a ir entry.context start limit) (hc : cursor ≤ limit)
    (endRead : entry.context.read "end" = .ok (Val.nat .size finish)) :
    BodyPath fullLayouts fullProgram after (loopScope entry cursor)
      (.returned (Val.nat .size (vendorResult a ir.state.mem start limit finish cursor))) (loopScope entry cursor) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have hi := h.bounds.2
  have atCall : ExprPath fullLayouts fullProgram (.call "at" [.var "b",.binary .add (.var "j") (.num .size 1)]) (loopScope entry cursor)
      (Val.nat .u8 (byteAt a ir.state.mem (cursor+1))) (loopScope entry cursor) := by
    have path := at_scope_call (loopScope entry cursor) a ir (cursor+1) h.source h.memory.symm h.initialized.symm
      (by simpa only [loopScope,machineRead,ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "b"),Bool.false_eq_true,↓reduceIte,
        read_set_other _ _ _ _ (by decide : "b" ≠ "j")] using h.buffer)
      (ExprPath.nat_binary (op := .add) (ExprPath.var (machine_read_reserve_scalar (cursor_path h))) (ExprPath.num (n := 1) (by decide)) rfl rfl
        (by change cursor<2^64;omega) (by decide) (by simp [IntTy.max,show cursor+1≤9007199254740991 by omega])) (by omega)
    simpa only [show cursor+1<a.n+64 by omega,ite_true] using path
  have test : ExprPath fullLayouts fullProgram afterExpr (loopScope entry cursor) (.bool (vendorAfterFlag a ir.state.mem cursor limit)) (loopScope entry cursor) :=
    ExprPath.andThen (ExprPath.andThen (less_path h hc)
      (ExprPath.nat_binary (loop_index h hc) (ExprPath.num (by decide)) rfl rfl (ir.state.mem _).isLt (by decide) rfl))
      (ExprPath.nat_binary atCall (ExprPath.num (by decide)) rfl rfl (ir.state.mem _).isLt (by decide) rfl)
  apply BodyPath.branch test
  by_cases flag : vendorAfterFlag a ir.state.mem cursor limit = true
  · simp only [after,flag,ite_true,List.append_nil,vendorResult]
    apply BodyPath.result (ExprPath.var _)
    simp only [loopScope,machineRead,ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "end"),Bool.false_eq_true,↓reduceIte]
    exact (read_set_other _ _ _ _ (by decide)).trans endRead
  · simp only [after,flag,ite_false,List.append_nil,vendorResult]
    apply BodyPath.result (ExprPath.var _)
    simp only [loopScope,machineRead,ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "start"),Bool.false_eq_true,↓reduceIte]
    exact (read_set_other _ _ _ _ (by decide)).trans h.first

theorem suffix_path (h : Data a ir entry.context start limit) (hf : finish ≤ limit) (hc : cursor ≤ limit)
    (endRead : machineRead entry.context entry.loans "end" = .ok (Val.nat .size finish))
    (history : Prefix (fun i => vendorAdmit a ir.state.mem i limit) finish cursor)
    (stop : vendorAdmit a ir.state.mem cursor limit = false) :
    BodyPath fullLayouts fullProgram suffix entry (.returned (Val.nat .size (vendorResult a ir.state.mem start limit finish cursor))) (loopScope entry cursor) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  apply BodyPath.letMut (ExprPath.var endRead)
  apply BodyPath.annotatedLoop (invariant_path h hf)
  exact increasing_loop_history (loopScope entry) history
    (fun i lo hi => condition_path h (by omega))
    (fun i lo hi => invariant_path h (by omega))
    (fun i lo hi => rank_path h (by omega))
    (fun i lo hi => increment_path h (by omega)) hc (by have hi:=h.bounds.2;change limit<2^64;omega) stop
    (after_path h hc (context_read_of_machine_read endRead))

#print axioms cursor_path
#print axioms loop_index
#print axioms limit_read
#print axioms less_path
#print axioms condition_path
#print axioms invariant_path
#print axioms rank_path
#print axioms increment_path
#print axioms after_path
#print axioms suffix_path
end S6.Pilot.VendorScope
