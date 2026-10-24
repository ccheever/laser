import Laser.Eval
open Lean
namespace Laser.Observe

/-- The portable projection of Pilot test records: host messages, locations,
heap identities, and trace bookkeeping are excluded. Assertion evidence is
its predicate value, or its two top-level strict binary operands, once each. -/
def verdict (p : Program) (t : Test) (revision : String) : Json := Id.run do
  let (outcome, state) := ((eval 1000000 p t.body).run).run {}
  let resources := state.assertionResources.getD state.resources
  let isOpen := fun id => !(resources[id]?.map (·.closed)).getD true
  let (status, code, values) := match outcome with
    | .ok (.variant "Result" 1 _ _) | .error (.ret (.variant "Result" 1 _ _)) => ("failed", Json.null, [])
    | .ok _ | .error (.ret _) => ("passed", Json.null, [])
    | .error (.checkedFailure t vs) => ("trap", toJson t.code, valuesJson isOpen vs)
    | .error (.failed vs) => ("failed", toJson "E_ASSERT_FAILED", valuesJson isOpen vs)
    | .error (.trap t) => ("trap", toJson t.code, [])
    | .error (.unknown why) => ("unknown", toJson why, [])
    | .error (.invalid why) => ("invalid", toJson why, [])
    | _ => ("invalid", toJson "control flow escaped test", [])
  return Json.mkObj [("kind", toJson "test"), ("revision", toJson revision),
    ("name", toJson t.name), ("status", toJson status), ("code", code), ("values", toJson values), ("resources", toJson (state.resourceTrace.map fun (action, id) => Json.mkObj [("action", toJson action), ("resource", toJson id)]))]

def run (p : Program) (revision : String) : List Json := p.tests.map (verdict p · revision)

def print (p : Program) (revision : String) : IO Unit :=
  p.tests.forM (fun t => IO.println (verdict p t revision).compress)
end Laser.Observe
