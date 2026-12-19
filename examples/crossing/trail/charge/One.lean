-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Facts
namespace Trail.Feed.Charge
open ArmBlock Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

-- A real alternative for the unknown reject arm in Guards.lean.
-- Preserve a readable first word, so even a temporary load is modeled.
theorem nonzeroReject :
    (let e : Env := ⟨writer.origin,env.read,12288⟩
     Wide.checkWith (fun u => W (u.r 6) == 1) writer.words 18446744073709551615 []
       e 0 invalidArgs [] = true ∧
     let m := (Wide.publish e 18446744073709551615).read
     let fare := fun n price => Trace.seek reader.words Wide.exit (Wide.returned reader.words price)
       128 true ⟨reader.origin,m,12296⟩ 0 (fareArgs.set 2 n |>.set 3 12296) []
     -- The untouched first word in env is 111.
     fare 1 112 = true ∧ fare 4294967295 4294967295 = true) := by
  decide +kernel

#print axioms nonzeroReject
end Trail.Feed.Charge
