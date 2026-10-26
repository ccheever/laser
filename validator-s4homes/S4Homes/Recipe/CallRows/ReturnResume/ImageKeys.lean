import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.CallKeys
import S4Homes.Recipe.CallRows.ReturnResume.Context
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.FunctionKeys

/-!
[observed] Port of S3 recipeCall-key uniqueness transported through configured function
assembly and the unchanged resolver. No execution facts are assumed.
-- @ref LLP 0002.003#118-s4-the-route — saved caller/path selects one return byte.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc Metadata
open Encode (Item)
open Simulation.Frames (lookup_function valid_function_names key_injective)
open Simulation.Frames.ReturnResume (statementKeys statementKeys_below statementKeys_nodup)
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] CallTrace Metadata.NoCalls S4Homes.recipeExpression S4Homes.recipeStatement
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

theorem calls_parameter_registers (options : LoweringOptions) (fn : Function) (layout : FunctionFrame) :
    Metadata.NoCalls (forIn fn.params PUnit.unit fun param _ =>
      match param with
      | .value name => do
        let h ← home layout name
        if let some reg := h.register then
          memoryAt true (← if options.wideHomes then pure .x else sizeOf h.ty)
            (homeRegister reg) 6 (layout.offset + h.offset)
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
      repeat' first
        | exact calls_pure _
        | exact calls_lift _
        | exact calls_memoryAt _ _ _ _ _
        | refine calls_bind _ _ ?_ (fun _ => ?_)
        | apply calls_if
        | split

theorem trace_function (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    CallTrace (S4Homes.recipeFunction atomicWide p allocation fn) (functionKeys fn).reverse := by
  unfold S4Homes.recipeFunction
  simp only [atomicWide, literalWide, nozeroWide, Bool.not_true, Bool.false_eq_true, ite_false]
  refine trace_skip_left (calls_lift _) (fun layout => ?_)
  refine trace_skip_left (calls_lift _) (fun types => ?_)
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
    | (apply trace_skip_left (calls_parameter_registers atomicWide fn layout); intro _)
    | (refine trace_if _ _ _ _ ?_ ?_)
    | (apply trace_skip_left (calls_pure _); intro _)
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
    (fresh : Nat) (output : BuildState) (run : S4Homes.recipeFunctionState atomicWide p allocation fn fresh = .ok output) :
    output.calls.map callKey = (functionKeys fn).reverse := by
  cases actual : (S4Homes.recipeFunction atomicWide p allocation fn).run {fresh} with
  | error e => simp [recipeFunctionState, actual, bind, Except.bind] at run
  | ok pair =>
    rcases pair with ⟨value, state⟩
    have same : state = output := by simpa [recipeFunctionState, actual, bind, Except.bind, pure, Except.pure] using run
    have keys := trace_function p allocation fn
    unfold CallTrace at keys
    have keys := keys {fresh} value state actual
    simpa only [same, List.map_nil, List.append_nil] using keys

theorem lowerFunctions_keys (p : Program) (allocation : AllocationCandidate) (functions : List Function)
    (fresh : Nat) (output : BuildState) (run : S4Homes.recipeFunctions atomicWide p allocation functions fresh = .ok output) :
    output.calls.map callKey = functions.flatMap functionKeys := by
  induction functions generalizing fresh output with
  | nil => cases run; rfl
  | cons fn functions ih =>
    cases first : S4Homes.recipeFunctionState atomicWide p allocation fn fresh with
    | error e => simp [recipeFunctions, first, bind, Except.bind] at run
    | ok head =>
      cases last : S4Homes.recipeFunctions atomicWide p allocation functions head.fresh with
      | error e => simp [recipeFunctions, first, last, bind, Except.bind] at run
      | ok tail =>
        have same : output = appendFunction head tail := by
          simpa [recipeFunctions, first, last, bind, Except.bind, pure, Except.pure] using run.symm
        have headKeys := function_state_keys p allocation fn fresh head first
        have tailKeys := ih head.fresh tail last
        simp only [same, appendFunction, List.map_append, List.map_reverse, headKeys, tailKeys,
          List.reverse_reverse, List.flatMap_cons]


theorem functionKeys_nodup (functions : List Function) (names : (functions.map (·.name)).Nodup) :
    (functions.flatMap functionKeys).Nodup :=
  Simulation.Frames.ReturnResume.functionKeys_nodup functions names

def boundaryKey (site : CallBoundary) : Name × List Nat := (site.caller, site.path)

theorem resolved_call_key (labels : Labels) (site : SymbolicCall) (boundary : CallBoundary)
    (run : resolveCall labels site = .ok boundary) : boundaryKey boundary = callKey site := by
  cases offset : labelOffset labels site.returnLabel with
  | error e => simp [resolveCall, offset, bind, Except.bind] at run
  | ok byte =>
    have same : boundary = ⟨site.caller, site.callee, site.path, byte, site.continuation⟩ := by
      simpa [resolveCall, offset, bind, Except.bind, pure, Except.pure] using run.symm
    rw [same]
    rfl

theorem resolved_call_keys (labels : Labels) (sites : List SymbolicCall) (boundaries : List CallBoundary)
    (run : sites.mapM (resolveCall labels) = .ok boundaries) :
    boundaries.map boundaryKey = sites.map callKey := by
  induction sites generalizing boundaries with
  | nil => cases run; rfl
  | cons site sites ih =>
    cases first : resolveCall labels site with
    | error e => simp [List.mapM_cons, first, bind, Except.bind] at run
    | ok boundary =>
      cases last : sites.mapM (resolveCall labels) with
      | error e => simp [List.mapM_cons, first, last, bind, Except.bind] at run
      | ok rest =>
        have same : boundaries = boundary :: rest := by
          simpa [List.mapM_cons, first, last, bind, Except.bind, pure, Except.pure] using run.symm
        simp only [same, List.map_cons, resolved_call_key labels site boundary first, ih rest last]

theorem lowerProgram_keys_nodup (p : Program) (allocation : AllocationCandidate) (symbolic : BuildState)
    (valid : p.validate = .ok ()) (run : S4Homes.recipeProgram atomicWide p allocation = .ok symbolic) :
    (symbolic.calls.map callKey).Nodup := by
  cases lookup : p.function p.entry.function with
  | error e => simp [recipeProgram, fromIR, lookup, Except.mapError, bind, Except.bind] at run
  | ok root =>
    have lowered : S4Homes.recipeFunctions atomicWide p allocation
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok symbolic := by
      simpa only [recipeProgram, fromIR, lookup, Except.mapError, bind, Except.bind] using run
    rw [lowerFunctions_keys p allocation _ 0 symbolic lowered]
    apply functionKeys_nodup
    have names := valid_function_names p valid
    have rootName := (lookup_function lookup).2
    apply List.nodup_cons.mpr
    refine ⟨?_, ?_⟩
    · intro headMember
      obtain ⟨fn, member, same⟩ := List.mem_map.mp headMember
      have different := (List.mem_filter.mp member).2
      simp only [same, rootName, bne_self_eq_false, Bool.false_eq_true] at different
    · exact names.sublist (List.filter_sublist.map _)

theorem image_call_keys_nodup (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) : (image.calls.map boundaryKey).Nodup := by
  obtain ⟨symbolic, labels, _, _, lowered, _, _, _, calls⟩ := Validator.Lower.FragmentV1.S4Homes.Recipe.static_resolution static
  rw [resolved_call_keys labels symbolic.calls image.calls calls]
  exact lowerProgram_keys_nodup p image.allocation symbolic static.valid lowered

theorem call_boundary_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (left right : CallBoundary)
    (hl : left ∈ image.calls) (hr : right ∈ image.calls)
    (caller : left.caller = right.caller) (path : left.path = right.path) : left = right := by
  exact key_injective boundaryKey image.calls (image_call_keys_nodup p candidate image static)
    left right hl hr (Prod.ext caller path)


#print axioms call_boundary_unique
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
