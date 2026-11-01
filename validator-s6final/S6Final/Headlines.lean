import S6.Final
import Validator.S3
import S4Homes.Attempt
import S4Homes.Recipe.Headline
import S4V2R.V2.Headline
import S4V2R.Lite.Headline
import SInline.Complete
import SPromote.Headline
import SClean.Headline
import STune.Headline
import SShape.Headline
import SDscan.Split.Bridge.Headline
import Layout.Dscan.Proved
import Layout.Dscan.Integration.Image

-- @ref LLP 0002.003#4-sequence-gates-and-cost — instantiate S6 with each image's own unconditional headline.
namespace S6Final
open Validator.Lower.FragmentV1

theorem s3_source_refines : S6.Root.SourceRefines Validator.Lower.FragmentV1Alloc.lexerImage.toArtifact :=
  S6.source_refines _ Validator.S3.lexer_encoded_refines

theorem s4homes_source_refines : S6.Root.SourceRefines S4Homes.lexerImage.toArtifact :=
  S6.source_refines _ S4Homes.lexer_encoded_refines

theorem s4recipe_source_refines : S6.Root.SourceRefines S4Homes.Recipe.lexerImage.toArtifact :=
  S6.source_refines _ S4Homes.Recipe.lexer_encoded_refines

theorem s4lite_source_refines : S6.Root.SourceRefines S4V2R.Lite.liteRecipeImage.toArtifact :=
  S6.source_refines _ S4V2R.Lite.lexer_lite_recipe_refines

theorem s4v2_source_refines : S6.Root.SourceRefines S4V2R.V2.shapeRecipeImage.toArtifact :=
  S6.source_refines _ S4V2R.V2.lexer_shape_recipe_refines

theorem inline_source_refines : S6.Root.SourceRefines SInline.inlineRecipeImage.toArtifact :=
  S6.source_refines _ SInline.lexer_inline_recipe_refines

theorem promote_source_refines : S6.Root.SourceRefines SPromote.promotedImage.toArtifact :=
  S6.source_refines _ SPromote.lexer_promoted_refines

theorem clean_source_refines : S6.Root.SourceRefines SClean.cleanImage.toArtifact :=
  S6.source_refines _ SClean.lexer_clean_refines

theorem tune_source_refines : S6.Root.SourceRefines STune.tunedImage.toArtifact :=
  S6.source_refines _ STune.lexer_tuned_refines

theorem shape_source_refines : S6.Root.SourceRefines SShape.shapedImage.toArtifact :=
  S6.source_refines _ SShape.lexer_shaped_refines

-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — compose the closed direct-scan headline with the existing source theorem.
theorem dscan_source_refines : S6.Root.SourceRefines SDscan.dscanImage.toArtifact :=
  S6.source_refines _ SDscan.Split.Bridge.lexer_dscan_refines

-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — compose the measured layout image with S6 and pin its artifact boundary.
theorem layout_source_refines : S6.Root.SourceRefines Layout.Dscan.layoutImage.toArtifact :=
  S6.source_refines _ Layout.Dscan.lexer_layout_dscan_refines

end S6Final
