-- @ref LLP 0049.017.011#reusing-a-loop-before-linking
-- Only a source, an executable fragment and the original label map.
-- There is no linked address, frame, caller, ABI or entry theorem.
namespace Trail
open ArmBlock Laser.Portable

structure Body where
  source : Definition
  words : ArmBlock.Words
  location? : String → Option Nat

def locate := position? Laser.Dispatch.words Laser.Dispatch.labels machineLabels

def writer : Body :=
  let first := (locate "test").get (by decide +kernel)
  let last := (locate "done").get (by decide +kernel) + 1
  ⟨primary,Fragment.slice Laser.Dispatch.words first last,locate⟩

-- This is the local prerequisite for installation. The linked
-- proof separately supplies positions, live state and the continuation.
def matchesBody (source : Definition) (ws : ArmBlock.Words) :=
  source = writer.source ∧ Fragment.fits writer.words ws = true

end Trail
