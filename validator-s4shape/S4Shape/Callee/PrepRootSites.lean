import S4Shape.Callee.PrepScanObstruction
import S4Shape.Callee.Lite

/-!
[observed] Prepared calls pin the actual callee function name. The former
root/cell mismatch contradiction is retired after separating their identities.
-- @ref LLP 0002.003#118-s4-the-route — show why root CallSites needs the shared root/cell interface repair.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem preparedPair_frozen_function (setup : PreparedPair q fn vn P c d)
    (first : step lexerS3 c = .next entered) : entered.frame.function = fn.name := by
  have same := Transition.next.inj (first.symm.trans setup.frozen.step)
  exact (congrArg (fun c : Config => c.frame.function) same).trans setup.entry.entries.frozenReady.1

-- The old no_root_callSites_of_scan_mismatch is retired with the root map.
#print axioms preparedPair_frozen_function
end S4Shape.Callee
