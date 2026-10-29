import Tile.Interchange

/-- Run with lake env lean --run Main.lean input expected [output].
The evaluator uses only the executable definitions audited in Tile.Audit. -/
def main (args : List String) : IO UInt32 := do
  match args with
  | input :: expected :: rest =>
    let source ← IO.FS.readFile input
    match Tile.Interchange.decode source >>= Tile.IR.evalKernel with
    | .error e => IO.eprintln s!"{input}: {e}"; return 1
    | .ok results =>
      let actual := Tile.Interchange.render results
      if let output :: _ := rest then IO.FS.writeFile output actual
      let wanted ← IO.FS.readFile expected
      let a := Tile.Interchange.tokens actual
      let b := Tile.Interchange.tokens wanted
      if a != b then
        let index := (a.zip b).findIdx (fun p => p.1 != p.2)
        IO.eprintln s!"{input}: output token {index} differs: Lean {a[index]?}, Rust {b[index]?}; lengths {a.length}/{b.length}"
        return 1
      IO.println s!"{input}: identical output bits ({results.foldl (fun n p => n+p.2.length) 0} elements)"
      return 0
  | _ => IO.eprintln "usage: Main.lean input expected [output]"; return 1
