import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked072 : siteChunk 72 = true := by decide +kernel
theorem siteChecked073 : siteChunk 73 = true := by decide +kernel
theorem siteChecked074 : siteChunk 74 = true := by decide +kernel
theorem siteChecked075 : siteChunk 75 = true := by decide +kernel
theorem siteChecked076 : siteChunk 76 = true := by decide +kernel
theorem siteChecked077 : siteChunk 77 = true := by decide +kernel
theorem siteChecked078 : siteChunk 78 = true := by decide +kernel
theorem siteChecked079 : siteChunk 79 = true := by decide +kernel
theorem rowChecked072 : rowChunk 72 = true := by decide +kernel
theorem rowChecked073 : rowChunk 73 = true := by decide +kernel
theorem rowChecked074 : rowChunk 74 = true := by decide +kernel
theorem rowChecked075 : rowChunk 75 = true := by decide +kernel
theorem rowChecked076 : rowChunk 76 = true := by decide +kernel
theorem rowChecked077 : rowChunk 77 = true := by decide +kernel
theorem rowChecked078 : rowChunk 78 = true := by decide +kernel
theorem rowChecked079 : rowChunk 79 = true := by decide +kernel

end STune.Split.Safety.Forms
