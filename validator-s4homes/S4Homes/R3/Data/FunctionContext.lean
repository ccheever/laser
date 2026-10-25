import S4Homes.R3.Functions

/-!
[observed] S3's context inversion after adding the configured options field.
-- @ref LLP 0002.003#34-producers — recover the actual configured function context.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Data
open Showcase.FragmentV1 FragmentV1Alloc
set_option backward.isDefEq.respectTransparency false

theorem lowerFunction_context {p : Program} {image : Image} {ir : Config} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (lookup : p.function ir.frame.function = .ok fn)
    (lowered : lowerFunctionState nozeroWide p image.allocation fn fresh = .ok output) :
    ∃ ctx, ContextAt p image ir ctx ∧
      image.allocation.frames.find? (·.function == fn.name) = some ctx.frame := by
  have fnName := (Simulation.Frames.lookup_function lookup).2
  cases hr : (lowerFunction nozeroWide p image.allocation fn).run {fresh} with
  | error e => simp [lowerFunctionState, hr, bind, Except.bind] at lowered
  | ok pair =>
    rcases pair with ⟨result, state⟩
    unfold lowerFunction at hr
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
      refine ⟨⟨nozeroWide, p, image.allocation, fn, frame, types,
        frame.homes.foldl (fun map h => map.insert h.name h) {}⟩,
        ⟨rfl, rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some hfind,
          frameName.trans fnName, static, rfl⟩, rfl⟩


end Validator.Lower.FragmentV1.S4Homes.R3.Data
