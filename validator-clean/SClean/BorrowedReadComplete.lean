import SClean.BorrowedReadFacts00
import SClean.BorrowedReadFacts01
import SClean.BorrowedReadFacts02
import SClean.BorrowedReadFacts03

namespace SClean.BorrowedReadComplete
-- @ref LLP 0002.003#34-producers — kernel-check borrowed-read prefixes on the actual literal images.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

set_option maxHeartbeats 1000000

theorem chunks (index : Nat) (bound : index < 57) : BorrowedReadCheck.chunk index = true := by
  have choices : index = 0 ∨ index = 1 ∨ index = 2 ∨ index = 3 ∨ index = 4 ∨ index = 5 ∨ index = 6 ∨ index = 7 ∨ index = 8 ∨ index = 9 ∨ index = 10 ∨ index = 11 ∨ index = 12 ∨ index = 13 ∨ index = 14 ∨ index = 15 ∨ index = 16 ∨ index = 17 ∨ index = 18 ∨ index = 19 ∨ index = 20 ∨ index = 21 ∨ index = 22 ∨ index = 23 ∨ index = 24 ∨ index = 25 ∨ index = 26 ∨ index = 27 ∨ index = 28 ∨ index = 29 ∨ index = 30 ∨ index = 31 ∨ index = 32 ∨ index = 33 ∨ index = 34 ∨ index = 35 ∨ index = 36 ∨ index = 37 ∨ index = 38 ∨ index = 39 ∨ index = 40 ∨ index = 41 ∨ index = 42 ∨ index = 43 ∨ index = 44 ∨ index = 45 ∨ index = 46 ∨ index = 47 ∨ index = 48 ∨ index = 49 ∨ index = 50 ∨ index = 51 ∨ index = 52 ∨ index = 53 ∨ index = 54 ∨ index = 55 ∨ index = 56 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18 | h19 | h20 | h21 | h22 | h23 | h24 | h25 | h26 | h27 | h28 | h29 | h30 | h31 | h32 | h33 | h34 | h35 | h36 | h37 | h38 | h39 | h40 | h41 | h42 | h43 | h44 | h45 | h46 | h47 | h48 | h49 | h50 | h51 | h52 | h53 | h54 | h55 | h56
  · subst index
    exact BorrowedReadFacts00.chunk00
  · subst index
    exact BorrowedReadFacts00.chunk01
  · subst index
    exact BorrowedReadFacts00.chunk02
  · subst index
    exact BorrowedReadFacts00.chunk03
  · subst index
    exact BorrowedReadFacts00.chunk04
  · subst index
    exact BorrowedReadFacts00.chunk05
  · subst index
    exact BorrowedReadFacts00.chunk06
  · subst index
    exact BorrowedReadFacts00.chunk07
  · subst index
    exact BorrowedReadFacts00.chunk08
  · subst index
    exact BorrowedReadFacts00.chunk09
  · subst index
    exact BorrowedReadFacts00.chunk10
  · subst index
    exact BorrowedReadFacts00.chunk11
  · subst index
    exact BorrowedReadFacts00.chunk12
  · subst index
    exact BorrowedReadFacts00.chunk13
  · subst index
    exact BorrowedReadFacts00.chunk14
  · subst index
    exact BorrowedReadFacts00.chunk15
  · subst index
    exact BorrowedReadFacts01.chunk16
  · subst index
    exact BorrowedReadFacts01.chunk17
  · subst index
    exact BorrowedReadFacts01.chunk18
  · subst index
    exact BorrowedReadFacts01.chunk19
  · subst index
    exact BorrowedReadFacts01.chunk20
  · subst index
    exact BorrowedReadFacts01.chunk21
  · subst index
    exact BorrowedReadFacts01.chunk22
  · subst index
    exact BorrowedReadFacts01.chunk23
  · subst index
    exact BorrowedReadFacts01.chunk24
  · subst index
    exact BorrowedReadFacts01.chunk25
  · subst index
    exact BorrowedReadFacts01.chunk26
  · subst index
    exact BorrowedReadFacts01.chunk27
  · subst index
    exact BorrowedReadFacts01.chunk28
  · subst index
    exact BorrowedReadFacts01.chunk29
  · subst index
    exact BorrowedReadFacts01.chunk30
  · subst index
    exact BorrowedReadFacts01.chunk31
  · subst index
    exact BorrowedReadFacts02.chunk32
  · subst index
    exact BorrowedReadFacts02.chunk33
  · subst index
    exact BorrowedReadFacts02.chunk34
  · subst index
    exact BorrowedReadFacts02.chunk35
  · subst index
    exact BorrowedReadFacts02.chunk36
  · subst index
    exact BorrowedReadFacts02.chunk37
  · subst index
    exact BorrowedReadFacts02.chunk38
  · subst index
    exact BorrowedReadFacts02.chunk39
  · subst index
    exact BorrowedReadFacts02.chunk40
  · subst index
    exact BorrowedReadFacts02.chunk41
  · subst index
    exact BorrowedReadFacts02.chunk42
  · subst index
    exact BorrowedReadFacts02.chunk43
  · subst index
    exact BorrowedReadFacts02.chunk44
  · subst index
    exact BorrowedReadFacts02.chunk45
  · subst index
    exact BorrowedReadFacts02.chunk46
  · subst index
    exact BorrowedReadFacts02.chunk47
  · subst index
    exact BorrowedReadFacts03.chunk48
  · subst index
    exact BorrowedReadFacts03.chunk49
  · subst index
    exact BorrowedReadFacts03.chunk50
  · subst index
    exact BorrowedReadFacts03.chunk51
  · subst index
    exact BorrowedReadFacts03.chunk52
  · subst index
    exact BorrowedReadFacts03.chunk53
  · subst index
    exact BorrowedReadFacts03.chunk54
  · subst index
    exact BorrowedReadFacts03.chunk55
  · subst index
    exact BorrowedReadFacts03.chunk56

theorem checked (index : Nat) (bound : index < 901) : BorrowedReadCheck.check index = true := by
  have chunkBound : index/16 < 57 := by omega
  have checked := chunks (index/16) chunkBound
  unfold BorrowedReadCheck.chunk at checked
  have offsetBound : index%16 < (Array.range (min 16 (901-16*(index/16)))).size := by simp only [Array.size_range]; omega
  have row := Array.all_eq_true.mp checked (index%16) offsetBound
  rw [Array.getElem_range] at row
  have same : 16*(index/16)+index%16 = index := by omega
  simpa only [same] using row

#print axioms checked
end SClean.BorrowedReadComplete
