import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked024 : siteChunk 24 = true := by decide +kernel
theorem siteChecked025 : siteChunk 25 = true := by decide +kernel
theorem siteChecked026 : siteChunk 26 = true := by decide +kernel
theorem siteChecked027 : siteChunk 27 = true := by decide +kernel
theorem siteChecked028 : siteChunk 28 = true := by decide +kernel
theorem siteChecked029 : siteChunk 29 = true := by decide +kernel
theorem siteChecked030 : siteChunk 30 = true := by decide +kernel
theorem siteChecked031 : siteChunk 31 = true := by decide +kernel
theorem rowChecked024 : rowChunk 24 = true := by decide +kernel
theorem rowChecked025 : rowChunk 25 = true := by decide +kernel
theorem rowChecked026 : rowChunk 26 = true := by decide +kernel
theorem rowChecked027 : rowChunk 27 = true := by decide +kernel
theorem rowChecked028 : rowChunk 28 = true := by decide +kernel
theorem rowChecked029 : rowChunk 29 = true := by decide +kernel
theorem rowChecked030 : rowChunk 30 = true := by decide +kernel
theorem rowChecked031 : rowChunk 31 = true := by decide +kernel

end STune.Split.Safety.Forms
