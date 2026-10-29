import SShape.Split.Values.MacroStatic
-- @ref LLP 0002.003#34-producers — bounded kernel check of the whole macro interface.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem macro_1 : ∀ band : Fin 9, macroStatic 1 band.val = true := by decide +kernel
end SShape.Split.Values.Checks
