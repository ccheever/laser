import Laser.Value
namespace Laser

def bitwise (k : IntKind) (op : Nat → Nat → Nat) (x y : Int) : Int :=
  let bits := if k == .i53 then 64 else k.bits
  let modulus : Int := 2^bits
  let n : Int := op (x % modulus).toNat (y % modulus).toNat
  if (k == .i53 || k == .i64) && n ≥ 2^(bits-1) then n - modulus else n


-- @ref LLP 0001.002#6-numeric-semantics — exact math followed by range checking
-- Int.tdiv/tmod give truncation toward zero and the dividend's remainder sign.
def binary (op : BinOp) (a b : Value) : Except Outcome Value := do
  if op == .eq then return .bool (equalValue a b)
  if op == .ne then return .bool (!equalValue a b)
  if let .f64 x := a then
    if let .f64 y := b then
      if op == .lt then return .bool (Binary64.lt x y)
      if op == .le then return .bool (Binary64.lt x y || Binary64.eq x y)
      if op == .gt then return .bool (Binary64.lt y x)
      if op == .ge then return .bool (Binary64.lt y x || Binary64.eq x y)
      return .f64 (Binary64.arithmetic op x y)
  if op == .lt then return .bool (compareValue a b == .lt)
  if op == .le then return .bool (compareValue a b != .gt)
  if op == .gt then return .bool (compareValue a b == .gt)
  if op == .ge then return .bool (compareValue a b != .lt)
  match op, a, b with
  | .add, .str x, .str y => return .str (x ++ y)
  | _, .int k x, .int _ y =>
    match op with
    | .add => checked k (x + y)
    | .sub => checked k (x - y)
    | .mul => checked k (x * y)
    | .div | .rem =>
      if y == 0 then throw (.trap .divideByZero)
      checked k (if op == .div then x.tdiv y else x.tmod y)
    | .bitAnd => checked k (bitwise k Nat.land x y)
    | .bitOr => checked k (bitwise k Nat.lor x y)
    | .bitXor => checked k (bitwise k Nat.xor x y)
    | .shl | .shr =>
      if y < 0 || y ≥ k.bits then throw (.trap .overflow)
      checked k (if op == .shl then x * (2^y.toNat) else x / (2^y.toNat))
    | _ => throw (.invalid "integer operator")
  | _, _, _ => throw (.invalid "binary operands")

def slice (xs : List α) (a b : Value) : Except Outcome (List α) := do
  let lo ← a.asNat
  let hi ← b.asNat
  if lo > hi || hi > xs.length then throw (.trap .indexOutOfRange)
  return (xs.drop lo).take (hi - lo)

def utf8 (s : String) : List Nat := s.toUTF8.data.toList.map UInt8.toNat

-- Empty separators split at scalar boundaries, including both end pieces.
def splitText (bs sep : List Nat) : List Value :=
  let text := String.fromUTF8! (byteArray bs)
  let parts := if sep.isEmpty then
    "" :: text.toList.map (fun c => String.singleton c) ++ [""]
    else text.splitOn (String.fromUTF8! (byteArray sep))
  parts.map (fun s => .str (utf8 s))

