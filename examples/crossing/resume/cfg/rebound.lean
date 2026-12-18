import Worker
open Laser.Edit
namespace Resume
abbrev S := 8
abbrev D := 10
abbrev C := 4
abbrev X := 7
abbrev done := 7
abbrev after := 3
def result (x : Word) : Nat := x.toNat
def op (x : Word) : Word := x
def term := K.get 4
def code : Arm.Code := ⟨[.narrow C C,.zero C done,.load X S,.zero X done,
  .store X D,.subs C C 1,.ne 2,.ret],1,C⟩
theorem arithmetic (x : Word) : word (result x % limit) = op x := by
  simp [op,result,word, Nat.mod_eq_of_lt (show x.toNat < limit from x.isLt)]
end Resume
