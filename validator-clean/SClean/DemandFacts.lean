import SClean.DemandFacts00
import SClean.DemandFacts01
import SClean.DemandFacts02
import SClean.DemandFacts03
import SClean.DemandFacts04
import SClean.DemandFacts05
import SClean.DemandFacts06
import SClean.DemandFacts07
import SClean.DemandFacts08
import SClean.BlockCount

namespace SClean.DemandFacts
-- @ref LLP 0002.003#34-producers — check demand graph metadata and every source row chunk.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frames : Demand.framesCheck = true := by decide +kernel
theorem row_chunks : Demand.proposal.rows.size = 135 := by decide +kernel
theorem block_count : BlockData.blocks.size = 901 := BlockCount.count

end SClean.DemandFacts
