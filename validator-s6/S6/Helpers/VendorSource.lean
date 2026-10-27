import S6.Helpers.VendorModel

-- @ref LLP 0002.003.001#8-the-s6-pilot — source vendor expressions at the inherited Scope, including reserved-buffer calls.
namespace S6.Pilot.VendorScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Scanners Hoare Hoare.Symbolic
open ScopedReplay
open ScopeTemplate (LoanFree)
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def names : List String := ["b","start","limit","prefix","end","j"]
class ClearLoans (loans : List String) : Prop where
  clear : ∀ name ∈ names, loans.contains name = false
instance {loans : List String} [ClearLoans loans] : LoanFree loans "b" :=
  ⟨ClearLoans.clear "b" (by simp [names])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "start" :=
  ⟨ClearLoans.clear "start" (by simp [names])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "limit" :=
  ⟨ClearLoans.clear "limit" (by simp [names])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "prefix" :=
  ⟨ClearLoans.clear "prefix" (by simp [names])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "end" :=
  ⟨ClearLoans.clear "end" (by simp [names])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "j" :=
  ⟨ClearLoans.clear "j" (by simp [names])⟩

structure Data (a : EntryInput) (ir : Config) (ctx : Surface.Context) (start limit : Nat) : Prop where
  source : Source a ir
  first : ctx.read "start" = .ok (Val.nat .size start)
  last : ctx.read "limit" = .ok (Val.nat .size limit)
  buffer : ctx.read "b" = .ok (.buffer (sourceBuffer a))
  memory : ctx.heap.mem = ir.state.mem
  initialized : ctx.heap.initialized = ir.state.initialized
  bounds : start ≤ limit ∧ limit ≤ a.n

variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {start limit : Nat}
variable {loans : List String} [ClearLoans loans]

theorem Data.set_aux (h : Data a ir ctx start limit) (name : String) (value : Val) (fresh : name ∈ ["prefix","end","j"]) :
    Data a ir (ctx.set name value) start limit := by
  have distinct (key : String) (member : key ∈ ["start","limit","b"]) : key ≠ name := by
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at fresh member
    rcases fresh with rfl | rfl | rfl <;> rcases member with rfl | rfl | rfl <;> decide
  exact ⟨h.source,(read_set_other _ _ _ _ (distinct _ (by simp))).trans h.first,
    (read_set_other _ _ _ _ (distinct _ (by simp))).trans h.last,
    (read_set_other _ _ _ _ (distinct _ (by simp))).trans h.buffer,h.memory,h.initialized,h.bounds⟩

def webExpr : Surface.Expr := (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .lt (.binary .add (.var "start") (.num .size 8)) (.var "limit")) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 0))) (.num .u8 45))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 1))) (.num .u8 119))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8 101))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 3))) (.num .u8 98))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 4))) (.num .u8 107))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 5))) (.num .u8 105))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 6))) (.num .u8 116))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 7))) (.num .u8 45)))

def appleExpr : Surface.Expr := (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .lt (.binary .add (.var "start") (.num .size 7)) (.var "limit")) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 0))) (.num .u8 45))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 1))) (.num .u8 97))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8 112))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 3))) (.num .u8 112))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 4))) (.num .u8 108))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 5))) (.num .u8 101))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 6))) (.num .u8 45)))

def exactExpr : Surface.Expr := (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .lt (.binary .add (.var "start") (.num .size 7)) (.var "limit")) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 0))) (.num .u8 45))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 1))) (.num .u8 101))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8 120))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 3))) (.num .u8 97))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 4))) (.num .u8 99))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 5))) (.num .u8 116))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 6))) (.num .u8 45)))

