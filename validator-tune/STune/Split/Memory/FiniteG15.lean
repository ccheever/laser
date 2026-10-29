import STune.Split.Memory.Metadata

-- @ref LLP 0002.003#34-producers — bounded kernel checks of every memory replay block.
namespace STune.Split.Memory.Metadata
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk_240 : chunk 240 = true := by decide +kernel
end STune.Split.Memory.Metadata
