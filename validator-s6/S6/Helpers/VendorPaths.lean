import S6.Helpers.VendorSuffix

-- @ref LLP 0002.003.001#8-the-s6-pilot — the complete vendor source body follows the prefix, callee, whitespace and lookahead witnesses.
namespace S6.Pilot.VendorScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Scanners Hoare Hoare.Symbolic
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {entry : Scope} {start limit finish cursor : Nat}
variable [ClearLoans entry.loans]

def sourceRest : List Surface.Stmt := [.branch rejectExpr [.earlyReturn (.var "start")] [],
  .binding false "end" none (.call "ident_end" [.var "b",.binary .add (.var "start") (.var "prefix"),.var "limit"])] ++ suffix

theorem source_body : vendorEnd.body = prefixStatements ++ sourceRest := by rfl

theorem rejected_path (h : Data a ir entry.context start limit) (rejected : vendorRejected a ir.state.mem start limit = true) :
    ∃ final, BodyPath fullLayouts fullProgram vendorEnd.body entry (.returned (Val.nat .size start)) final ∧
      final.context.heap = entry.context.heap := by
  let ctx := entry.context.set "prefix" (Val.nat .size (vendorPrefix a ir.state.mem start limit))
  have data := h.set_aux "prefix" (Val.nat .size (vendorPrefix a ir.state.mem start limit)) (by simp)
  obtain ⟨readonly,_,run⟩ := prefix_path (loans := entry.loans) h entry.readonly (by intro n hn; cases hn) sourceRest
  let middle : Scope := ⟨ctx,entry.loans,readonly⟩
  have rejection := rejection_path (loans := entry.loans) data (read_set_scalar _ _ _ _)
  have tail : BodyPath fullLayouts fullProgram sourceRest middle (.returned (Val.nat .size start)) middle := by
    apply BodyPath.branch (by simpa only [rejected] using rejection readonly)
    apply BodyPath.earlyReturn (ExprPath.var _)
    simp only [middle,ctx,machineRead,ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "start"),Bool.false_eq_true,↓reduceIte]
    exact (read_set_other _ _ _ _ (by decide)).trans h.first
  exact ⟨middle,by rw [source_body]; exact run _ _ tail,rfl⟩

theorem accepted_path (h : Data a ir entry.context start limit) (rejected : vendorRejected a ir.state.mem start limit = false)
    (gap : start+vendorPrefix a ir.state.mem start limit ≤ limit) (hf : finish ≤ limit) (hc : cursor ≤ limit)
    (identHistory : Prefix (fun i => identAdmit a ir.state.mem i limit) (start+vendorPrefix a ir.state.mem start limit) finish)
    (identStop : identAdmit a ir.state.mem finish limit = false)
    (spaceHistory : Prefix (fun i => vendorAdmit a ir.state.mem i limit) finish cursor)
    (spaceStop : vendorAdmit a ir.state.mem cursor limit = false) :
    ∃ final, BodyPath fullLayouts fullProgram vendorEnd.body entry
      (.returned (Val.nat .size (vendorResult a ir.state.mem start limit finish cursor))) final ∧ final.context.heap = entry.context.heap := by
  let ctx := entry.context.set "prefix" (Val.nat .size (vendorPrefix a ir.state.mem start limit))
  have data := h.set_aux "prefix" (Val.nat .size (vendorPrefix a ir.state.mem start limit)) (by simp)
  obtain ⟨readonly,_,run⟩ := prefix_path (loans := entry.loans) h entry.readonly (by intro n hn; cases hn) sourceRest
  let middle : Scope := ⟨ctx,entry.loans,readonly⟩
  let endScope : Scope := ⟨ctx.set "end" (Val.nat .size finish),entry.loans,"end" :: readonly.filter (· != "end")⟩
  have endData : Data a ir endScope.context start limit := data.set_aux "end" (Val.nat .size finish) (by simp)
  let final := loopScope endScope cursor
  have tail : BodyPath fullLayouts fullProgram sourceRest middle
      (.returned (Val.nat .size (vendorResult a ir.state.mem start limit finish cursor))) final := by
    apply BodyPath.branch (by simpa only [rejected] using rejection_path (loans := entry.loans) data (read_set_scalar _ _ _ _) readonly)
    apply BodyPath.binding (ident_call (loans := entry.loans) data _ prefix_small (read_set_scalar _ _ _ _) gap hf identHistory identStop readonly)
    apply suffix_path endData hf hc
    · simp only [endScope,machineRead,ScopeTemplate.LoanFree.clear (loans := entry.loans) (name := "end"),Bool.false_eq_true,↓reduceIte]
      exact read_set_scalar _ _ _ _
    · exact spaceHistory
    · exact spaceStop
  exact ⟨final,by rw [source_body]; exact run _ _ tail,rfl⟩

#print axioms source_body
#print axioms rejected_path
#print axioms accepted_path
end S6.Pilot.VendorScope
