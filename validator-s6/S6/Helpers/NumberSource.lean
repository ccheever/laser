import S6.Helpers.NumberSigned
import S6.Helpers.Tables
import S6.Helpers.Trimmed

-- @ref LLP 0002.003.001#8-the-s6-pilot — numeric source reads retain the actual local permissions and entire shared heap.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
open ScopeTemplate (LoanFree)
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def sourceNames : List String := ["b","begin","end","integer_digits","zeros","significant","fraction","comparison","pos","d","t","exponent","negative","order"]
class ClearLoans (loans : List String) : Prop where
  clear : ∀ name ∈ sourceNames, loans.contains name = false
instance {loans : List String} [ClearLoans loans] : LoanFree loans "b" :=
  ⟨ClearLoans.clear "b" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "begin" :=
  ⟨ClearLoans.clear "begin" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "end" :=
  ⟨ClearLoans.clear "end" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "integer_digits" :=
  ⟨ClearLoans.clear "integer_digits" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "zeros" :=
  ⟨ClearLoans.clear "zeros" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "significant" :=
  ⟨ClearLoans.clear "significant" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "fraction" :=
  ⟨ClearLoans.clear "fraction" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "comparison" :=
  ⟨ClearLoans.clear "comparison" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "pos" :=
  ⟨ClearLoans.clear "pos" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "d" :=
  ⟨ClearLoans.clear "d" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "t" :=
  ⟨ClearLoans.clear "t" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "exponent" :=
  ⟨ClearLoans.clear "exponent" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "negative" :=
  ⟨ClearLoans.clear "negative" (by simp [sourceNames])⟩
instance {loans : List String} [ClearLoans loans] : LoanFree loans "order" :=
  ⟨ClearLoans.clear "order" (by simp [sourceNames])⟩

def mantissaWrites : List String := ["pos","comparison","fraction","significant","zeros","integer_digits"]
def exponentWrites : List String := "exponent" :: mantissaWrites

structure SourceData (a : EntryInput) (ir : Config) (ctx : Surface.Context) (begin finish : Nat) : Prop where
  source : Source a ir
  first : ctx.read "begin" = .ok (Val.nat .size begin)
  last : ctx.read "end" = .ok (Val.nat .size finish)
  buffer : ctx.read "b" = .ok (.buffer (sourceBuffer a))
  memory : ctx.heap.mem = ir.state.mem
  initialized : ctx.heap.initialized = ir.state.initialized
  bounds : begin ≤ finish ∧ finish ≤ a.n

structure MantissaBindings (ctx : Surface.Context) (s : Mantissa) : Prop where
  pos : ctx.read "pos" = .ok (Val.nat .size s.pos)
  digits : ctx.read "integer_digits" = .ok (signedVal s.integerDigits)
  zeros : ctx.read "zeros" = .ok (signedVal s.zeros)
  significant : ctx.read "significant" = .ok (Val.nat .size s.significant)
  fraction : ctx.read "fraction" = .ok (.bool s.fraction)
  comparison : ctx.read "comparison" = .ok (signedVal s.comparison)

variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish : Nat}
variable {loans : List String} [ClearLoans loans]

theorem SourceData.set_aux (h : SourceData a ir ctx begin finish) (name : String) (value : Val)
    (fresh : name ∈ sourceNames) (notBuffer : name ≠ "b") (notBegin : name ≠ "begin") (notEnd : name ≠ "end") :
    SourceData a ir (ctx.set name value) begin finish := by
  exact ⟨h.source,(read_set_other _ _ _ _ notBegin.symm).trans h.first,
    (read_set_other _ _ _ _ notEnd.symm).trans h.last,(read_set_other _ _ _ _ notBuffer.symm).trans h.buffer,
    h.memory,h.initialized,h.bounds⟩

theorem SourceData.same_heap (h : SourceData a ir ctx begin finish) (first : other.read "begin" = ctx.read "begin")
    (last : other.read "end" = ctx.read "end") (buffer : other.read "b" = ctx.read "b") (heap : other.heap = ctx.heap) :
    SourceData a ir other begin finish :=
  ⟨h.source,first.trans h.first,last.trans h.last,buffer.trans h.buffer,
    (congrArg (·.mem) heap).trans h.memory,(congrArg (·.initialized) heap).trans h.initialized,h.bounds⟩

