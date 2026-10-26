import S4Homes.Recipe.QRet.ReturnTraceStatements

/-!
[observed] S3 function-origin induction with the configured wrapper and its
explicit options field. Undefined homes need no memory premise here.
-- @ref LLP 0002.003#118-s4-the-route — trace configured return nodes through function concatenation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc RowSyntax
open Encode (Item Label)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

attribute [local irreducible] Tracked

theorem useTracked {ctx : Context} {action : Build α} {input output : BuildState} {value : α}
    (run : action.run input = .ok (value, output)) (tracked : Tracked ctx action) :
    ∀ node ∈ output.nodes, node ∈ input.nodes ∨ HasRet ctx node output.items := by
  unfold Tracked at tracked
  exact (tracked input value output run).2

theorem track_ingress (ctx : Context) : Tracked ctx (ingress ctx) := by
  unfold ingress
  repeat' first
    | exact track_pure _
    | exact track_emit _
    | exact track_lift _
    | exact track_slot _ _ _ _
    | exact track_memoryAt _ _ _ _ _
    | exact track_constant _ _
    | apply track_forIn
    | apply track_bind
    | intro value
    | rw [Std.Legacy.Range.forIn_eq_forIn_range']

theorem lowerFunction_origins (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (fresh : Nat) (output : BuildState)
    (run : recipeFunctionState atomicWide p allocation fn fresh = .ok output) :
    ∃ ctx, ctx.options = atomicWide ∧ ctx.program = p ∧ ctx.allocation = allocation ∧ ctx.fn = fn ∧
      ctx.frame ∈ allocation.frames ∧ ctx.frame.function = fn.name ∧
      staticFrame p fn = .ok ctx.types ∧
      ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {} ∧
      ∀ node ∈ output.nodes, HasRet ctx node output.items := by
  have run' : (recipeFunction atomicWide p allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (recipeFunction atomicWide p allocation fn).run {fresh} with
    | error e => simp [recipeFunctionState, actual, bind, Except.bind] at run
    | ok pair =>
      rcases pair with ⟨value, state⟩
      cases value
      have eq : state = output := by simpa [recipeFunctionState, actual, bind, Except.bind, pure, Except.pure] using run
      exact congrArg Except.ok (congrArg (fun s => ((), s)) eq)
  unfold recipeFunction at run'
  obtain ⟨layout, found, h1⟩ := run_lift_ok _ _ _ _ run'
  obtain ⟨types, typeFound, h2⟩ := run_lift_ok _ _ _ _ h1
  let ctx : Context := ⟨atomicWide, p, allocation, fn, layout, types, layout.homes.foldl (fun map h => map.insert h.name h) {}⟩
  have tracked := useTracked (ctx := ctx) h2 (by
    dsimp only
    repeat' first
      | exact track_pure _
      | exact track_emit _
      | exact track_lift _
      | exact track_ingress _
      | exact track_slot _ _ _ _
      | exact track_memoryAt _ _ _ _ _
      | exact track_constant _ _
      | exact track_statement _ _ _ _ _ rfl
      | exact track_addNode _ _ _ _ _ _ (by intro values h; cases h)
      | exact track_error _
      | apply track_forIn
      | apply track_bind
      | intro value
      | split
      | rw [Std.Legacy.Range.forIn_eq_forIn_range'])
  have selected : allocation.frames.find? (·.function == fn.name) = some layout := by
    cases lookup : allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, lookup] at found
    | some actual =>
      have eq : actual = layout := by simpa [requireSome, lookup] using found
      exact congrArg some eq
  have typed : staticFrame p fn = .ok types := by
    cases lookup : staticFrame p fn with
    | error e => simp [fromIR, lookup, Except.mapError] at typeFound
    | ok actual =>
      have eq : actual = types := by simpa [fromIR, lookup, Except.mapError] using typeFound
      exact congrArg Except.ok eq
  refine ⟨ctx, rfl, rfl, rfl, rfl, List.mem_of_find?_eq_some selected,
    by simpa using List.find?_some selected, typed, rfl, ?_⟩
  intro node member
  exact (tracked node member).resolve_left (by simp)

theorem HasRet.append {ctx : Context} {node : SymbolicNode} {items : List Item}
    (h : HasRet ctx node items) (extra : List Item) : HasRet ctx node (items ++ extra) := by
  intro values source
  obtain ⟨function, target, fresh, output, before, after, run, whole⟩ := h values source
  exact ⟨function, target, fresh, output, extra.reverse ++ before, after, run,
    by simp only [List.reverse_append, whole, List.append_assoc]⟩

def FunctionContext (p : Program) (allocation : AllocationCandidate) (fn : Function) (ctx : Context) : Prop :=
  ctx.options = atomicWide ∧ ctx.program = p ∧ ctx.allocation = allocation ∧ ctx.fn = fn ∧
  ctx.frame ∈ allocation.frames ∧ ctx.frame.function = fn.name ∧
  staticFrame p fn = .ok ctx.types ∧
  ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}

theorem lowerFunctions_origins (p : Program) (allocation : AllocationCandidate)
    (functions : List Function) (fresh : Nat) (whole : BuildState)
    (run : recipeFunctions atomicWide p allocation functions fresh = .ok whole)
    (node : SymbolicNode) (member : node ∈ whole.nodes) :
    ∃ fn ∈ functions, ∃ ctx, FunctionContext p allocation fn ctx ∧ HasRet ctx node whole.items.reverse := by
  induction functions generalizing fresh whole with
  | nil => cases run; cases member
  | cons first functions ih =>
    cases headRun : recipeFunctionState atomicWide p allocation first fresh with
    | error e => simp [recipeFunctions, headRun, bind, Except.bind] at run
    | ok head =>
      cases tailRun : recipeFunctions atomicWide p allocation functions head.fresh with
      | error e => simp [recipeFunctions, headRun, tailRun, bind, Except.bind] at run
      | ok tail =>
        have wholeEq : appendFunction head tail = whole := by
          simpa [recipeFunctions, headRun, tailRun, bind, Except.bind, pure, Except.pure] using run
        subst whole
        rcases List.mem_append.mp member with headMember | tailMember
        · obtain ⟨ctx, ho, hp, ha, hf, hm, hn, ht, hl, origins⟩ := lowerFunction_origins p allocation first fresh head headRun
          refine ⟨first, by simp, ctx, ⟨ho, hp, ha, hf, hm, hn, ht, hl⟩, ?_⟩
          have origin := origins node (List.mem_reverse.mp headMember)
          simpa only [appendFunction, List.reverse_append, List.reverse_reverse] using origin.extend tail.items.reverse
        · obtain ⟨fn, fnMember, ctx, hc, origin⟩ := ih _ _ tailRun tailMember
          refine ⟨fn, by simp [fnMember], ctx, hc, ?_⟩
          simpa only [appendFunction, List.reverse_append, List.reverse_reverse] using origin.append head.items

theorem lowerProgram_origins (p : Program) (allocation : AllocationCandidate) (whole : BuildState)
    (run : recipeProgram atomicWide p allocation = .ok whole)
    (node : SymbolicNode) (member : node ∈ whole.nodes) :
    ∃ fn ∈ p.functions, ∃ ctx, FunctionContext p allocation fn ctx ∧ HasRet ctx node whole.items.reverse := by
  cases rootLookup : p.function p.entry.function with
  | error e => simp [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at run
  | ok root =>
    have lowered : recipeFunctions atomicWide p allocation
        (root :: p.functions.filter (fun f => f.name != p.entry.function)) 0 = .ok whole := by
      simpa only [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using run
    obtain ⟨fn, fnMember, ctx, hc, origin⟩ := lowerFunctions_origins p allocation _ 0 whole lowered node member
    rcases List.mem_cons.mp fnMember with same | filtered
    · subst fn
      exact ⟨root, (Simulation.Frames.lookup_function rootLookup).1, ctx, hc, origin⟩
    · exact ⟨fn, (List.mem_filter.mp filtered).1, ctx, hc, origin⟩


#print axioms lowerProgram_origins
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
