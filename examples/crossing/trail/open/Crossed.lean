-- @ref LLP 0049.017.011#checking-the-consumer-once
import FirAccept
namespace Trial
open ArmBlock Trail.Feed.Charge Fir.Trail Fir.Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

-- Keep the writer, caller address and both targets fixed. Follow the
-- entire actual writer from entry on each path, including publication.
def crossed (x : Nat) (s : State) :=
  (register 7).test x s && !(register 6).test x s && s.r 6 == 0

theorem normalExit : Wide.checkWith (crossed answer)
    writer.words answer log env 0 args [] = true := by decide +kernel

theorem rejectedExit : Wide.checkWith (crossed 18446744073709551615)
    writer.words 18446744073709551615 [] invalidEnv 0 invalidArgs [] = true := by decide +kernel

theorem wrongMove :
    caller.checked linkedEntries = true ∧
    {caller with ops := caller.ops.set 5 (.move 2 6)}.checked linkedEntries = false := by
  decide +kernel

#print axioms normalExit
#print axioms rejectedExit
#print axioms wrongMove
end Trial
