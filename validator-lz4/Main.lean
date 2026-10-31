import Lz4Spec.Spec

/-! [inferred] Binary transport only. Records are u64 capacity, u64 input length,
input bytes. Results are accept byte, u64 output length, decoded bytes. -/
open Lz4Spec

def put64 (n : Nat) : ByteArray :=
  ⟨Array.ofFn fun i : Fin 8 => UInt8.ofNat (n / 256 ^ i.val % 256)⟩

def read64 (h : IO.FS.Handle) : IO Nat := do
  let b ← h.read 8
  if b.size != 8 then throw (IO.userError "truncated transport integer")
  return (List.range 8).foldl (fun n i => n + b[i]!.toNat * 256 ^ i) 0

def main (args : List String) : IO UInt32 := do
  match args with
  | ["--batch", source, dest] =>
    IO.FS.withFile source .read fun src => IO.FS.withFile dest .write fun dst => do
      let count ← read64 src
      let mut accepted := 0
      for i in [:count] do
        let cap ← read64 src
        let n ← read64 src
        let input ← src.read (USize.ofNat n)
        if input.size != n then throw (IO.userError "truncated transport input")
        match decode input cap with
        | none => dst.write (ByteArray.empty.push 0 ++ put64 0)
        | some out =>
          accepted := accepted + 1
          dst.write (ByteArray.empty.push 1 ++ put64 out.size)
          dst.write out
        if (i + 1) % 10000 == 0 then IO.eprintln s!"Lz4Spec: {i + 1}/{count}"
      if !(← src.read 1).isEmpty then throw (IO.userError "trailing transport bytes")
      IO.println s!"cases={count} accepted={accepted} refused={count - accepted}"
    return 0
  | _ =>
    IO.eprintln "usage: lz4-spec --batch CASES RESULTS"
    return 1
