import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.StatementOrigin

/-!
[inferred] Recover recipeCall-node origins across function prologues, bodies and
egresses, then across the actual program concatenation.
-- @ref LLP 0002.003#34-producers — locate runtime nodes in the independently certified program recipe.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

theorem keeps_constant (ctx : Context) (scope : List ControlContext.Node)
    (r : Arm64.Reg) (value : Addr) : Keeps ctx scope (constant r value) :=
  keeps_noNodes ctx scope _ (tail_constant _ _) (nodes_constant _ _)

theorem keeps_bufferPart (ctx : Context) (scope : List ControlContext.Node)
    (buffer : Name) (length : Bool) (r : Arm64.Reg) : Keeps ctx scope (bufferPart ctx buffer length r) :=
  keeps_noNodes ctx scope _ (tail_bufferPart _ _ _ _) (nodes_bufferPart _ _ _ _)

attribute [local irreducible] Keeps
set_option backward.isDefEq.respectTransparency true
set_option maxHeartbeats 1000000

theorem keeps_ingress (ctx : Context) (scope : List ControlContext.Node) :
    Keeps ctx scope (ingress ctx) := by
  unfold ingress
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  repeat' first
    | exact keeps_pure _ _ _
    | exact keeps_emit _ _ _
    | exact keeps_lift _ _ _
    | exact keeps_slot _ _ _ _ _ _
    | exact keeps_constant _ _ _ _
    | exact keeps_memoryAt _ _ _ _ _ _ _
    | refine keeps_forIn _ _ _ _ _ (fun value acc => ?_)
    | refine keeps_bind _ _ _ _ ?_ (fun value => ?_) <;> (try dsimp only)

structure BuiltContext (p : Program) (allocation : AllocationCandidate)
    (fn : Function) (ctx : Context) : Prop where
  options : ctx.options = atomicWide
  program : ctx.program = p
  allocationEq : ctx.allocation = allocation
  function : ctx.fn = fn
  selected : allocation.frames.find? (·.function == fn.name) = some ctx.frame
  types : staticFrame p fn = .ok ctx.types
  locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}

theorem function_origins (p : Program) (allocation : AllocationCandidate)
    (fn : Function) (fresh : Nat) (output : BuildState)
    (lowered : recipeFunctionState atomicWide p allocation fn fresh = .ok output) :
    ∃ ctx, BuiltContext p allocation fn ctx ∧ Good ctx (ControlContext.function fn) output := by
  have run : (recipeFunction atomicWide p allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (recipeFunction atomicWide p allocation fn).run {fresh} with
    | error message => simp [recipeFunctionState, actual, bind, Except.bind] at lowered
    | ok pair =>
      rcases pair with ⟨unitValue, state⟩
      cases unitValue
      have same : state = output := by
        simpa only [recipeFunctionState, actual, bind, Except.bind, pure, Except.pure,
          Except.ok.injEq] using lowered
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  unfold recipeFunction at run
  obtain ⟨frame, selected, run⟩ := run_lift_ok _ _ _ _ run
  obtain ⟨types, typeRun, run⟩ := run_lift_ok _ _ _ _ run
  simp only [atomicWide, literalWide, nozeroWide, Bool.not_true, Bool.false_eq_true, ite_false] at run
  have selected : allocation.frames.find? (·.function == fn.name) = some frame := by
    cases found : allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, found] at selected
    | some actual =>
      have same : actual = frame := by simpa only [requireSome, found, Except.ok.injEq] using selected
      exact congrArg some same
  have typeRun : staticFrame p fn = .ok types := by
    cases found : staticFrame p fn with
    | error message => simp [fromIR, found, Except.mapError] at typeRun
    | ok actual =>
      have same : actual = types := by simpa only [fromIR, found, Except.mapError, Except.ok.injEq] using typeRun
      exact congrArg Except.ok same
  let ctx := Context.mk atomicWide p allocation fn frame types
    (frame.homes.foldl (fun map h => map.insert h.name h) {})
  have bodyKeeps := statement_keeps ctx (ControlContext.function fn) fn.body [] []
    ⟨returnLabel fn.name, returnLabel fn.name, returnLabel fn.name⟩
    (fun node member => List.mem_append_left _ member)
  refine ⟨ctx, ⟨rfl, rfl, rfl, rfl, selected, typeRun, rfl⟩, ?_⟩
  refine Keeps.run (ctx := ctx) (scope := ControlContext.function fn) ?_ run ?_
  · repeat' first
      | exact bodyKeeps
      | exact keeps_pure _ _ _
      | exact keeps_emit _ _ _
      | exact keeps_lift _ _ _
      | exact keeps_error _ _ _
      | exact keeps_ingress _ _
      | exact keeps_slot _ _ _ _ _ _
      | exact keeps_constant _ _ _ _
      | exact keeps_memoryAt _ _ _ _ _ _ _
      | exact keeps_node _ _ _ _ _ _ _ (by intro destinations name args site h; cases h)
      | refine keeps_forIn _ _ _ _ _ (fun value acc => ?_)
      | refine keeps_bind _ _ _ _ ?_ (fun value => ?_) <;> (try dsimp only)
      | split
      | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
  · intro node member
    cases member

