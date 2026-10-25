import S4Homes.R3.Contracts
import Validator.Lower.FragmentV1.Simulation.Statements.Context

/-!
[observed] Successful configured compilation passes the explicit loop-preparation
guard. Recover its syntactic support for every function, including one selected
by an arbitrary active frame; no legacy lowering certificate is assumed.
-- @ref LLP 0002.003#118-s4-the-route — reuse S3's nearest-loop routing under the configured compiler guard.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1
open Simulation.Statements (bind_ok function_lookup)
set_option backward.isDefEq.respectTransparency false

theorem compiled_loop_preparations_supported {options : LoweringOptions}
    {p : Program} {candidate : AllocationCandidate} {image : Image}
    (compiled : (compiler options).compile_with p candidate = .ok image) :
    p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) = true := by
  have valid := ((placementSound options).1 _ _ _ compiled).1
  change Encode.compileWith FragmentV1Alloc.check (S4Homes.emitImage options) p candidate = .ok image at compiled
  unfold Encode.compileWith at compiled
  rw [valid] at compiled
  obtain ⟨_, _, run⟩ := (bind_ok _ _ _).mp compiled
  obtain ⟨_, emitted, _⟩ := (bind_ok _ _ _).mp run
  unfold S4Homes.emitImage at emitted
  obtain ⟨_, raw, _⟩ := (bind_ok _ _ _).mp emitted
  cases prep : p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) with
  | true => rfl
  | false =>
    unfold S4Homes.emitImageRaw at raw
    cases entry : decide (EntryShape p) <;>
      cases lanes : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) <;>
      simp only [entry, lanes, prep, Bool.not_true, Bool.not_false, Bool.false_eq_true,
        ite_true, ite_false, bind, Except.bind] at raw
    all_goals cases raw

theorem function_loop_preparations_supported {p : Program} {candidate : AllocationCandidate}
    {image : Image} (h : R3.Static p candidate image) {name : Name} {fn : Function}
    (lookup : p.function name = .ok fn) :
    Certificate.loopPreparationsSupported fn.body = true :=
  List.all_eq_true.mp (compiled_loop_preparations_supported h.compiled) fn
    (function_lookup lookup).1

#print axioms compiled_loop_preparations_supported
#print axioms function_loop_preparations_supported
end Validator.Lower.FragmentV1.S4Homes.R3.Control
