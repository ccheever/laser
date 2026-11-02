import Lz4W.Image

-- [observed] Export candidates only; Table.lean proves their connection in the kernel.
#eval IO.FS.writeFile "../raw/ck1a/decoded.txt"
  (String.intercalate "\n" (Lz4W.Image.instructions.map reprStr))
