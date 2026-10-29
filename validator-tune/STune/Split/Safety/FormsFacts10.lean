import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked080 : siteChunk 80 = true := by decide +kernel
theorem siteChecked081 : siteChunk 81 = true := by decide +kernel
theorem siteChecked082 : siteChunk 82 = true := by decide +kernel
theorem siteChecked083 : siteChunk 83 = true := by decide +kernel
theorem siteChecked084 : siteChunk 84 = true := by decide +kernel
theorem siteChecked085 : siteChunk 85 = true := by decide +kernel
theorem siteChecked086 : siteChunk 86 = true := by decide +kernel
theorem siteChecked087 : siteChunk 87 = true := by decide +kernel
theorem rowChecked080 : rowChunk 80 = true := by decide +kernel
theorem rowChecked081 : rowChunk 81 = true := by decide +kernel
theorem rowChecked082 : rowChunk 82 = true := by decide +kernel
theorem rowChecked083 : rowChunk 83 = true := by decide +kernel
theorem rowChecked084 : rowChunk 84 = true := by decide +kernel
theorem rowChecked085 : rowChunk 85 = true := by decide +kernel
theorem rowChecked086 : rowChunk 86 = true := by decide +kernel
theorem rowChecked087 : rowChunk 87 = true := by decide +kernel

end STune.Split.Safety.Forms
