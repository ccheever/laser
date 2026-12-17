-- @ref LLP 0049.012.003#assessment — run only on the two deliberately
-- changed callers from experiment.py. The individual block proofs pass.
namespace Laser.Machine.Caller

private def oneBit : List Word := [0,0,0,1,0,0,0,0]
private def oddTail : List Word := List.replicate 124 0

#guard entry0 (applyBlock portable) 2 oneBit == some 1
#guard entry2 (applyBlock portable) 2 oneBit == some 0
#guard entry0 (applyBlock portable) 16 oddTail == some 0
#guard entry1 (applyBlock portable) 16 oddTail == none
end Laser.Machine.Caller
