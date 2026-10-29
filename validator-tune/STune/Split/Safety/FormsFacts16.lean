import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked128 : siteChunk 128 = true := by decide +kernel
theorem siteChecked129 : siteChunk 129 = true := by decide +kernel
theorem siteChecked130 : siteChunk 130 = true := by decide +kernel
theorem siteChecked131 : siteChunk 131 = true := by decide +kernel
theorem siteChecked132 : siteChunk 132 = true := by decide +kernel
theorem siteChecked133 : siteChunk 133 = true := by decide +kernel
theorem siteChecked134 : siteChunk 134 = true := by decide +kernel
theorem siteChecked135 : siteChunk 135 = true := by decide +kernel
theorem rowChecked128 : rowChunk 128 = true := by decide +kernel
theorem rowChecked129 : rowChunk 129 = true := by decide +kernel
theorem rowChecked130 : rowChunk 130 = true := by decide +kernel
theorem rowChecked131 : rowChunk 131 = true := by decide +kernel
theorem rowChecked132 : rowChunk 132 = true := by decide +kernel
theorem rowChecked133 : rowChunk 133 = true := by decide +kernel
theorem rowChecked134 : rowChunk 134 = true := by decide +kernel

end STune.Split.Safety.Forms