theorem size_sum (h : Data a ir ctx start limit) (off : Nat) (small : off ≤ 9) (reservations : List (String × Bool)) :
    PureValue (loans := loans) fullLayouts fullProgram {ctx with reservations := reservations}
      (.binary .add (.var "start") (.num .size off)) (Val.nat .size (start+off)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have first : {ctx with reservations := reservations}.read "start" = .ok (Val.nat .size start) :=
    read_reserve_scalar _ _ _ h.first
  exact pure_nat_add (ls := fullLayouts) (p := fullProgram) (PureValue.var first)
    (PureValue.num (by change off ≤ 9007199254740991; omega))
    (by have lo := h.bounds.1; have hi := h.bounds.2; change start < 2^64; omega) (by change off < 2^64; omega)
    (by have lo := h.bounds.1; have hi := h.bounds.2; change start+off ≤ 9007199254740991; omega)

theorem index_path (h : Data a ir ctx start limit) (off : Nat) (small : off ≤ 9) :
    PureValue (loans := loans) fullLayouts fullProgram ctx (.index "b" (.binary .add (.var "start") (.num .size off)))
      (Val.nat .u8 (byteAt a ir.state.mem (start+off))) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have bound : start+off < a.n+64 := by have lo:=h.bounds.1; have hi:=h.bounds.2; omega
  intro readonly
  apply ExprPath.byteIndex (size_sum (loans := loans) h off small ctx.reservations readonly)
    (nat_value .size _ (by change start+off < 2^64; omega))
  simpa only [h.memory] using full_source_read_field a ctx (start+off)
    (by simp [Surface.Context.buffer,h.buffer,Bind.bind,Except.bind,Pure.pure,Except.pure])
    bound (source_nowrap h.source) (by rw [h.initialized]; exact source_initialized h.source _ bound)

theorem prefix_tests (h : Data a ir ctx start limit) :
    PureValue (loans := loans) fullLayouts fullProgram ctx webExpr (.bool (vendorWeb a ir.state.mem start limit)) ∧
    PureValue (loans := loans) fullLayouts fullProgram ctx appleExpr (.bool (vendorApple a ir.state.mem start limit)) ∧
    PureValue (loans := loans) fullLayouts fullProgram ctx exactExpr (.bool (vendorExact a ir.state.mem start limit)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have gap (n : Nat) (small : n ≤ 8) : PureValue (loans := loans) fullLayouts fullProgram ctx
      (.binary .lt (.binary .add (.var "start") (.num .size n)) (.var "limit")) (.bool (start+n < limit)) :=
    pure_nat_lt (ls := fullLayouts) (p := fullProgram) (size_sum (loans := loans) h n (by omega) _)
      (PureValue.var h.last) (by have lo:=h.bounds.1;have hi:=h.bounds.2;change start+n < 2^64;omega) (by have hi:=h.bounds.2;change limit < 2^64;omega)
  have byteEq (off value : Nat) (ho : off ≤ 7) (hv : value ≤ 255) : PureValue (loans := loans) fullLayouts fullProgram ctx
      (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size off))) (.num .u8 value))
      (.bool (byteAt a ir.state.mem (start+off) == value)) :=
    pure_nat_eq (ls := fullLayouts) (p := fullProgram) (index_path (loans := loans) h off (by omega))
      (PureValue.num hv) (ir.state.mem _).isLt (by change value < 256; omega)
  constructor
  · unfold webExpr
    unfold vendorWeb
    repeat' first | apply pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram) | solve | exact gap _ (by decide) | solve | exact byteEq _ _ (by decide) (by decide)
  constructor
  · unfold appleExpr
    unfold vendorApple
    repeat' first | apply pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram) | solve | exact gap _ (by decide) | solve | exact byteEq _ _ (by decide) (by decide)
  · unfold exactExpr
    unfold vendorExact
    repeat' first | apply pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram) | solve | exact gap _ (by decide) | solve | exact byteEq _ _ (by decide) (by decide)

theorem prefix_small : vendorPrefix a mem start limit ≤ 8 := by
  unfold vendorPrefix; split <;> first | omega | skip
  split <;> first | omega | skip
  split <;> omega

#print axioms Data.set_aux
#print axioms size_sum
#print axioms index_path
#print axioms prefix_tests
#print axioms prefix_small
end S6.Pilot.VendorScope
