import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked000 : siteChunk 0 = true := by decide +kernel
theorem siteChecked001 : siteChunk 1 = true := by decide +kernel
theorem siteChecked002 : siteChunk 2 = true := by decide +kernel
theorem siteChecked003 : siteChunk 3 = true := by decide +kernel
theorem siteChecked004 : siteChunk 4 = true := by decide +kernel
theorem siteChecked005 : siteChunk 5 = true := by decide +kernel
theorem siteChecked006 : siteChunk 6 = true := by decide +kernel
theorem siteChecked007 : siteChunk 7 = true := by decide +kernel
theorem rowChecked000 : rowChunk 0 = true := by decide +kernel
theorem rowChecked001 : rowChunk 1 = true := by decide +kernel
theorem rowChecked002 : rowChunk 2 = true := by decide +kernel
theorem rowChecked003 : rowChunk 3 = true := by decide +kernel
theorem rowChecked004 : rowChunk 4 = true := by decide +kernel
theorem rowChecked005 : rowChunk 5 = true := by decide +kernel
theorem rowChecked006 : rowChunk 6 = true := by decide +kernel
theorem rowChecked007 : rowChunk 7 = true := by decide +kernel

end STune.Split.Safety.Forms
