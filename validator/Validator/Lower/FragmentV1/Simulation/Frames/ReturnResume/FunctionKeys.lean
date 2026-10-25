import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.KeyUniqueness
import Validator.Lower.FragmentV1.Simulation.Frames.Context

/-!
[inferred] Function assembly retains the structural call keys in source
order; ingress, home initialization, and egress add no call records.
-- @ref LLP 0002.003#34-producers — derive manifest uniqueness for the complete checked program.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate Metadata
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] CallTrace Metadata.NoCalls Certificate.expression Certificate.statement

theorem calls_ingress (ctx : Context) : Metadata.NoCalls (ingress ctx) := by
  unfold ingress
  repeat' first
    | exact calls_pure _
    | exact calls_emit _
    | exact calls_lift _
    | exact calls_slot _ _ _ _
    | exact calls_constant _ _
    | exact calls_memoryAt _ _ _ _ _
    | refine calls_bind _ _ ?_ (fun _ => ?_)
    | (apply calls_forIn; intro _ _)
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply calls_forIn; intro _ _)

def functionKeys (fn : Function) : List (Name × List Nat) := statementKeys fn.name [] fn.body

theorem calls_zero_homes (fn : Function) (layout : FunctionFrame) :
    Metadata.NoCalls (forIn layout.homes PUnit.unit fun h _ => do
      let parameter := fn.params.any fun param => match param with
        | .value name => name == h.name
        | .inout names => names.contains h.name
        | .buffer _ => false
      if !parameter then
        slot false 0 layout h.offset
        pure (ForInStep.yield PUnit.unit)
      else pure (ForInStep.yield PUnit.unit)) := by
  apply calls_forIn
  intro home _
  apply calls_if
  · exact calls_bind _ _ (calls_slot _ _ _ _) (fun _ => calls_pure _)
  · exact calls_pure _

theorem calls_parameter_registers (fn : Function) (layout : FunctionFrame) :
    Metadata.NoCalls (forIn fn.params PUnit.unit fun param _ =>
      match param with
      | .value name => do
        let h ← home layout name
        if let some reg := h.register then
          memoryAt true (← sizeOf h.ty) (homeRegister reg) 6 (layout.offset + h.offset)
          pure (ForInStep.yield PUnit.unit)
        else pure (ForInStep.yield PUnit.unit)
      | _ => pure (ForInStep.yield PUnit.unit)) := by
  apply calls_forIn
  intro param _
  cases param with
  | inout names | buffer spec => exact calls_pure _
  | value name =>
    refine calls_bind _ _ (calls_lift _) (fun h => ?_)
    cases register : h.register with
    | none => exact calls_pure _
    | some r =>
      exact calls_bind _ _ (calls_lift _) (fun size =>
        calls_bind _ _ (calls_memoryAt _ _ _ _ _) (fun _ => calls_pure _))

theorem trace_function (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    CallTrace (lowerFunction p allocation fn) (functionKeys fn).reverse := by
  unfold lowerFunction
  refine trace_skip_left (calls_lift _) (fun layout => ?_)
  refine trace_skip_left (calls_lift _) (fun types => ?_)
  dsimp only
  repeat' first
    | (apply trace_skip_right (trace_statement _ [] _ .endFunction fn.body); intro _;
        repeat' first
          | exact calls_pure _
          | exact calls_emit _
          | exact calls_addNode _ _ _ _ _ _
          | exact calls_slot _ _ _ _
          | exact calls_memoryAt _ _ _ _ _
          | exact calls_error _
          | refine calls_bind _ _ ?_ (fun _ => ?_)
          | apply calls_if
          | (apply calls_forIn; intro _ _)
          | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply calls_forIn; intro _ _)
          | (dsimp only; split))
    | (apply trace_skip_left (calls_emit _); intro _)
    | (apply trace_skip_left (calls_constant _ _); intro _)
    | (apply trace_skip_left (calls_ingress _); intro _)
    | (apply trace_skip_left (calls_slot _ _ _ _); intro _)
    | (apply trace_skip_left (calls_zero_homes fn layout); intro _)
    | (apply trace_skip_left (calls_parameter_registers fn layout); intro _)
    | (refine trace_if _ _ _ _ ?_ ?_)
    | (refine trace_skip_left ?_ (fun _ => ?_)
       · apply calls_forIn
         intro _ _
         repeat' first
           | exact calls_pure _
           | exact calls_lift _
           | exact calls_slot _ _ _ _
           | exact calls_memoryAt _ _ _ _ _
           | refine calls_bind _ _ ?_ (fun _ => ?_)
           | apply calls_if
           | (dsimp only; split)
       · skip)
    | (dsimp only; split)

theorem function_state_keys (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (fresh : Nat) (output : BuildState) (run : lowerFunctionState p allocation fn fresh = .ok output) :
    output.calls.map callKey = (functionKeys fn).reverse := by
  cases actual : (lowerFunction p allocation fn).run {fresh} with
  | error e => simp [lowerFunctionState, actual, bind, Except.bind] at run
  | ok pair =>
    rcases pair with ⟨value, state⟩
    have same : state = output := by simpa [lowerFunctionState, actual, bind, Except.bind, pure, Except.pure] using run
    have keys := trace_function p allocation fn
    unfold CallTrace at keys
    have keys := keys {fresh} value state actual
    simpa only [same, List.map_nil, List.append_nil] using keys

theorem lowerFunctions_keys (p : Program) (allocation : AllocationCandidate) (functions : List Function)
    (fresh : Nat) (output : BuildState) (run : lowerFunctions p allocation functions fresh = .ok output) :
    output.calls.map callKey = functions.flatMap functionKeys := by
  induction functions generalizing fresh output with
  | nil => cases run; rfl
  | cons fn functions ih =>
    cases first : lowerFunctionState p allocation fn fresh with
    | error e => simp [lowerFunctions, first, bind, Except.bind] at run
    | ok head =>
      cases last : lowerFunctions p allocation functions head.fresh with
      | error e => simp [lowerFunctions, first, last, bind, Except.bind] at run
      | ok tail =>
        have same : output = appendFunction head tail := by
          simpa [lowerFunctions, first, last, bind, Except.bind, pure, Except.pure] using run.symm
        have headKeys := function_state_keys p allocation fn fresh head first
        have tailKeys := ih head.fresh tail last
        simp only [same, appendFunction, List.map_append, List.map_reverse, headKeys, tailKeys,
          List.reverse_reverse, List.flatMap_cons]

theorem functionKeys_nodup (functions : List Function) (names : (functions.map (·.name)).Nodup) :
    (functions.flatMap functionKeys).Nodup := by
  induction functions with
  | nil => exact List.nodup_nil
  | cons fn functions ih =>
    have tailNames := List.nodup_cons.mp names
    apply List.nodup_append.mpr
    refine ⟨statementKeys_nodup fn.name fn.body [], ih tailNames.2, ?_⟩
    intro a ha b hb same
    obtain ⟨other, member, inKeys⟩ := List.mem_flatMap.mp hb
    have firstCaller := (statementKeys_below fn.name fn.body [] a ha).1
    have otherCaller := (statementKeys_below other.name other.body [] b inKeys).1
    have equal : fn.name = other.name := firstCaller.symm.trans ((congrArg Prod.fst same).trans otherCaller)
    exact tailNames.1 (List.mem_map.mpr ⟨other, member, equal.symm⟩)

#print axioms trace_function
#print axioms lowerFunctions_keys
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
