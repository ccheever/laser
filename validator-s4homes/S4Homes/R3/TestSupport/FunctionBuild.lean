import S4Homes.R3.TestSupport.StatementBuild

/-!
[observed] Configured transport of S3 `Simulation/Statements/FunctionBuild.lean`.
-- @ref LLP 0002.003#118-s4-the-route — retain exact configured syntax and reuse S3 source facts.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
attribute [local irreducible] expression statement

theorem tail_ingress (ctx : Context) : Tail (ingress ctx) := by
  unfold ingress
  repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_constant _ _
    | exact tail_emit _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))

end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
