import Validator.Core

/-!
[observed] Unicode 17.0, §3.9, Table 3-7:
https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-3/#G27506
[inferred] The nine rows below are the trusted byte specification. They
consume one complete scalar value, then repeat; nothing is decoded to a scalar.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — independent byte specification.
-/
namespace Validator.Utf8.Spec

def between (lo hi b : Byte) : Bool := lo ≤ b && b ≤ hi
def continuation (b : Byte) : Bool := between 0x80 0xbf b

def valid : List Byte → Bool
  | [] => true
  | a :: rest =>
    if a ≤ 0x7f then valid rest else
    match rest with
    | [] => false
    | b :: rest =>
      if between 0xc2 0xdf a && continuation b then valid rest else
      match rest with
      | [] => false
      | c :: rest =>
        if ((a == 0xe0 && between 0xa0 0xbf b) ||
            (between 0xe1 0xec a && continuation b) ||
            (a == 0xed && between 0x80 0x9f b) ||
            (between 0xee 0xef a && continuation b)) && continuation c
        then valid rest else
        match rest with
        | [] => false
        | d :: rest =>
          if ((a == 0xf0 && between 0x90 0xbf b) ||
              (between 0xf1 0xf3 a && continuation b) ||
              (a == 0xf4 && between 0x80 0x8f b)) &&
              continuation c && continuation d
          then valid rest else false

end Validator.Utf8.Spec
