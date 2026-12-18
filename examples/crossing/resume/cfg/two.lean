import Worker
open Laser.Edit
namespace Resume
abbrev S := 8
abbrev D := 10
abbrev C := 4
abbrev X := 7
abbrev done := 8
abbrev after := 4
def result (x : Word) : Nat := (x.toNat+x.toNat)%2^64
def op (x : Word) : Word := x+x
def term := K.plus (K.get 4) (K.get 4)
def code : Arm.Code := ⟨[.narrow C C,.zero C done,.load X S,.zero X done,
  .shiftedAdd X X X 0,.store X D,.subs C C 1,.ne 2,.ret],1,C⟩
theorem arithmetic (x : Word) : word (result x % limit) = op x := by
  apply BitVec.eq_of_toNat_eq
  simp [op,result,limit,word,BitVec.toNat_add]
end Resume
