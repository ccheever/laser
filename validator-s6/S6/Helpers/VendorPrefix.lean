import S6.Helpers.VendorSource

-- @ref LLP 0002.003.001#8-the-s6-pilot — the three written prefix assignments and rejecting return are replayed exactly.
namespace S6.Pilot.VendorScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Scanners Hoare Hoare.Symbolic
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {start limit : Nat}
variable {loans : List String} [ClearLoans loans]

@[simp] theorem set_overwrite (ctx : Surface.Context) (name : String) (first last : Val) :
    (ctx.set name first).set name last = ctx.set name last := by
  simp [Surface.Context.set,List.filter_filter]

def prefixFirst (a : EntryInput) (m : Mem) (ctx : Surface.Context) (start limit : Nat) : Surface.Context :=
  if vendorWeb a m start limit then ctx.set "prefix" (Val.nat .size 8) else ctx.set "prefix" (Val.nat .size 0)
def prefixSecond (a : EntryInput) (m : Mem) (ctx : Surface.Context) (start limit : Nat) : Surface.Context :=
  if vendorApple a m start limit then (prefixFirst a m ctx start limit).set "prefix" (Val.nat .size 7) else prefixFirst a m ctx start limit

def prefixStatements : List Surface.Stmt := [
  .binding true "prefix" (some (.int .size)) (.num .size 0),
  .branch webExpr [.set (.local "prefix") (.num .size 8)] [],
  .branch appleExpr [.set (.local "prefix") (.num .size 7)] [],
  .branch exactExpr [.set (.local "prefix") (.num .size 7)] []]

theorem branch_set (test : PureValue (loans := loans) fullLayouts fullProgram ctx expr (.bool flag))
    (n : Nat) (small : n ≤ IntTy.size.max) :
    TemplateReplay (writes := ["prefix"]) (loans := loans) fullLayouts fullProgram
      [.branch expr [.set (.local "prefix") (.num .size n)] []] ctx .normal
      (if flag then ctx.set "prefix" (Val.nat .size n) else ctx) := by
  apply TemplateReplay.branch test
  cases flag
  · exact TemplateReplay.nil (writes := ["prefix"]) (loans := loans)
  · exact TemplateReplay.setLocal (PureValue.num small) (TemplateReplay.nil (writes := ["prefix"]) (loans := loans))

theorem prefix_path (h : Data a ir ctx start limit) :
    TemplateReplay (writes := []) (loans := loans) fullLayouts fullProgram prefixStatements ctx .normal
      (ctx.set "prefix" (Val.nat .size (vendorPrefix a ir.state.mem start limit))) := by
  have first := branch_set (loans := loans) (prefix_tests (loans := loans) (h.set_aux "prefix" (Val.nat .size 0) (by simp))).1 8 (by decide)
  have firstData : Data a ir (prefixFirst a ir.state.mem ctx start limit) start limit := by
    unfold prefixFirst
    split <;> exact h.set_aux _ _ (by simp)
  have second := branch_set (loans := loans) (prefix_tests (loans := loans) firstData).2.1 7 (by decide)
  have secondData : Data a ir (prefixSecond a ir.state.mem ctx start limit) start limit := by
    unfold prefixSecond
    split
    · exact firstData.set_aux _ _ (by simp)
    · exact firstData
  have third := branch_set (loans := loans) (prefix_tests (loans := loans) secondData).2.2 7 (by decide)
  have firstSame : (if vendorWeb a ir.state.mem start limit then (ctx.set "prefix" (Val.nat .size 0)).set "prefix" (Val.nat .size 8)
      else ctx.set "prefix" (Val.nat .size 0)) = prefixFirst a ir.state.mem ctx start limit := by
    simp [prefixFirst]
  rw [firstSame] at first
  have combined := first.append (second.append third)
  have finalSame : (if vendorExact a ir.state.mem start limit then (prefixSecond a ir.state.mem ctx start limit).set "prefix" (Val.nat .size 7)
      else prefixSecond a ir.state.mem ctx start limit) = ctx.set "prefix" (Val.nat .size (vendorPrefix a ir.state.mem start limit)) := by
    by_cases ex : vendorExact a ir.state.mem start limit = true <;>
      by_cases ap : vendorApple a ir.state.mem start limit = true <;>
      by_cases we : vendorWeb a ir.state.mem start limit = true <;>
      simp only [prefixSecond,prefixFirst,vendorPrefix,ex,ap,we,Bool.false_eq_true,ite_true,ite_false,set_overwrite]
  rw [finalSame] at combined
  exact TemplateReplay.bindingGrow (PureValue.num (by decide)) combined

def rejectExpr : Surface.Expr := .binary .orElse (.binary .eq (.var "prefix") (.num .size 0))
  (.unary .not (.call "letter" [.call "at" [.var "b",.binary .add (.var "start") (.var "prefix")]]))

theorem rejection_path (h : Data a ir ctx start limit)
    (read : ctx.read "prefix" = .ok (Val.nat .size (vendorPrefix a ir.state.mem start limit))) :
    PureValue (loans := loans) fullLayouts fullProgram ctx rejectExpr (.bool (vendorRejected a ir.state.mem start limit)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have small := prefix_small (a := a) (mem := ir.state.mem) (start := start) (limit := limit)
  have prefixNum : vendorPrefix a ir.state.mem start limit < 2^64 := by omega
  have sum reservations : PureValue (loans := loans) fullLayouts fullProgram {ctx with reservations := reservations}
      (.binary .add (.var "start") (.var "prefix")) (Val.nat .size (start+vendorPrefix a ir.state.mem start limit)) :=
    pure_nat_add (ls := fullLayouts) (p := fullProgram) (PureValue.var (read_reserve_scalar _ _ _ h.first))
      (PureValue.var (read_reserve_scalar _ _ _ read)) (by have lo:=h.bounds.1;have hi:=h.bounds.2;change start<2^64;omega)
      prefixNum (by have lo:=h.bounds.1;have hi:=h.bounds.2;change start+vendorPrefix a ir.state.mem start limit ≤9007199254740991;omega)
  have atCall : PureValue (loans := loans) fullLayouts fullProgram ctx
      (.call "at" [.var "b",.binary .add (.var "start") (.var "prefix")])
      (Val.nat .u8 (byteAt a ir.state.mem (start+vendorPrefix a ir.state.mem start limit))) := by
    intro readonly
    have path := at_scope_call ⟨ctx,loans,readonly⟩ a ir (start+vendorPrefix a ir.state.mem start limit)
      h.source h.memory.symm h.initialized.symm (by simpa only [machineRead,ScopeTemplate.LoanFree.clear (loans := loans) (name := "b"),Bool.false_eq_true,↓reduceIte] using h.buffer) (sum _ readonly)
      (by have lo:=h.bounds.1;have hi:=h.bounds.2;omega)
    simpa only [show start+vendorPrefix a ir.state.mem start limit < a.n+64 by have lo:=h.bounds.1;have hi:=h.bounds.2;omega,ite_true] using path
  unfold rejectExpr vendorRejected
  apply pure_orElse (loans := loans) (ls := fullLayouts) (p := fullProgram)
    (pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) (y := 0) read prefixNum (by decide) (by decide))
  intro readonly
  exact ExprPath.unary (op := .unary .not) (letter_call_path (p := fullProgram) (by rfl) (ir.state.mem _).isLt (atCall readonly)) rfl (by intro stack; rfl)

#print axioms set_overwrite
#print axioms branch_set
#print axioms prefix_path
#print axioms rejection_path
end S6.Pilot.VendorScope
