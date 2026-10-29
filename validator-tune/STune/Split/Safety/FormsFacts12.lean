import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked096 : siteChunk 96 = true := by decide +kernel
theorem siteChecked097 : siteChunk 97 = true := by decide +kernel
theorem siteChecked098 : siteChunk 98 = true := by decide +kernel
theorem siteChecked099 : siteChunk 99 = true := by decide +kernel
theorem siteChecked100 : siteChunk 100 = true := by decide +kernel
theorem siteChecked101 : siteChunk 101 = true := by decide +kernel
theorem siteChecked102 : siteChunk 102 = true := by decide +kernel
theorem siteChecked103 : siteChunk 103 = true := by decide +kernel
theorem rowChecked096 : rowChunk 96 = true := by decide +kernel
theorem rowChecked097 : rowChunk 97 = true := by decide +kernel
theorem rowChecked098 : rowChunk 98 = true := by decide +kernel
theorem rowChecked099 : rowChunk 99 = true := by decide +kernel
theorem rowChecked100 : rowChunk 100 = true := by decide +kernel
theorem rowChecked101 : rowChunk 101 = true := by decide +kernel
theorem rowChecked102 : rowChunk 102 = true := by decide +kernel
theorem rowChecked103 : rowChunk 103 = true := by decide +kernel

end STune.Split.Safety.Forms
