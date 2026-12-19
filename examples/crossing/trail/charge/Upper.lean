-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Facts
namespace Trail.Feed.Charge
open ArmBlock Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

-- The rejection cell has both halves set, x6 only the low half.
theorem changedHigh :
    (Wide.publish invalidEnv 18446744073709551615).read (invalidEnv.output+4) = some 4294967295 ∧
    Wide.checkWith (fun u => u.r 6 == 4294967295) writer.words 18446744073709551615 []
      invalidEnv 0 invalidArgs [] = true := by decide +kernel

#print axioms changedHigh
end Trail.Feed.Charge
