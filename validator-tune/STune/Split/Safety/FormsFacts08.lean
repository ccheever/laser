import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked064 : siteChunk 64 = true := by decide +kernel
theorem siteChecked065 : siteChunk 65 = true := by decide +kernel
theorem siteChecked066 : siteChunk 66 = true := by decide +kernel
theorem siteChecked067 : siteChunk 67 = true := by decide +kernel
theorem siteChecked068 : siteChunk 68 = true := by decide +kernel
theorem siteChecked069 : siteChunk 69 = true := by decide +kernel
theorem siteChecked070 : siteChunk 70 = true := by decide +kernel
theorem siteChecked071 : siteChunk 71 = true := by decide +kernel
theorem rowChecked064 : rowChunk 64 = true := by decide +kernel
theorem rowChecked065 : rowChunk 65 = true := by decide +kernel
theorem rowChecked066 : rowChunk 66 = true := by decide +kernel
theorem rowChecked067 : rowChunk 67 = true := by decide +kernel
theorem rowChecked068 : rowChunk 68 = true := by decide +kernel
theorem rowChecked069 : rowChunk 69 = true := by decide +kernel
theorem rowChecked070 : rowChunk 70 = true := by decide +kernel
theorem rowChecked071 : rowChunk 71 = true := by decide +kernel

end STune.Split.Safety.Forms
