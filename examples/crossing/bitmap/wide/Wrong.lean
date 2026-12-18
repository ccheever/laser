-- Evaluate the deliberately wrong caller on an all-opposite image.
import Entry

namespace Laser.Machine.Caller
private def size := 16384
private def black : List Word := List.replicate size (0#64)
private def white : List Word := List.replicate size (BitVec.allOnes 64)

#guard (white.map (ones 64)).sum == 64*size
#guard entry0 (applyBlock portable) (size/8+1) black white == some (0#64)
#guard entry0 (applyBlock machine) (size/8+1) black white == some (0#64)
end Laser.Machine.Caller
