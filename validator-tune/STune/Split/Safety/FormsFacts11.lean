import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked088 : siteChunk 88 = true := by decide +kernel
theorem siteChecked089 : siteChunk 89 = true := by decide +kernel
theorem siteChecked090 : siteChunk 90 = true := by decide +kernel
theorem siteChecked091 : siteChunk 91 = true := by decide +kernel
theorem siteChecked092 : siteChunk 92 = true := by decide +kernel
theorem siteChecked093 : siteChunk 93 = true := by decide +kernel
theorem siteChecked094 : siteChunk 94 = true := by decide +kernel
theorem siteChecked095 : siteChunk 95 = true := by decide +kernel
theorem rowChecked088 : rowChunk 88 = true := by decide +kernel
theorem rowChecked089 : rowChunk 89 = true := by decide +kernel
theorem rowChecked090 : rowChunk 90 = true := by decide +kernel
theorem rowChecked091 : rowChunk 91 = true := by decide +kernel
theorem rowChecked092 : rowChunk 92 = true := by decide +kernel
theorem rowChecked093 : rowChunk 93 = true := by decide +kernel
theorem rowChecked094 : rowChunk 94 = true := by decide +kernel
theorem rowChecked095 : rowChunk 95 = true := by decide +kernel

end STune.Split.Safety.Forms