theorem lowerFunctions_owner (p : Program) (allocation : AllocationCandidate)
    (functions : List Function) (fresh : Nat) (whole : BuildState)
    (lowered : recipeFunctions atomicWide p allocation functions fresh = .ok whole)
    (node : SymbolicNode) (member : node ∈ whole.nodes) :
    ∃ fn ∈ functions, ∃ initial output before after,
      recipeFunctionState atomicWide p allocation fn initial = .ok output ∧ node ∈ output.nodes ∧
      whole.items = before ++ output.items.reverse ++ after ∧
      (∀ recipeCall ∈ output.calls, recipeCall ∈ whole.calls) := by
  induction functions generalizing fresh whole with
  | nil => cases lowered; cases member
  | cons fn functions ih =>
    cases headRun : recipeFunctionState atomicWide p allocation fn fresh with
    | error message => simp [recipeFunctions, headRun, bind, Except.bind] at lowered
    | ok head =>
      cases tailRun : recipeFunctions atomicWide p allocation functions head.fresh with
      | error message => simp [recipeFunctions, headRun, tailRun, bind, Except.bind] at lowered
      | ok tail =>
        have wholeEq : whole = appendFunction head tail := by
          simpa only [recipeFunctions, headRun, tailRun, bind, Except.bind,
            pure, Except.pure, Except.ok.injEq] using lowered.symm
        rw [wholeEq] at member ⊢
        rcases List.mem_append.mp member with inHead | inTail
        · exact ⟨fn, by simp, fresh, head, [], tail.items, headRun,
            List.mem_reverse.mp inHead, by simp [appendFunction], by
              intro recipeCall member; simp [appendFunction, member]⟩
        · obtain ⟨owner, inFunctions, initial, output, before, after, run, owned, items, calls⟩ := ih _ _ tailRun inTail
          exact ⟨owner, by simp [inFunctions], initial, output, head.items.reverse ++ before,
            after, run, owned, by simp only [appendFunction, items, List.append_assoc], by
              intro recipeCall member; exact List.mem_append_right _ (calls recipeCall member)⟩

theorem program_owner (p : Program) (allocation : AllocationCandidate) (whole : BuildState)
    (lowered : recipeProgram atomicWide p allocation = .ok whole) (node : SymbolicNode)
    (member : node ∈ whole.nodes) :
    ∃ fn ∈ p.functions, ∃ initial output before after,
      recipeFunctionState atomicWide p allocation fn initial = .ok output ∧ node ∈ output.nodes ∧
      whole.items = before ++ output.items.reverse ++ after ∧
      (∀ recipeCall ∈ output.calls, recipeCall ∈ whole.calls) := by
  cases rootLookup : p.function p.entry.function with
  | error message => simp [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at lowered
  | ok root =>
    have functions : recipeFunctions atomicWide p allocation
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok whole := by
      simpa only [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using lowered
    obtain ⟨fn, fnMember, rest⟩ := lowerFunctions_owner p allocation _ 0 whole functions node member
    refine ⟨fn, ?_, rest⟩
    rcases List.mem_cons.mp fnMember with rfl | filtered
    · exact (lookup_function rootLookup).1
    · exact (List.mem_filter.mp filtered).1

#print axioms function_origins
#print axioms program_owner
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
