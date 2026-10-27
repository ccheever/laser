import S6.Helpers.NumberMantissaSource

-- @ref LLP 0002.003.001#8-the-s6-pilot — mathematical mantissa histories reconstruct the full source invariant/rank loop.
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

theorem mantissa_condition_path (h : SourceData a ir ctx begin finish) (bindings : MantissaBindings ctx s)
    (bounded : s.Bounded begin marker) (shape : NumberShape a ir.state.mem begin finish marker expStart) :
    PureValue (loans := loans) fullLayouts fullProgram ctx mantissaCondition (.bool (decide (s.pos<marker))) := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have hf := h.bounds.2
  have hi := bounded.2.1
  have hm := shape.marker_lt
  have byte := source_index (loans := loans) h s.pos (by omega)
    (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) bindings.pos)
  have raw := pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram)
    (pure_andThen (loans := loans) (ls := fullLayouts) (p := fullProgram)
      (pure_nat_lt (loans := loans) (ls := fullLayouts) (p := fullProgram) (PureValue.var (loans := loans) bindings.pos)
        (PureValue.var (loans := loans) h.last) (by change s.pos<2^64;omega) (by change finish<2^64;omega))
      (pure_nat_ne (loans := loans) (ls := fullLayouts) (p := fullProgram) byte
        (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 101) (by decide)) (ir.state.mem _).isLt (by decide)))
    (pure_nat_ne (loans := loans) (ls := fullLayouts) (p := fullProgram) byte
      (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 69) (by decide)) (ir.state.mem _).isLt (by decide))
  apply raw.trans
  rw [← mantissa_admit_shape shape bounded.1 bounded.2.1]
  by_cases first : s.pos<finish <;> by_cases second : byteAt a ir.state.mem s.pos=101 <;>
    by_cases third : byteAt a ir.state.mem s.pos=69 <;> simp [mantissaAdmit,first,second,third]

theorem mantissa_step_pos : (mantissaStep s d threshold).pos = s.pos+1 := by
  by_cases dot : d=46 <;> cases fraction : s.fraction <;> by_cases zero : s.significant=0 ∧ d=48 <;>
    simp [mantissaStep,dot,fraction,zero]

theorem mantissa_history_replay (shape : NumberShape a ir.state.mem begin finish marker expStart)
    (history : MantissaTrace a ir.state.mem marker initial result) (h : SourceData a ir ctx begin finish)
    (bindings : MantissaBindings ctx initial) (bounded : initial.Bounded begin marker) :
    ∃ final, SourceData a ir final begin finish ∧ MantissaBindings final result ∧ result.Bounded begin marker ∧
      final.heap = ctx.heap ∧
      LoopHistory loans mantissaWrites fullLayouts fullProgram mantissaCondition numericInvariant numericRank mantissaBody
        ctx (finish-initial.pos) final (finish-result.pos) := by
  induction history with
  | refl => exact ⟨ctx,h,bindings,bounded,rfl,.refl⟩
  | @snoc current prior more ih =>
    obtain ⟨middle,data,reads,bound,heap,trace⟩ := ih
    let next := mantissaStepContext a ir.state.mem middle current
    have nextData := mantissa_step_data data (s := current)
    have nextReads := mantissa_step_bindings (a := a) (mem := ir.state.mem) reads
    have nextBound := mantissa_step_bounded (d := byteAt a ir.state.mem current.pos) (threshold := thresholdValue current.significant) bound more
    have hn : a.n≤16777214 := h.source.1.1.1
    have hf := h.bounds.2
    have hm := shape.marker_lt
    have cursorBound := bound.2.1
    refine ⟨next,nextData,nextReads,nextBound,mantissa_step_heap.trans heap,?_⟩
    apply LoopHistory.snoc trace
      ((mantissa_condition_path (loans := loans) data reads bound shape).trans (by simp [more]))
      (source_rank (loans := loans) data reads.pos (by omega)) (by omega)
      (mantissa_step_path (loans := loans) data reads bound hm more) mantissa_step_back
      (source_invariant (loans := loans) nextData nextReads.pos (by have hi:=nextBound.2.1;omega))
    rw [mantissa_step_pos]
    omega

#print axioms mantissa_condition_path
#print axioms mantissa_step_pos
#print axioms mantissa_history_replay
end S6.Pilot.NumberJoint
