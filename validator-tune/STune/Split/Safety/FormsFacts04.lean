import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked032 : siteChunk 32 = true := by decide +kernel
theorem siteChecked033 : siteChunk 33 = true := by decide +kernel
theorem siteChecked034 : siteChunk 34 = true := by decide +kernel
theorem siteChecked035 : siteChunk 35 = true := by decide +kernel
theorem siteChecked036 : siteChunk 36 = true := by decide +kernel
theorem siteChecked037 : siteChunk 37 = true := by decide +kernel
theorem siteChecked038 : siteChunk 38 = true := by decide +kernel
theorem siteChecked039 : siteChunk 39 = true := by decide +kernel
theorem rowChecked032 : rowChunk 32 = true := by decide +kernel
theorem rowChecked033 : rowChunk 33 = true := by decide +kernel
theorem rowChecked034 : rowChunk 34 = true := by decide +kernel
theorem rowChecked035 : rowChunk 35 = true := by decide +kernel
theorem rowChecked036 : rowChunk 36 = true := by decide +kernel
theorem rowChecked037 : rowChunk 37 = true := by decide +kernel
theorem rowChecked038 : rowChunk 38 = true := by decide +kernel
theorem rowChecked039 : rowChunk 39 = true := by decide +kernel

end STune.Split.Safety.Forms
