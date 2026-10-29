import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked056 : siteChunk 56 = true := by decide +kernel
theorem siteChecked057 : siteChunk 57 = true := by decide +kernel
theorem siteChecked058 : siteChunk 58 = true := by decide +kernel
theorem siteChecked059 : siteChunk 59 = true := by decide +kernel
theorem siteChecked060 : siteChunk 60 = true := by decide +kernel
theorem siteChecked061 : siteChunk 61 = true := by decide +kernel
theorem siteChecked062 : siteChunk 62 = true := by decide +kernel
theorem siteChecked063 : siteChunk 63 = true := by decide +kernel
theorem rowChecked056 : rowChunk 56 = true := by decide +kernel
theorem rowChecked057 : rowChunk 57 = true := by decide +kernel
theorem rowChecked058 : rowChunk 58 = true := by decide +kernel
theorem rowChecked059 : rowChunk 59 = true := by decide +kernel
theorem rowChecked060 : rowChunk 60 = true := by decide +kernel
theorem rowChecked061 : rowChunk 61 = true := by decide +kernel
theorem rowChecked062 : rowChunk 62 = true := by decide +kernel
theorem rowChecked063 : rowChunk 63 = true := by decide +kernel

end STune.Split.Safety.Forms
