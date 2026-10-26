import S4Homes.Recipe.QRet.RowContains
import S4Homes.Recipe.QRet.Contracts
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction

/-!
[observed] S3 containment and subtree extraction with the configured context
and wrapper. Source occurrences and function lookup are reused unchanged.
-- @ref LLP 0002.003#118-s4-the-route — recover actual configured loop substreams.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok StmtAt function_lookup)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem lowerFunction_context {p : Program} {image : Image} {ir : Config} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (lookup : p.function ir.frame.function = .ok fn)
    (lowered : recipeFunctionState atomicWide p image.allocation fn fresh = .ok output) :
    ∃ ctx, ContextAt p image ir ctx ∧
      image.allocation.frames.find? (·.function == fn.name) = some ctx.frame := by
  have fnName := (function_lookup lookup).2
  cases hr : (recipeFunction atomicWide p image.allocation fn).run {fresh} with
  | error e => simp [recipeFunctionState, hr, bind, Except.bind] at lowered
  | ok pair =>
    rcases pair with ⟨result, state⟩
    unfold recipeFunction at hr
    obtain ⟨frame, hf, hr⟩ := run_lift_ok _ _ _ _ hr
    obtain ⟨types, ht, _⟩ := run_lift_ok _ _ _ _ hr
    cases hfind : image.allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, hfind] at hf
    | some found =>
      have same : found = frame := by simpa only [requireSome, hfind, Except.ok.injEq] using hf
      subst found
      have frameName : frame.function = fn.name := by simpa using List.find?_some hfind
      have static : staticFrame p fn = .ok types := by
        cases hs : staticFrame p fn with
        | error e => simp only [fromIR, hs, Except.mapError, reduceCtorEq] at ht
        | ok actual =>
          have he : actual = types := by
            simpa only [fromIR, hs, Except.mapError, Except.ok.injEq] using ht
          rw [he]
      refine ⟨⟨atomicWide, p, image.allocation, fn, frame, types,
        frame.homes.foldl (fun map h => map.insert h.name h) {}⟩,
        ⟨rfl, rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some hfind,
          frameName.trans fnName, static, rfl⟩, rfl⟩



theorem lowerFunction_contains_body (ctx : Context)
    (frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (types : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (locations : ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}) :
    Contains (recipeStatement ctx [] ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
      .endFunction ctx.fn.body) (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn) := by
  rcases ctx with ⟨options, p, allocation, fn, layout, typesFrame, locationsMap⟩
  dsimp only at frame types locations
  subst locationsMap
  unfold recipeFunction
  apply contains_lift_ok
  · simp only [frame, requireSome]
    rfl
  apply contains_lift_ok
  · simp only [types, fromIR, Except.mapError]
    rfl
  dsimp only
  repeat' (first
    | exact contains_self _ (tail_statement _ _ _ _ _)
    | (refine contains_bind_left _ _ _ ?_ ?_
       · exact contains_self _ (tail_statement _ _ _ _ _))
    | (refine contains_bind_right _ _ _ (fun value => ?_))
    | apply contains_if
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro value))

theorem function_run {p : Program} {allocation : AllocationCandidate} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (h : recipeFunctionState atomicWide p allocation fn fresh = .ok output) :
    (recipeFunction atomicWide p allocation fn).run {fresh} = .ok ((), output) := by
  cases hr : (recipeFunction atomicWide p allocation fn).run {fresh} with
  | error e => simp [recipeFunctionState, hr, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨result, state⟩
    cases result
    have he : state = output := by
      simpa only [recipeFunctionState, hr, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using h
    subst state
    rfl

theorem statement_of_occurs {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) {ir : Config} {fn : Function}
    (lookup : p.function ir.frame.function = .ok fn) {route : List Nat} {part : Stmt}
    (atPath : StmtAt route part fn.body) :
    ∃ stream : Stream image, ∃ ctx exits continuation fresh isolated before after,
      ContextAt p image ir ctx ∧
      (recipeStatement ctx route exits continuation part).run {fresh} = .ok ((), isolated) ∧
      stream.symbolic.items = before ++ isolated.items.reverse ++ after ∧
      ∀ node ∈ isolated.nodes, node ∈ stream.symbolic.nodes := by
  obtain ⟨stream, hs⟩ := static_stream h
  obtain ⟨fresh, output, before, after, lowered, hi, included, _⟩ := recipeProgram_member hs lookup
  obtain ⟨ctx, hctx, hframe⟩ := lowerFunction_context lookup lowered
  have fnEq : ctx.fn = fn := Except.ok.inj (hctx.2.2.2.1.symm.trans lookup)
  have frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [hctx.2.2.1, fnEq] using hframe
  have body := lowerFunction_contains_body ctx frame
    (by simpa only [hctx.2.1] using hctx.2.2.2.2.2.2.2.1) hctx.2.2.2.2.2.2.2.2
  have selected := statement_contains_substatement (whole := ctx.fn.body)
    (by simpa only [fnEq] using atPath) ctx []
    ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩ .endFunction
  have contained := containsStatement_trans selected body
  have run : (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn).run {fresh} = .ok ((), output) := by
    simpa only [hctx.1, hctx.2.1, hctx.2.2.1, fnEq] using function_run lowered
  unfold ContainsStatement at contained
  obtain ⟨exits, continuation, partFresh, isolated, partBefore, partAfter, hp, hitems, hnodes⟩ :=
    contained {fresh} () output run
  refine ⟨stream, ctx, exits, continuation, partFresh, isolated, before++partBefore,
    partAfter++after, hctx, ?_, ?_, ?_⟩
  · simpa only [List.nil_append] using hp
  · simp only [hi, hitems, List.append_assoc]
  · intro node member
    exact included node (hnodes node member)


#print axioms statement_of_occurs
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