def primitive (name : String) (vs : List Value) : Except Outcome Value := do
  match name, vs with
  | "int.try_from", [.int k _, .f64 b] =>
    if Binary64.isNaN b || Binary64.isInfinite b then return none
    let (n, d) := Binary64.ratio b
    if n % d != 0 then return none
    let v : Int := if Binary64.negative b then -(n / d : Nat) else n / d
    match checked k v with
    | .ok v => return some v
    | .error _ => return none
  | "float.is_nan", [.f64 b] => return .bool (Binary64.isNaN b)
  | "float.to_string", [.f64 b] => return .str (utf8 (Binary64.format b))
  | "number.from_i53", [.int _ n, .int _ family] => return .record family.toNat [("lexeme", .str (utf8 (toString n)))]
  | "number.to_f64", [.record _ [("lexeme", .str text)]] =>
    if text.length > 10000 then throw (.unknown "decimal input budget exhausted")
    match Binary64.parse (String.fromUTF8! (byteArray text)) with
    | .some b => return .f64 b
    | .none => throw (.trap .typeMismatch)
  | "number.to_i53", [.record _ [("lexeme", .str text)]] =>
    -- Pilot's fallible integer API returns Err for invalid grammar; to_f64 traps.
    if text.length > 10000 then throw (.unknown "decimal input budget exhausted")
    let error := err (.variant "JsonError" 3 "JsonError.NumberOutOfRange" [])
    match Binary64.decimal (String.fromUTF8! (byteArray text)) with
    | .none => return error
    | .some (minus, n, e) =>
      if n == 0 then return ok (.int .i53 0)
      if e > 16 || e < -10000 then return error
      let (n, d) := if e ≥ 0 then (n * 10^e.toNat, 1) else (n, 10^(-e).toNat)
      if n % d != 0 then return error
      let v : Int := if minus then -(n / d : Nat) else n / d
      match checked .i53 v with
      | .ok v => return ok v
      | .error _ => return error
  | "list.empty", [] => return .list []
  | "clone", [v] => return v
  | "list.len", [.list xs] => return .int .size xs.length
  | "list.is_empty", [.list xs] => return .bool xs.isEmpty
  | "list.slice", [.list xs, a, b] => return .list (← slice xs a b)
  | "list.get", [.list xs, i] => return (xs[← i.asNat]?).map some |>.getD none
  | "list.to_list", [.list xs] => return .list xs
  | "list.last", [.list xs] => return xs.getLast?.map some |>.getD none
  | "list.join", [.list xs, .str sep] =>
    let pieces ← xs.mapM fun
      | .str bs => pure bs
      | _ => throw (.invalid "join requires modeled Display")
    return .str (List.flatten (pieces.intersperse sep))
  -- @ref LLP 0007#string-byte-views-and-substrings--2026-10-23 — Pilot retains immutable payloads across binding replacement.
  | "string.view", [.str bs] | "bytes.view", [.bytes bs] =>
    return .list (bs.map (fun b => .int .u8 (Int.ofNat b)))
  | "string.bytes", [.str bs] => return .bytes bs
  | "string.is_empty", [.str bs] => return .bool bs.isEmpty
  | "string.concat", [.str a, .str b] => return .str (a ++ b)
  | "string.starts_with", [.str a, .str b] => return .bool (b.isPrefixOf a)
  | "string.ends_with", [.str a, .str b] => return .bool (b.reverse.isPrefixOf a.reverse)
  | "string.split", [.str bs, .str sep] => return .list (splitText bs sep)
  | "string.repeat", [.str bs, n] =>
    let count ← n.asNat
    if bs.isEmpty || count == 0 then return .str []
    -- Output allocation is a model budget, not a portable host-size trap.
    if bs.length * count > 1000000 then throw (.unknown "string output budget exhausted")
    return .str (List.flatten (List.replicate count bs))
  | "string.byte_len", [.str bs] => return .int .size bs.length
  | "string.scalar_len", [.str bs] => return .int .size (bs.filter (fun b => b < 128 || b ≥ 192)).length
  | "string.from_utf8", [.bytes bs] =>
    return if validUtf8 bs then ok (.str bs) else err (.variant "Utf8Error" 0 "Invalid" [])
  | "bytes.from_list", [.list xs] =>
    let bs ← xs.mapM fun | .int .u8 n => pure n.toNat | _ => throw (.invalid "expected u8")
    return .bytes bs
  | "bytes.to_list", [.bytes bs] => return .list (bs.map (fun b => .int .u8 (Int.ofNat b)))
  | "bytes.len", [.bytes bs] => return .int .size bs.length
  | "bytes.is_empty", [.bytes bs] => return .bool bs.isEmpty
  | "bytes.slice", [.bytes bs, a, b] => return .bytes (← slice bs a b)
  | "option.is_some", [.variant "Option" tag _ _] => return .bool (tag == 1)
  | "option.is_none", [.variant "Option" tag _ _] => return .bool (tag == 0)
  | "option.unwrap", [.variant "Option" 1 _ [v]] => return v
  | "option.unwrap", [_] => throw (.trap .unwrapNone)
  | "option.unwrap_or", [.variant "Option" 1 _ [v], _] => return v
  | "option.unwrap_or", [_, v] => return v
  | "option.ok_or", [.variant "Option" 1 _ [v], _] => return ok v
  | "option.ok_or", [_, e] => return err e
  | "result.is_ok", [.variant "Result" tag _ _] => return .bool (tag == 0)
  | "result.is_err", [.variant "Result" tag _ _] => return .bool (tag == 1)
  | "result.unwrap", [.variant "Result" 0 _ [v]] => return v
  | "result.unwrap", [_] => throw (.trap .unwrapErr)
  | "result.unwrap_or", [.variant "Result" 0 _ [v], _] => return v
  | "result.unwrap_or", [_, v] => return v
  | "result.ok", [.variant "Result" 0 _ [v]] => return some v
  | "result.ok", [_] => return none
  | "result.err", [.variant "Result" 1 _ [v]] => return some v
  | "result.err", [_] => return none
  | "int.to_string", [.int _ n] => return .str ((toString n).toUTF8.data.toList.map UInt8.toNat)
  | "bool.to_string", [.bool b] => return .str ((toString b).toUTF8.data.toList.map UInt8.toNat)
  | "int.abs", [.int k n] => checked k n.natAbs
  | "int.try_from", [.int k _, .int _ n] =>
    match checked k n with
    | .ok v => return some v
    | .error _ => return none
  | "int.min", [.int k a, .int _ b] => checked k (min a b)
  | "int.max", [.int k a, .int _ b] => checked k (max a b)
  | "int.div_floor", [.int k a, .int _ b] =>
    if b == 0 then throw (.trap .divideByZero)
    checked k (a.fdiv b)
  | "int.rem_euclid", [.int k a, .int _ b] =>
    if b == 0 then throw (.trap .divideByZero)
    checked k (a % b.natAbs)
  | _, [.int k a, .int _ b] =>
    let op ← if name.endsWith "add" then pure BinOp.add
      else if name.endsWith "sub" then pure BinOp.sub
      else if name.endsWith "mul" then pure BinOp.mul
      else if name.endsWith "div" then pure BinOp.div
      else throw (.invalid s!"primitive {name}")
    if name.startsWith "int.checked_" then
      match binary op (.int k a) (.int k b) with
      | .ok v => return some v
      | .error (.trap _) => return none
      | .error e => throw e
    let n := if op == .add then a + b else if op == .sub then a - b else a * b
    let (lo, hi) := k.bounds
    if name.startsWith "int.wrapping_" then checked k ((n - lo) % (hi - lo + 1) + lo)
    else if name.startsWith "int.saturating_" then checked k (max lo (min hi n))
    else throw (.invalid s!"primitive {name}")
  | "unreachable", _ => throw (.trap .unreachable)
  | _, _ => throw (.invalid s!"primitive {name}")
end Laser
