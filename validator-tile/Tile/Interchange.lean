import Tile.WholeKernel

namespace Tile.Interchange

open IR Scalar

-- @ref LLP 0010#576-build-plan — [inferred] text interchange for differential execution of the validated TC1 instances.

/-- Whitespace-separated prefix format emitted by semantics_export.rs.
It carries resolved shapes/literals and substituted index expressions. -/
def tokens (s : String) : List String :=
  ((s.replace "\t" " ").splitOn "\n").flatMap (·.splitOn " ") |>.filter (· != "")

abbrev Parser := StateT (List String) (Except String)

def token : Parser String := do
  match ← get with
  | [] => throw "unexpected end of input"
  | a :: rest => set rest; return a

def expect (s : String) : Parser Unit := do
  let t ← token
  if t != s then throw ("expected " ++ s ++ ", got " ++ t)

def natural : Parser Nat := do
  let t ← token
  match t.toNat? with
  | some n => return n
  | none => throw ("expected natural, got " ++ t)

def integer : Parser Int := do
  let t ← token
  match t.toInt? with
  | some n => return n
  | none => throw ("expected integer, got " ++ t)

def boolean : Parser Bool := do
  match ← token with
  | "0" => return false
  | "1" => return true
  | s => throw ("expected 0 or 1, got " ++ s)

def element : Parser Element := do
  match ← token with
  | "f32" => return .f32
  | "f16" => return .f16
  | "bf16" => return .bf16
  | "i32" => return .i32
  | "u8" => return .u8
  | "q4b32" => return .q4b32
  | s => throw ("unknown element " ++ s)

def value (e : Element) : Parser Value := do
  if e == .q4b32 then
    let bytes ← (List.range 18).mapM fun _ => do
      let n ← natural
      if n ≥ 256 then throw "byte overflow"
      return n
    return .packed bytes
  else
    let n ← natural
    let width := match e with
      | .f32 | .i32 => 32
      | .f16 | .bf16 => 16
      | _ => 8
    if n ≥ 2^width then throw "word overflow"
    return .word e n

def typedValue : Parser Value := do value (← element)
def shape : Parser Shape := do return (← natural, ← natural)

def index : Nat → Parser Index
  | 0 => throw "index nesting exceeds token count"
  | fuel+1 => do
    match ← token with
    | "int" => return .const (← integer)
    | "var" => return .var (← token)
    | "add" => return .add (← index fuel) (← index fuel)
    | "sub" => return .sub (← index fuel) (← index fuel)
    | "mul" => return .mul (← index fuel) (← index fuel)
    | s => throw ("unknown index " ++ s)

def origin (fuel : Nat) : Parser (Index × Index) := do
  return (← index fuel, ← index fuel)

def binOp : Parser BinOp := do
  match ← token with
  | "add" => return .add
  | "sub" => return .sub
  | "mul" => return .mul
  | "div" => return .div
  | "max" => return .max
  | s => throw ("unknown binary operation " ++ s)

def reduction : Parser Reduction := do
  match ← token with
  | "sum" => return .sum
  | "max" => return .max
  | s => throw ("unknown reduction " ++ s)

def operation (fuel : Nat) : Parser Op := do
  match ← token with
  | "splat" => return .splat (← shape) (← typedValue)
  | "load" =>
    let name ← token
    let o ← origin fuel
    let s ← shape
    let masked ← boolean
    let padding ← match ← token with
      | "none" => pure none
      | "some" => pure (some (← typedValue))
      | _ => throw "invalid padding"
    return .load name o s masked padding
  | "binary" => return .binary (← binOp) (← token) (← token)
  | "convert" => return .convert (← token) (← element)
  | "reduce" => return .reduce (← reduction) (← token) (← natural)
  | "matmul" => return .matmul (← token) (← token) (← token) (← element)
  | "dequant" => return .dequant (← token)
  | s => throw ("unknown operation " ++ s)

def code : Nat → Parser Code
  | 0 => throw "code nesting exceeds token count"
  | fuel+1 => do
    match ← token with
    | "done" => return .done
    | "let" => return .letTile (← token) (← operation fuel) (← code fuel)
    | "store" => return .store (← token) (← origin fuel) (← token) (← boolean) (← code fuel)
    | "for" =>
      let name ← token
      let start ← natural
      let stop ← natural
      let count ← natural
      let carries ← (List.range count).mapM fun _ => do
        return Carry.mk (← token) (← token) (← token)
      let body ← code fuel
      let count ← natural
      let yields ← (List.range count).mapM (fun _ => token)
      return .loop name start stop carries body yields (← code fuel)
    | s => throw ("unknown statement " ++ s)

def buffer : Parser Buffer := do
  let name ← token
  let e ← element
  let s ← shape
  let ownership ← match ← token with
    | "read" => pure none
    | "write" => pure (some (← shape))
    | _ => throw "invalid buffer access"
  let count ← natural
  if count != s.1*s.2 then throw "buffer size mismatch"
  let values ← (List.range count).mapM (fun _ => value e)
  return ⟨name, e, s, ownership, values⟩

def decode (text : String) : Except String Kernel := do
  let ts := tokens text
  let parser : Parser Kernel := do
    expect "tile-sem-v1"
    let g ← shape
    let count ← natural
    let buffers ← (List.range count).mapM (fun _ => buffer)
    let body ← code ts.length
    return ⟨g, buffers, body⟩
  let (k, rest) ← parser.run ts
  if !rest.isEmpty then throw "trailing tokens"
  return k

def elementName : Element → String
  | .f32 => "f32" | .f16 => "f16" | .bf16 => "bf16"
  | .i32 => "i32" | .u8 => "u8" | .q4b32 => "q4b32"

def valueWords : Value → List String
  | .word _ w => [toString w]
  | .packed bytes => bytes.map toString

def render (results : Names (List Value)) : String :=
  String.join (results.map fun (name, values) =>
    let e := (values.headD (Scalar.zero .f32)).element
    s!"{name} {elementName e} {values.length}\n" ++
    String.intercalate " " (values.flatMap valueWords) ++ "\n")

end Tile.Interchange
