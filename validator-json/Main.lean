import JsonSpec.Projection

/-! [inferred] Differential transport only; parsing is `JsonSpec.parse`.
Records: accept byte, u64 projection length, u64 kind count, projection, kinds.
-/
open JsonSpec

def writeResult (out : IO.FS.Handle) (input : ByteArray) : IO Bool := do
  match parse input with
  | none =>
    out.write (put64 (put64 (ByteArray.empty.push 0) 0) 0)
    return false
  | some tape =>
    let projection := project tape
    let kinds := numberKinds tape
    out.write (put64 (put64 (ByteArray.empty.push 1) projection.size) kinds.size)
    out.write projection
    out.write kinds
    return true

def main (args : List String) : IO UInt32 := do
  match args with
  | ["--batch", list, output] =>
    let paths := (← IO.FS.readFile list).splitOn "\n" |>.filter (· != "")
    IO.FS.withFile output .write fun out => do
      let mut count := 0
      let mut accepted := 0
      for path in paths do
        if ← writeResult out (← IO.FS.readBinFile path) then
          accepted := accepted + 1
        count := count + 1
        if count % 100 == 0 then
          IO.eprintln s!"JsonSpec: {count}/{paths.length}; accepted {accepted}"
      IO.println s!"cases={count} accepted={accepted} rejected={count - accepted}"
    return 0
  | ["--one", input, output] =>
    IO.FS.withFile output .write fun out => do
      let accepted ← writeResult out (← IO.FS.readBinFile input)
      IO.println s!"accepted={accepted}"
    return 0
  | _ =>
    IO.eprintln "usage: json-spec --batch INPUT_LIST OUTPUT | --one INPUT OUTPUT"
    return 1
