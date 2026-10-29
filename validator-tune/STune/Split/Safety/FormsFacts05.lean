import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked040 : siteChunk 40 = true := by decide +kernel
theorem siteChecked041 : siteChunk 41 = true := by decide +kernel
theorem siteChecked042 : siteChunk 42 = true := by decide +kernel
theorem siteChecked043 : siteChunk 43 = true := by decide +kernel
theorem siteChecked044 : siteChunk 44 = true := by decide +kernel
theorem siteChecked045 : siteChunk 45 = true := by decide +kernel
theorem siteChecked046 : siteChunk 46 = true := by decide +kernel
theorem siteChecked047 : siteChunk 47 = true := by decide +kernel
theorem rowChecked040 : rowChunk 40 = true := by decide +kernel
theorem rowChecked041 : rowChunk 41 = true := by decide +kernel
theorem rowChecked042 : rowChunk 42 = true := by decide +kernel
theorem rowChecked043 : rowChunk 43 = true := by decide +kernel
theorem rowChecked044 : rowChunk 44 = true := by decide +kernel
theorem rowChecked045 : rowChunk 45 = true := by decide +kernel
theorem rowChecked046 : rowChunk 46 = true := by decide +kernel
theorem rowChecked047 : rowChunk 47 = true := by decide +kernel

end STune.Split.Safety.Forms
