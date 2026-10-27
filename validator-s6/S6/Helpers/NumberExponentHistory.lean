import S6.Helpers.NumberExponentSource

-- @ref LLP 0002.003.001#8-the-s6-pilot — exponent histories replay every source invariant and decreasing rank.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish marker expStart : Nat} {s : Mantissa}

theorem exponent_condition_path (h : SourceData a ir ctx begin finish)
    (read : ctx.read "pos" = .ok (Val.nat .size pos)) (bound : pos≤finish) :
    PureValue (loans := loans) fullLayouts fullProgram ctx exponentCondition (.bool (pos<finish)) := by
  have hn : a.n≤16777214 := h.source.1.1.1
  have hf:=h.bounds.2
  exact pure_nat_lt (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) read)
    (PureValue.var (loans := loans) h.last) (by change pos<2^64;omega) (by change finish<2^64;omega)

theorem exponent_history_replay (shape : NumberShape a ir.state.mem begin finish marker expStart)
    (history : ExponentTrace a ir.state.mem finish initial result) (h : SourceData a ir ctx begin finish)
    (bindings : ExponentBindings ctx s negative initial.1 initial.2) (posLo : expStart≤initial.1) (posHi : initial.1≤finish)
    (expBound : initial.2≤655359) :
    ∃ final, SourceData a ir final begin finish ∧ ExponentBindings final s negative result.1 result.2 ∧
      expStart≤result.1 ∧ result.1≤finish ∧ result.2≤655359 ∧ final.heap=ctx.heap ∧
      LoopHistory loans exponentWrites fullLayouts fullProgram exponentCondition numericInvariant numericRank exponentBody
        ctx (finish-initial.1) final (finish-result.1) := by
  induction history with
  | refl => exact ⟨ctx,h,bindings,posLo,posHi,expBound,rfl,.refl⟩
  | @snoc current prior more ih =>
    obtain ⟨middle,data,reads,lo,hi,bound,heap,trace⟩ := ih
    have digit := shape.exponent current.1 lo more
    have decimal := decimal_digit_bounds digit
    let next := exponentStepContext a ir.state.mem middle current.1 current.2
    have nextData := exponent_step_data data (pos := current.1) (exponent := current.2)
    have nextReads := exponent_step_bindings (a := a) (mem := ir.state.mem) reads
    have nextBound := exponent_step_bound current.2 bound (byteAt a ir.state.mem current.1) decimal.1 decimal.2
    have hn : a.n≤16777214 := h.source.1.1.1
    have hf:=h.bounds.2
    refine ⟨next,nextData,nextReads,by dsimp;omega,by dsimp;omega,nextBound,exponent_step_heap.trans heap,?_⟩
    apply LoopHistory.snoc trace
      ((exponent_condition_path (loans := loans) data reads.counters.pos hi).trans (by simp [more]))
      (source_rank (loans := loans) data reads.counters.pos hi) (by omega)
      (exponent_step_path (loans := loans) data reads more bound digit) (Or.inl rfl)
      (source_invariant (loans := loans) nextData nextReads.counters.pos (by dsimp;omega))
    dsimp
    omega

def exponentSignContext (ctx : Surface.Context) (negative : Bool) (exponent : Nat) : Surface.Context :=
  if negative then ctx.set "exponent" (signedVal (-(exponent : Int))) else ctx

structure SignedBindings (ctx : Surface.Context) (s : Mantissa) (negative : Bool) (finish : Nat) (exponent : Int) : Prop where
  counters : MantissaBindings ctx {s with pos := finish}
  exponent : ctx.read "exponent" = .ok (signedVal exponent)
  negative : ctx.read "negative" = .ok (.bool negative)

theorem exponent_sign_path (reads : ExponentBindings ctx s negative finish exponent) (bound : exponent≤655359) :
    TemplateReplay (writes := exponentWrites) (loans := loans) fullLayouts fullProgram exponentSign ctx .normal (exponentSignContext ctx negative exponent) := by
  apply TemplateReplay.branch (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) reads.negative)
  cases negative
  · exact TemplateReplay.nil (writes := exponentWrites) (loans := loans)
  · apply TemplateReplay.setLocal (pure_signed_neg (loans := loans) (ls := fullLayouts) (p := fullProgram)
      (PureValue.var (loans := loans) reads.exponent) (by constructor <;> omega) (by constructor <;> omega))
      (TemplateReplay.nil (writes := exponentWrites) (loans := loans)) (by decide)

theorem exponent_sign_bindings (reads : ExponentBindings ctx s negative finish exponent) :
    SignedBindings (exponentSignContext ctx negative exponent) s negative finish
      (if negative then -(exponent : Int) else exponent) := by
  cases negative
  · exact ⟨reads.counters,reads.exponent,reads.negative⟩
  · constructor
    · constructor <;> simp [exponentSignContext,reads.counters.pos,reads.counters.digits,reads.counters.zeros,
        reads.counters.significant,reads.counters.fraction,reads.counters.comparison]
    · simp [exponentSignContext,signedVal]
    · simp [exponentSignContext,reads.negative]

theorem exponent_sign_data (h : SourceData a ir ctx begin finish) :
    SourceData a ir (exponentSignContext ctx negative exponent) begin finish := by
  apply h.same_heap
  all_goals cases negative <;> first | rfl | simp [exponentSignContext]

#print axioms exponent_condition_path
#print axioms exponent_history_replay
#print axioms exponent_sign_path
#print axioms exponent_sign_bindings
#print axioms exponent_sign_data
end S6.Pilot.NumberJoint