theorem source_index (h : SourceData a ir ctx begin finish) (index : Nat) (bound : index < a.n+64)
    (integer : PureValue (loans := loans) fullLayouts fullProgram ctx expr (Val.nat .size index)) :
    PureValue (loans := loans) fullLayouts fullProgram ctx (.index "b" expr) (Val.nat .u8 (byteAt a ir.state.mem index)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  intro readonly
  apply ExprPath.byteIndex (integer readonly) (nat_value .size index (by change index<2^64;omega))
  have buf : ctx.buffer "b" = .ok (sourceBuffer a) := by
    simp [Surface.Context.buffer,h.buffer,Bind.bind,Except.bind,Pure.pure,Except.pure]
  simpa only [h.memory] using full_source_read_field a ctx index buf bound (source_nowrap h.source)
    (by rw [h.initialized];exact source_initialized h.source _ bound)

theorem source_invariant (h : SourceData a ir ctx begin finish)
    (posRead : ctx.read "pos" = .ok (Val.nat .size pos)) (hi : pos ≤ finish) :
    PureClauses (loans := loans) fullLayouts fullProgram ctx [.binary .andThen (.binary .le (.var "pos") (.var "end"))
      (.binary .le (.var "end") (.len "b"))] := by
  intro clause member
  have same : clause = .binary .andThen (.binary .le (.var "pos") (.var "end")) (.binary .le (.var "end") (.len "b")) := by simpa using member
  subst clause
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have hf := h.bounds.2
  have buffer : PureValue (loans := loans) fullLayouts fullProgram ctx (.len "b") (Val.nat .size (a.n+64)) := by
    intro readonly
    apply ExprPath.len (descriptor := sourceBuffer a) _ (by change a.n+64≤9007199254740991;omega)
    simpa only [machineRead,LoanFree.clear (loans := loans) (name := "b"),Bool.false_eq_true,↓reduceIte] using h.buffer
  apply pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram) (a := true) (b := true)
  · exact (pure_nat_le (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) posRead) (PureValue.var (loans := loans) h.last)
      (by change pos<2^64;omega) (by change finish<2^64;omega)).trans (by simp [hi])
  · exact (pure_nat_le (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) h.last) buffer
      (by change finish<2^64;omega) (by change a.n+64<2^64;omega)).trans (by simp [show finish≤a.n+64 by omega])

theorem source_rank (h : SourceData a ir ctx begin finish)
    (posRead : ctx.read "pos" = .ok (Val.nat .size pos)) (hi : pos ≤ finish) :
    PureValue (loans := loans) fullLayouts fullProgram ctx (.binary .sub (.var "end") (.var "pos")) (Val.nat .size (finish-pos)) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have hf := h.bounds.2
  exact pure_nat_sub (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) h.last) (PureValue.var (loans := loans) posRead)
    (by change finish<2^64;omega) (by change pos<2^64;omega) hi

theorem threshold_call (value : PureValue (loans := loans) fullLayouts fullProgram ctx expr (Val.nat .size index)) (small : index < 2^64) :
    PureValue (loans := loans) fullLayouts fullProgram ctx (.call "threshold_digit" [expr]) (Val.nat .u8 (thresholdValue index)) := by
  have body (s : Scope) (read : machineRead s.context s.loans "i" = .ok (Val.nat .size index)) :
      BodyPath fullLayouts fullProgram thresholdDigit.body s (.returned (Val.nat .u8 (thresholdValue index))) s := by
    rw [threshold_table]
    apply BodyPath.result
    apply match_nat_path (ExprPath.var read) (nat_value .size index small) (numbered_lookup _ (Nat.zero_le _))
    simp only [Nat.sub_zero,threshold_table_value]
    apply ExprPath.num
    rw [thresholdValue_digit]
    have bound := poolDigit_bound index
    change 48+(poolDigit index).toNat≤255
    omega
  intro readonly
  exact ExprPath.callScalar (fn := thresholdDigit) (by rfl) rfl (value readonly) (body _ (by rfl)) rfl

#print axioms SourceData.set_aux
#print axioms SourceData.same_heap
#print axioms source_index
#print axioms source_invariant
#print axioms source_rank
#print axioms threshold_call
end S6.Pilot.NumberJoint
