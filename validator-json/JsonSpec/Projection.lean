import JsonSpec.Spec

/-! [inferred] CONTRACT.md's proposed proved projection, without number conversion.
-- @ref LLP 0002.003.002#3-decisions — J1 and J4: ordered tape and checked spans.
-/
namespace JsonSpec

def put64 (out : ByteArray) (n : Nat) : ByteArray :=
  (List.range 8).foldl (fun out i => out.push (n / 256^i).toUInt8) out

def kindByte : NumberKind → UInt8
  | .signed => 7 | .unsigned => 8 | .decimal => 9

def project (ts : Tape) : ByteArray := ts.foldl (fun out e =>
  match e with
  | .arrayOpen => out.push 1
  | .arrayClose => out.push 2
  | .objectOpen => out.push 3
  | .objectClose => out.push 4
  | .string s => s.foldl ByteArray.push (put64 (out.push 5) s.length)
  | .number start stop _ => put64 (put64 (out.push 6) start) stop
  | .trueValue => out.push 10
  | .falseValue => out.push 11
  | .nullValue => out.push 12) ByteArray.empty

/-- [inferred] Extra differential channel; kinds are absent from canonical bytes. -/
def numberKinds (ts : Tape) : ByteArray := ts.foldl (fun out e =>
  match e with
  | .number _ _ k => out.push (kindByte k)
  | _ => out) ByteArray.empty

end JsonSpec
