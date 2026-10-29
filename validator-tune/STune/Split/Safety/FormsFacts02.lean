import STune.Split.Safety.Forms

-- @ref LLP 0002.003#34-producers — kernel-check operand and scalar-demand forms.
namespace STune.Split.Safety.Forms
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem siteChecked016 : siteChunk 16 = true := by decide +kernel
theorem siteChecked017 : siteChunk 17 = true := by decide +kernel
theorem siteChecked018 : siteChunk 18 = true := by decide +kernel
theorem siteChecked019 : siteChunk 19 = true := by decide +kernel
theorem siteChecked020 : siteChunk 20 = true := by decide +kernel
theorem siteChecked021 : siteChunk 21 = true := by decide +kernel
theorem siteChecked022 : siteChunk 22 = true := by decide +kernel
theorem siteChecked023 : siteChunk 23 = true := by decide +kernel
theorem rowChecked016 : rowChunk 16 = true := by decide +kernel
theorem rowChecked017 : rowChunk 17 = true := by decide +kernel
theorem rowChecked018 : rowChunk 18 = true := by decide +kernel
theorem rowChecked019 : rowChunk 19 = true := by decide +kernel
theorem rowChecked020 : rowChunk 20 = true := by decide +kernel
theorem rowChecked021 : rowChunk 21 = true := by decide +kernel
theorem rowChecked022 : rowChunk 22 = true := by decide +kernel
theorem rowChecked023 : rowChunk 23 = true := by decide +kernel

end STune.Split.Safety.Forms
