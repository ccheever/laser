
-- @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
-- Keep this third layout a genuine transfer between different PCs.
namespace OtherLoop
theorem moved :
    Trail.Feed.firstPC ≠ ElmLoop.Trail.Feed.firstPC ∧
    Trail.Feed.publishPC ≠ ElmLoop.Trail.Feed.publishPC := by decide +kernel
open ArmBlock
set_option maxRecDepth 16384
set_option maxHeartbeats 12000000
def atLabel (name : String) := (Trail.writer.location? name).getD 0
def accepts (ws : Words) :=
  Fragment.route ElmLoop.Trail.writer.words ws ElmLoop.Trail.Feed.firstPC
    Trail.Feed.firstPC ElmLoop.Trail.Feed.publishPC Trail.Feed.publishPC

-- Check each altered instruction and its destination in the new layout.
-- Reverse CBNZ, omit the first cancellation edit, or let stale flags
-- choose the successor after the non-flag-setting ADD in once.
theorem refusals :
    let ws := Trail.writer.words
    let test := atLabel "compare" - 1
    let store := atLabel "pair" + 2
    let jump := atLabel "once" + 1
    let flipped := ws.set test 0x340000c4
    let missing := ws.set store 0xd503201f
    let stale := ws.set jump 0x54fffce0
    fetch ws test = some (.nonzero 4 (atLabel "once")) ∧
    fetch flipped test = some (.zero 4 (atLabel "once")) ∧
    fetch ws store = some (.storePost 7 9 (.plus 0)) ∧
    fetch missing store = some (.act .nop) ∧
    fetch ws jump = some (.jump (atLabel "hot")) ∧
    fetch stale jump = some (.branch .eq (atLabel "hot")) ∧
    accepts flipped = false ∧ accepts missing = false ∧ accepts stale = false := by
  decide +kernel

#print axioms refusals
#print axioms moved
end OtherLoop
