import SInline.Stage.LexerData

-- @ref LLP 0002.003#34-producers — the inline target is the actual existing recipe compiler's output.
namespace SInline
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes

def inlineRecipeImage : Image := Stage.lexerImage

end SInline
