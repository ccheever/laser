import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked008 : siteChunk 8 = true := by decide +kernel
theorem siteChecked009 : siteChunk 9 = true := by decide +kernel
theorem siteChecked010 : siteChunk 10 = true := by decide +kernel
theorem siteChecked011 : siteChunk 11 = true := by decide +kernel
theorem siteChecked012 : siteChunk 12 = true := by decide +kernel
theorem siteChecked013 : siteChunk 13 = true := by decide +kernel
theorem siteChecked014 : siteChunk 14 = true := by decide +kernel
theorem siteChecked015 : siteChunk 15 = true := by decide +kernel
theorem rowChecked008 : rowChunk 8 = true := by decide +kernel
theorem rowChecked009 : rowChunk 9 = true := by decide +kernel
theorem rowChecked010 : rowChunk 10 = true := by decide +kernel
theorem rowChecked011 : rowChunk 11 = true := by decide +kernel
theorem rowChecked012 : rowChunk 12 = true := by decide +kernel
theorem rowChecked013 : rowChunk 13 = true := by decide +kernel
theorem rowChecked014 : rowChunk 14 = true := by decide +kernel
theorem rowChecked015 : rowChunk 15 = true := by decide +kernel

end STune.Split.Safety.Forms
