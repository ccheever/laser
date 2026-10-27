import S6.Helpers.NumberNonzeroSource

-- @ref LLP 0002.003.001#8-the-s6-pilot — a numeric IR value witness constructs complete source execution at any admitted Scope.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish : Nat}

def initialContext (ctx : Surface.Context) (begin : Nat) : Surface.Context :=
  (((((ctx.set "integer_digits" (signedVal 0)).set "zeros" (signedVal 0)).set "significant" (Val.nat .size 0)).set "fraction" (.bool false)).set
    "comparison" (signedVal 0)).set "pos" (Val.nat .size begin)

theorem initial_bindings : MantissaBindings (initialContext ctx begin) (numberInitial begin) := by
  constructor <;> simp [initialContext,numberInitial,Val.nat,signedVal,read_set_boolean]

theorem initial_data (h : SourceData a ir ctx begin finish) : SourceData a ir (initialContext ctx begin) begin finish := by
  apply h.same_heap
  all_goals first | rfl | simp [initialContext]

theorem initial_completion (h : SourceData a ir ctx begin finish)
    (tail : TemplateCompletion (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram ss (initialContext ctx begin) flow final) :
    TemplateCompletion (writes := []) (loans := loans) fullLayouts fullProgram (mantissaInitial ++ ss) ctx flow final := by
  simp only [mantissaInitial,List.append_eq,List.cons_append,List.nil_append]
  apply TemplateCompletion.bindingGrow (pure_signed_num (loans := loans) (ls := fullLayouts) (p := fullProgram) 0 (by decide))
  apply TemplateCompletion.bindingGrow (pure_signed_num (loans := loans) (ls := fullLayouts) (p := fullProgram) 0 (by decide))
  apply TemplateCompletion.bindingGrow (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by decide))
  apply TemplateCompletion.letMutGrow (show PureValue (loans := loans) fullLayouts fullProgram _ (.boolean false) (.bool false) from fun _ => ExprPath.boolean)
  apply TemplateCompletion.bindingGrow (pure_signed_num (loans := loans) (ls := fullLayouts) (p := fullProgram) 0 (by decide))
  apply TemplateCompletion.letMutGrow (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) (by simpa using h.first))
  simpa only [initialContext,mantissaWrites,Int.natCast_zero] using tail

theorem after_mantissa_source (shape : NumberShape a ir.state.mem begin finish marker expStart)
    (h : SourceData a ir ctx begin finish) (reads : MantissaBindings ctx s) (bound : s.Bounded begin marker) (spos : s.pos=marker)
    (outcome : (s.significant=0 ∧ result=false) ∨ ∃ exponent,
      s.significant≠0 ∧ ExponentTrace a ir.state.mem finish (expStart,0) (finish,exponent) ∧ exponent≤655359 ∧
      result=numberAnswer s (if numberNegative a ir.state.mem (marker+1) then -(exponent : Int) else exponent)) :
    ∃ final, final.heap=ctx.heap ∧ TemplateCompletion (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram afterMantissa ctx (.returned (.bool result)) final := by
  have hn : a.n≤16777214 := h.source.1.1.1
  have hf:=h.bounds.2
  have sigBound := bound.2.2.2.2.1
  have hm:=shape.marker_lt
  have test := pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) (y := 0) reads.significant
    (by change s.significant<2^64;omega) (by decide) (by decide)
  rcases outcome with ⟨zero,rfl⟩ | ⟨exponent,nonzero,history,eb,rfl⟩
  · refine ⟨ctx,rfl,?_⟩
    apply TemplateCompletion.branch test
    simp only [zero,beq_self_eq_true,ite_true,List.append_eq,List.cons_append,List.nil_append]
    exact TemplateCompletion.of_replay (TemplateReplay.earlyReturn (loans := loans) (writes := mantissaWrites) (fun _ => ExprPath.boolean))
  · obtain ⟨final,heap,complete⟩ := nonzero_source_path (loans := loans) shape h reads bound spos history eb
    refine ⟨final,heap,?_⟩
    apply TemplateCompletion.branch test
    simpa only [show (s.significant==0)=false from beq_eq_false_iff_ne.mpr nonzero,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append,nonzeroTail] using complete

theorem meaning_source_path (h : SourceData a ir entry.context begin finish) [ClearLoans entry.loans]
    (meaning : Meaning a ir.state.mem begin finish result) :
    ∃ final, BodyPath fullLayouts fullProgram numberOverflows.body entry (.returned (.bool result)) final ∧ final.context.heap=entry.context.heap := by
  obtain ⟨marker,expStart,s,shape,history,spos,bound,outcome⟩ := meaning
  let prepared := initialContext entry.context begin
  have preparedData : SourceData a ir prepared begin finish := initial_data h
  have preparedReads : MantissaBindings prepared (numberInitial begin) := initial_bindings
  have preparedBound : (numberInitial begin).Bounded begin marker := by
    have b:=shape.begin_lt
    simp only [numberInitial,Mantissa.Bounded]
    omega
  obtain ⟨last,data,reads,_,heap,trace⟩ := mantissa_history_replay (loans := entry.loans) shape history preparedData preparedReads preparedBound
  obtain ⟨final,finalHeap,complete⟩ := after_mantissa_source (loans := entry.loans) shape data reads bound spos outcome
  have stop : PureValue (loans := entry.loans) fullLayouts fullProgram last mantissaCondition (.bool false) :=
    (mantissa_condition_path (loans := entry.loans) data reads bound shape).trans (by simp [spos])
  have loop := TemplateReplay.annotatedLoop (loans := entry.loans) (writes := mantissaWrites)
    (source_invariant (loans := entry.loans) preparedData (pos := begin) preparedReads.pos (by have lo:=shape.begin_lt;have hi:=shape.marker_lt;omega))
    (trace.stop stop (TemplateReplay.nil (loans := entry.loans) (writes := mantissaWrites)))
  have all := initial_completion (loans := entry.loans) h (loop.prepend_completion complete)
  obtain ⟨readonly,_,path⟩ := all entry.readonly (by intro n hn;cases hn)
  refine ⟨⟨final,entry.loans,readonly⟩,?_,finalHeap.trans heap⟩
  simpa only [number_source_parts,List.append_assoc,numericInvariant] using path

#print axioms initial_bindings
#print axioms initial_data
#print axioms initial_completion
#print axioms after_mantissa_source
#print axioms meaning_source_path
end S6.Pilot.NumberJoint
