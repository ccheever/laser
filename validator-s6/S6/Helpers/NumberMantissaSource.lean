import S6.Helpers.NumberMantissaTail

-- @ref LLP 0002.003.001#8-the-s6-pilot — one source mantissa iteration has the same counters as the checked IR iteration.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish marker : Nat} {s : Mantissa}

def mantissaStepContext (a : EntryInput) (mem : Mem) (ctx : Surface.Context) (s : Mantissa) : Surface.Context :=
  let d := byteAt a mem s.pos
  let cc := (ctx.set "d" (Val.nat .u8 d)).set "pos" (Val.nat .size (s.pos+1))
  if d=46 then cc.set "fraction" (.bool true)
  else zerosContext (integerContext cc s.integerDigits s.fraction) s.zeros s.significant s.comparison d

def mantissaStepFlow (d significant : Nat) : Surface.Flow := if d=46 then .continueLoop else zerosFlow significant d

theorem mantissa_step_path (h : SourceData a ir ctx begin finish) (bindings : MantissaBindings ctx s)
    (bounded : s.Bounded begin marker) (hm : marker < finish) (more : s.pos < marker) :
    TemplateReplay (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram mantissaBody ctx
      (mantissaStepFlow (byteAt a ir.state.mem s.pos) s.significant) (mantissaStepContext a ir.state.mem ctx s) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨lo,hi,digits,zeros,significant,cmpLo,cmpHi⟩ := bounded
  have hf := h.bounds.2
  let d := byteAt a ir.state.mem s.pos
  have byteSmall : d < 256 := (ir.state.mem _).isLt
  have dPath := source_index (loans := loans) h s.pos (by omega)
    (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) bindings.pos)
  apply TemplateReplay.binding dPath
  apply TemplateReplay.add_local (loans := loans) (writes := mantissaWrites) (by simpa using bindings.pos)
    (by change s.pos<2^64;omega) (by decide) (by decide) (by change s.pos+1≤9007199254740991;omega) _ (by decide)
  have dRead : ((ctx.set "d" (Val.nat .u8 d)).set "pos" (Val.nat .size (s.pos+1))).read "d" = .ok (Val.nat .u8 d) := by simp [Val.nat]
  apply TemplateReplay.branch (pure_local_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) (y := 46) dRead byteSmall (by decide) (by decide))
  by_cases dot : d=46
  · have flag : (d==46)=true := by simp [dot]
    simp only [flag,ite_true,List.append_eq,List.cons_append,List.nil_append]
    apply TemplateReplay.setLocal (show PureValue (loans := loans) fullLayouts fullProgram _ (.boolean true) (.bool true) from fun _ => ExprPath.boolean) _ (by decide)
    simpa only [mantissaStepContext,← show d = byteAt a ir.state.mem s.pos from rfl,mantissaStepFlow,dot,ite_true] using
      (TemplateReplay.continueLoop (writes := mantissaWrites) (loans := loans) (layouts := fullLayouts) (p := fullProgram)
        (c := (((ctx.set "d" (Val.nat .u8 d)).set "pos" (Val.nat .size (s.pos+1))).set "fraction" (.bool true))) (ss := integerTail))
  · have flag : (d==46)=false := beq_eq_false_iff_ne.mpr dot
    simp only [flag,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
    simpa only [mantissaStepContext,← show d = byteAt a ir.state.mem s.pos from rfl,mantissaStepFlow,dot,ite_false] using
      integer_tail_path (loans := loans) dRead (by simpa using bindings.significant) (by simpa using bindings.comparison)
        (by simpa using bindings.zeros) (by simpa using bindings.digits) (by simpa using bindings.fraction)
        byteSmall (by omega) (by omega) (by omega) cmpLo cmpHi

theorem mantissa_step_heap : (mantissaStepContext a mem ctx s).heap = ctx.heap := by
  by_cases dot : byteAt a mem s.pos=46 <;> cases fraction : s.fraction <;>
    by_cases zero : s.significant=0 ∧ byteAt a mem s.pos=48 <;> by_cases cmp : s.comparison=0 <;>
    by_cases less : byteAt a mem s.pos<thresholdValue s.significant <;>
    by_cases greater : byteAt a mem s.pos>thresholdValue s.significant
  all_goals simp [mantissaStepContext,zerosContext,integerContext,comparisonContext,dot,fraction,zero,cmp,less,greater,Surface.Context.set]

theorem mantissa_step_data (h : SourceData a ir ctx begin finish) :
    SourceData a ir (mantissaStepContext a ir.state.mem ctx s) begin finish := by
  apply h.same_heap _ _ _ mantissa_step_heap
  all_goals
    by_cases dot : byteAt a ir.state.mem s.pos=46 <;> cases fraction : s.fraction <;>
      by_cases zero : s.significant=0 ∧ byteAt a ir.state.mem s.pos=48 <;> by_cases cmp : s.comparison=0 <;>
      by_cases less : byteAt a ir.state.mem s.pos<thresholdValue s.significant <;>
      by_cases greater : byteAt a ir.state.mem s.pos>thresholdValue s.significant
    all_goals simp [mantissaStepContext,zerosContext,integerContext,comparisonContext,dot,fraction,zero,cmp,less,greater]

theorem mantissa_step_bindings (bindings : MantissaBindings ctx s) :
    MantissaBindings (mantissaStepContext a mem ctx s)
      (mantissaStep s (byteAt a mem s.pos) (thresholdValue s.significant)) := by
  by_cases dot : byteAt a mem s.pos=46
  · constructor <;> simp [mantissaStepContext,mantissaStep,dot,Val.nat,signedVal,read_set_boolean,
      bindings.pos,bindings.digits,bindings.zeros,bindings.significant,bindings.fraction,bindings.comparison]
  · cases fraction : s.fraction <;> by_cases zero : s.significant=0 ∧ byteAt a mem s.pos=48 <;>
      by_cases cmp : s.comparison=0 <;> by_cases less : byteAt a mem s.pos<thresholdValue s.significant <;>
      by_cases greater : byteAt a mem s.pos>thresholdValue s.significant
    all_goals constructor <;> simp [mantissaStepContext,zerosContext,integerContext,comparisonContext,mantissaStep,
      dot,fraction,zero,cmp,less,greater,Val.nat,signedVal,read_set_boolean,
      bindings.pos,bindings.digits,bindings.zeros,bindings.significant,bindings.fraction,bindings.comparison]

theorem mantissa_step_back : mantissaStepFlow d significant = .normal ∨ mantissaStepFlow d significant = .continueLoop := by
  unfold mantissaStepFlow zerosFlow
  split
  · exact Or.inr rfl
  · split
    · exact Or.inr rfl
    · exact Or.inl rfl

#print axioms mantissa_step_path
#print axioms mantissa_step_heap
#print axioms mantissa_step_data
#print axioms mantissa_step_bindings
#print axioms mantissa_step_back
end S6.Pilot.NumberJoint
