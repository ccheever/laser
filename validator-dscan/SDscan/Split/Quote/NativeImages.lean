import SDscan.ImageCheck

/-! [observed] Compare the native diagnostic inputs with the exact cumulative
stage-2/stage-3 literals. The experiment named dscan-quote is quote-only over
shape, so its filename alone does not identify the cumulative third stage.
This IO check supplies no proof of execution or refinement.
-- @ref LLP 0002.003#34-producers — identify the exact bytes used by the diagnostic campaign.
-/
namespace SDscan.Split.Quote
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

#eval show IO Unit from do
  let source ← IO.FS.readBinFile "../showcase/lexer/arm-d/experiments/raw/dscan/dscan-ident.bin"
  let all ← IO.FS.readBinFile "raw/dscan-all.bin"
  let target := ByteArray.mk (all.data.extract 0 304 ++ #[0xbf,0x01,0x09,0xeb] ++
    all.data.extract 308 17440 ++ Array.replicate 64 0 ++ all.data.extract 17504 24420)
  unless source == SDscan.ImageCheck.bytes (SDscan.before 2).words do
    throw (IO.userError "Native diagnostic source differs from exact cumulative stage 2")
  unless target == SDscan.ImageCheck.bytes (SDscan.after 2).words do
    throw (IO.userError "Native diagnostic target differs from exact cumulative stage 3")
  IO.println "Quote native diagnostic inputs: exact cumulative stages 2 and 3, 24420 bytes each."

end SDscan.Split.Quote
