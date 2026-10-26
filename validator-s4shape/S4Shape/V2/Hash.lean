import S4Shape.V2.Program
import S4Shape.V2.Image

#eval do
  IO.FS.createDirAll "raw"
  let p : Validator.Showcase.FragmentV1.Program := S4Shape.V2.shapeProgram
  let candidate : Validator.Lower.FragmentV1.Image := S4Shape.V2.shapeImage
  IO.FS.writeFile "raw/v2-port.ir.txt" (reprStr p)
  IO.FS.writeFile "raw/v2-export.ir.txt" (reprStr (_root_.shape "all-no-inline-range"))
  if reprStr p != reprStr (_root_.shape "all-no-inline-range") then
    throw (IO.userError "V2 port differs from measured export")
  let bytes := candidate.words.flatMap fun (w : BitVec 32) =>
    (List.range 4).map fun j => UInt8.ofNat ((w.toNat / 2^(8*j)) % 256)
  IO.FS.writeBinFile "raw/v2-image.bin" (ByteArray.mk bytes.toArray)
  IO.println s!"functions={p.functions.length}, frameBytes={p.entry.frameBytes}, codeWords={candidate.codeWords}, words={candidate.words.length}"
