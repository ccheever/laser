import S6.Helpers.NumberExponentPrefixSource

-- @ref LLP 0002.003.001#8-the-s6-pilot — exponent prefix, finite loop, sign and final source tail compose at their actual contexts.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish marker expStart exponent : Nat} {s : Mantissa}

def nonzeroTail : List Surface.Stmt := [.binding true "exponent" (some (.int .i64)) (.num .i64 0),
  .branch exponentCondition exponentBranch []] ++ numberTail

theorem nonzero_source_path (shape : NumberShape a ir.state.mem begin finish marker expStart)
    (h : SourceData a ir ctx begin finish) (reads : MantissaBindings ctx s) (bound : s.Bounded begin marker) (spos : s.pos=marker)
    (history : ExponentTrace a ir.state.mem finish (expStart,0) (finish,exponent)) (expBound : exponent≤655359) :
    ∃ final, final.heap=ctx.heap ∧ TemplateCompletion (writes := mantissaWrites) (loans := loans) fullLayouts fullProgram nonzeroTail ctx
      (.returned (.bool (numberAnswer s (if numberNegative a ir.state.mem (marker+1) then -(exponent : Int) else exponent)))) final := by
  let zeroCtx := ctx.set "exponent" (signedVal 0)
  have zeroData : SourceData a ir zeroCtx begin finish := h.set_aux "exponent" _ (by decide) (by decide) (by decide) (by decide)
  have zeroReads : MantissaBindings zeroCtx s := reads.aux "exponent" _ (by simp)
  have zeroRead : zeroCtx.read "exponent" = .ok (signedVal 0) := by simp [zeroCtx,signedVal]
  have hfirst : s.pos+1<finish := by
    rcases shape.sign with ⟨he,_,_⟩|⟨he,_⟩ <;> have hi:=shape.exp_lt <;> omega
  let prepared := exponentPrefixContext a ir.state.mem zeroCtx s
  have preparedData : SourceData a ir prepared begin finish := exponent_prefix_data zeroData
  have preparedReads := exponent_prefix_bindings (a := a) (mem := ir.state.mem) zeroReads zeroRead
  have address : numberAfterSign a ir.state.mem (s.pos+1)=expStart := by rw [spos];exact number_after_sign shape
  rw [address] at preparedReads
  obtain ⟨last,lastData,lastReads,lo,hi,eb,heap,trace⟩ := exponent_history_replay (loans := loans) shape history preparedData preparedReads
    (Nat.le_refl _) (by have hi:=shape.exp_lt;omega) (by change (0:Nat)≤655359;decide)
  have stop : PureValue (loans := loans) fullLayouts fullProgram last exponentCondition (.bool false) :=
    (exponent_condition_path (loans := loans) lastData lastReads.counters.pos (Nat.le_refl _)).trans (by simp)
  have loop := TemplateReplay.annotatedLoop (loans := loans) (writes := exponentWrites)
    (source_invariant (loans := loans) preparedData preparedReads.counters.pos (by have hi:=shape.exp_lt;omega))
    (trace.stop stop (TemplateReplay.nil (loans := loans) (writes := exponentWrites)))
  let signedCtx := exponentSignContext last (numberNegative a ir.state.mem (s.pos+1)) exponent
  have signedReads := exponent_sign_bindings lastReads
  have hn : a.n≤16777214 := h.source.1.1.1
  have hf:=h.bounds.2
  obtain ⟨final,finalHeap,tail⟩ := tail_source_path (loans := loans) signedReads
    (by have b:=bound.2.2.1;omega) (by have b:=bound.2.2.2.1;omega) (by have b:=bound.2.2.2.2.1;omega)
    bound.2.2.2.2.2.1 bound.2.2.2.2.2.2
    (exponent_signed_bound (exponent : Int) (by omega) (by omega) _).1
    (exponent_signed_bound (exponent : Int) (by omega) (by omega) _).2
  have signReplay := exponent_sign_path (loans := loans) lastReads expBound
  have prefixReplay := exponent_prefix_path (loans := loans) zeroData zeroReads hfirst
  have complete := prefixReplay.prepend_completion (loop.prepend_completion (signReplay.prepend_completion tail))
  have signedHeap : signedCtx.heap=last.heap := by
    cases flag : numberNegative a ir.state.mem (s.pos+1) <;> simp [signedCtx,exponentSignContext,flag,Surface.Context.set]
  refine ⟨final,finalHeap.trans (signedHeap.trans (heap.trans exponent_prefix_heap)),?_⟩
  apply TemplateCompletion.bindingGrow (pure_signed_num (loans := loans) (ls := fullLayouts) (p := fullProgram) 0 (by decide))
  apply TemplateCompletion.branch
    ((exponent_condition_path (loans := loans) zeroData zeroReads.pos (by have hi:=shape.marker_lt;omega)).trans
      (show (Except.ok (Val.bool (s.pos<finish)) : Surface.EvalM Val) = Except.ok (.bool true) by simp [show s.pos<finish by have hi:=shape.marker_lt;omega]))
  simpa only [exponentWrites,numericInvariant,spos,List.append_eq,List.cons_append,List.nil_append,ite_true,List.append_assoc,exponentBranch] using complete

#print axioms nonzero_source_path
end S6.Pilot.NumberJoint
