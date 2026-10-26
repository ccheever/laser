import S4Shape.Program

#eval do
  let p : Validator.Showcase.FragmentV1.Program := S4Shape.shapeProgram
  IO.FS.writeFile "raw/all-no-inline.ir.txt" (reprStr p)
  IO.FS.writeFile "raw/original-all-no-inline.ir.txt" (reprStr (_root_.shape "all-no-inline"))
  IO.println s!"functions={p.functions.length}, frameBytes={p.entry.frameBytes}, pools={p.constants.map (fun (c : Validator.Showcase.FragmentV1.Constant) => c.name)}"
  if reprStr p != reprStr (_root_.shape "all-no-inline") then
    throw (IO.userError "port differs from measured export")
