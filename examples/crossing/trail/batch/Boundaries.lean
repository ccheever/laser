-- @ref LLP 0049.017.011#reusing-a-loop-before-linking
import Controls
import FirAccept
namespace Difference
open ArmBlock Fragment
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

-- A proof can be reused at either placement and with either carrier.
-- The other store schedule and all single-word controls must fail.
abbrev left := ElmLoop.Trail.writer.words
abbrev right := FirLoop.Trail.writer.words

theorem changed :
    fits left Fir.Trail.writer.words = false ∧ fits right Elm.Trail.writer.words = false ∧
    (changedFeed.all fun ws => !fits left ws) = true ∧
    (changedRefill.all fun ws => !fits right ws) = true := by decide +kernel

-- Neither a missing cut nor an early return there is acceptable.
-- An entry change is invisible to this proof. Check that the missing
-- prefix cannot be fetched and the published result can still differ.
theorem boundary :
    let ws := Fir.Trail.writer.words
    let k := Fir.Trail.Feed.publishPC
    fits right (ws.take k) = false ∧
    fits right (ws.set k 0xd65f03c0) = false ∧
    fetch right 0 = none ∧ fits right (ws.set 0 0xd65f03c0) = true ∧
    Wide.checkWith (fun _ => true) (ws.set 0 0xd65f03c0)
      Fir.Trail.answer Fir.Trail.log Fir.Trail.env 0 Fir.Trail.args [] = false := by
  decide +kernel

-- Overwrite the carrier after publication. The ordinary return and
-- the ordered log still match. Only the stronger demand exposes it.
-- K moves the invalid label one word later, to the old badPC. Check
-- both branch targets and the unchanged observable rejection.
theorem delivery :
    let wrong := wrongDelivery
    let reject := 18446744073709551615
    let check := fun post => Wide.checkWith post wrong Fir.Trail.answer
      Fir.Trail.log Fir.Trail.env 0 Fir.Trail.args []
    fits right wrong = true ∧ check (fun _ => true) = true ∧
    check (Fir.delivery.test Fir.Trail.answer) = false ∧
    wrong.length = Fir.Trail.writer.words.length + 1 ∧
    fetch wrong 1 = some (.branch .hi Fir.Trail.Feed.badPC) ∧
    fetch wrong 3 = some (.branch .hi Fir.Trail.Feed.badPC) ∧
    Wide.checkWith (Fir.delivery.test reject) wrong reject [] Fir.Trail.invalidEnv
      0 Fir.Trail.invalidArgs [] = true := by decide +kernel

#print axioms delivery
#print axioms changed
#print axioms boundary
end Difference
