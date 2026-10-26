import S4V2R.V2.DeployedImage
import Validator.Lower.FragmentV1Encode.Export

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — export the exact conditional headline image, including pool and padding.
namespace S4V2R.V2.DeployExport
open Validator Lower.FragmentV1

def write (root : System.FilePath) : IO Unit := do
  let image := S4V2R.V2.shapeRecipeImage
  unless image.words == S4V2R.V2.Stage.lexerImage.words && image.words.length == 8324 do
    throw (IO.userError "s4v2 actual image differs from its checked snapshot")
  Encode.exportImage image root (root / "showcase/lexer/arm-d/image/s4v2")

end S4V2R.V2.DeployExport
