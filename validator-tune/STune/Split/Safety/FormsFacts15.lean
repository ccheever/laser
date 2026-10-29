import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked120 : siteChunk 120 = true := by decide +kernel
theorem siteChecked121 : siteChunk 121 = true := by decide +kernel
theorem siteChecked122 : siteChunk 122 = true := by decide +kernel
theorem siteChecked123 : siteChunk 123 = true := by decide +kernel
theorem siteChecked124 : siteChunk 124 = true := by decide +kernel
theorem siteChecked125 : siteChunk 125 = true := by decide +kernel
theorem siteChecked126 : siteChunk 126 = true := by decide +kernel
theorem siteChecked127 : siteChunk 127 = true := by decide +kernel
theorem rowChecked120 : rowChunk 120 = true := by decide +kernel
theorem rowChecked121 : rowChunk 121 = true := by decide +kernel
theorem rowChecked122 : rowChunk 122 = true := by decide +kernel
theorem rowChecked123 : rowChunk 123 = true := by decide +kernel
theorem rowChecked124 : rowChunk 124 = true := by decide +kernel
theorem rowChecked125 : rowChunk 125 = true := by decide +kernel
theorem rowChecked126 : rowChunk 126 = true := by decide +kernel
theorem rowChecked127 : rowChunk 127 = true := by decide +kernel

end STune.Split.Safety.Forms
