import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked136 : siteChunk 136 = true := by decide +kernel
theorem siteChecked137 : siteChunk 137 = true := by decide +kernel
theorem siteChecked138 : siteChunk 138 = true := by decide +kernel
theorem siteChecked139 : siteChunk 139 = true := by decide +kernel
theorem siteChecked140 : siteChunk 140 = true := by decide +kernel

end STune.Split.Safety.Forms
