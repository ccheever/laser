import SClean.BlockData

/-! [observed] Kernel size pin for the untrusted block quotation.
-- @ref LLP 0002.003#34-producers — bound the complete concrete certificate.
-/
namespace SClean.BlockCount
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem count : BlockData.blocks.size = 901 := by decide +kernel
end SClean.BlockCount
