import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked048 : siteChunk 48 = true := by decide +kernel
theorem siteChecked049 : siteChunk 49 = true := by decide +kernel
theorem siteChecked050 : siteChunk 50 = true := by decide +kernel
theorem siteChecked051 : siteChunk 51 = true := by decide +kernel
theorem siteChecked052 : siteChunk 52 = true := by decide +kernel
theorem siteChecked053 : siteChunk 53 = true := by decide +kernel
theorem siteChecked054 : siteChunk 54 = true := by decide +kernel
theorem siteChecked055 : siteChunk 55 = true := by decide +kernel
theorem rowChecked048 : rowChunk 48 = true := by decide +kernel
theorem rowChecked049 : rowChunk 49 = true := by decide +kernel
theorem rowChecked050 : rowChunk 50 = true := by decide +kernel
theorem rowChecked051 : rowChunk 51 = true := by decide +kernel
theorem rowChecked052 : rowChunk 52 = true := by decide +kernel
theorem rowChecked053 : rowChunk 53 = true := by decide +kernel
theorem rowChecked054 : rowChunk 54 = true := by decide +kernel
theorem rowChecked055 : rowChunk 55 = true := by decide +kernel

end STune.Split.Safety.Forms
