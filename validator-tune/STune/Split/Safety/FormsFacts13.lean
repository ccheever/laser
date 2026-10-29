import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked104 : siteChunk 104 = true := by decide +kernel
theorem siteChecked105 : siteChunk 105 = true := by decide +kernel
theorem siteChecked106 : siteChunk 106 = true := by decide +kernel
theorem siteChecked107 : siteChunk 107 = true := by decide +kernel
theorem siteChecked108 : siteChunk 108 = true := by decide +kernel
theorem siteChecked109 : siteChunk 109 = true := by decide +kernel
theorem siteChecked110 : siteChunk 110 = true := by decide +kernel
theorem siteChecked111 : siteChunk 111 = true := by decide +kernel
theorem rowChecked104 : rowChunk 104 = true := by decide +kernel
theorem rowChecked105 : rowChunk 105 = true := by decide +kernel
theorem rowChecked106 : rowChunk 106 = true := by decide +kernel
theorem rowChecked107 : rowChunk 107 = true := by decide +kernel
theorem rowChecked108 : rowChunk 108 = true := by decide +kernel
theorem rowChecked109 : rowChunk 109 = true := by decide +kernel
theorem rowChecked110 : rowChunk 110 = true := by decide +kernel
theorem rowChecked111 : rowChunk 111 = true := by decide +kernel

end STune.Split.Safety.Forms
