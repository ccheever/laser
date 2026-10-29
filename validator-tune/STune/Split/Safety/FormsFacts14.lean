import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked112 : siteChunk 112 = true := by decide +kernel
theorem siteChecked113 : siteChunk 113 = true := by decide +kernel
theorem siteChecked114 : siteChunk 114 = true := by decide +kernel
theorem siteChecked115 : siteChunk 115 = true := by decide +kernel
theorem siteChecked116 : siteChunk 116 = true := by decide +kernel
theorem siteChecked117 : siteChunk 117 = true := by decide +kernel
theorem siteChecked118 : siteChunk 118 = true := by decide +kernel
theorem siteChecked119 : siteChunk 119 = true := by decide +kernel
theorem rowChecked112 : rowChunk 112 = true := by decide +kernel
theorem rowChecked113 : rowChunk 113 = true := by decide +kernel
theorem rowChecked114 : rowChunk 114 = true := by decide +kernel
theorem rowChecked115 : rowChunk 115 = true := by decide +kernel
theorem rowChecked116 : rowChunk 116 = true := by decide +kernel
theorem rowChecked117 : rowChunk 117 = true := by decide +kernel
theorem rowChecked118 : rowChunk 118 = true := by decide +kernel
theorem rowChecked119 : rowChunk 119 = true := by decide +kernel

end STune.Split.Safety.Forms
