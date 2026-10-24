import ShallowProgram
open Laser

-- Draft [inferred]: an external specification, since property/invariant syntax
-- is not implemented. All i64 values, UTF-8 strings and lists, under the
-- explicit portable-size bound on the completed encoding. Host allocation is
-- outside this model; fuel exhaustion is a separate unknown outcome.
-- @ref LLP 0002.000#5-what-an-agent-does-to-prove-a-program — the induction is intentionally left to the human/corpus hook
inductive KeyValue where
  | null
  | boolean (b : Bool)
  | integer (n : Int) (valid : Shallow.inBounds .i64 n)
  | text (s : String)

def KeyValue.value : KeyValue → Value
  | .null => .variant family_Value 0 "Value.Null" []
  | .boolean b => .variant family_Value 1 "Value.Bool" [.bool b]
  | .integer n _ => .variant family_Value 2 "Value.Int" [.int .i64 n]
  | .text s => .variant family_Value 3 "Value.String" [.str (utf8 s)]

def roundTrip (fuel : Nat) (values : List KeyValue) : Prop :=
  let original := values.map KeyValue.value
  let encoded := Shallow.entry params_encode [.list original, .list []] (source_encode fuel)
  match encoded with
  | (.error (.unknown _), _) => True
  | (.ok _, [_, .list bytes]) =>
    if bytes.length ≤ 2^53 - 1 then
      match (Shallow.entry params_decode [.list bytes] (source_decode fuel)).1 with
      | .error (.unknown _) => True
      | .ok result => result = Laser.some (Value.list original)
      | _ => False
    else True
  | _ => False

-- Partial correctness; separate termination obligations forbid calling this a
-- total codec theorem. Equality compares the typed codec values, not JSON.
def goal : Prop := ∀ (fuel : Nat) (values : List KeyValue), roundTrip fuel values
